/**
 The Flatpak of a public release as a person installs it from the player's own repository: asks the repository's
 description files and summary over HTTPS, installs with the command the README gives into a throwaway user
 installation, compares the installed version and the remote's signing key with the published release, starts the
 program with `--version`, and opens it once on a headless compositor.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  pathFacts,
  runProgram,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { startWindow, } from './music-player-flatpak-job-window.ts';
import {
  arrivedAtHttp200,
  downloadPublicFile,
  HTTP_OK_STATUS,
  probeHttp,
} from './music-player-release-public-http.ts';
import {
  type ReleaseCheckFailure,
  recordFailure,
} from './music-player-release-public-result.ts';
import {
  FLATPAK_APPLICATION_ID,
} from './music-player-release-platforms.ts';

/**
 Worker origin of the deployed Flatpak repository, where the documented install address lives.
 */
export const FLATPAK_REPOSITORY_URL = 'https://music-player-flatpak.aquaticat.workers.dev';

/**
 Folder permission bits only its owner may read, which Wayland and Flatpak require of a runtime folder.
 */
const PRIVATE_FOLDER_MODE = 0o700;

/**
 Repository files the release's publication leaves for clients.
 */
const REPOSITORY_PATHS = [
  'music-player.flatpakrepo',
  'music-player.flatpakref',
  'repo/summary',
  'repo/summary.sig',
  'repo/config',
] as const;

/**
 Description file names.
 */
const FLATPAKREPO_FILE = 'music-player.flatpakrepo';
const FLATPAKREF_FILE = 'music-player.flatpakref';

/**
 Path of the documented install address, relative to the repository origin.
 */
const FLATPAKREF_PATH = FLATPAKREF_FILE;

/**
 Longest piece of a tool's error output kept in one failure message.
 */
const MAXIMUM_ERROR_TEXT_LENGTH = 400;

/**
 Shortens captured tool output for one line of a failure message.

 @param text - Captured output

 @returns One line of at most {@link MAXIMUM_ERROR_TEXT_LENGTH} characters

 @example
 ```ts
 const detail = shortErrorText(stderr);
 ```
 */
function shortErrorText(text: string,): string {
  /**
   The output with its line breaks turned into spaces.
   */
  const oneLine = text.trim()
    .replaceAll('\n', ' ',);
  return oneLine.length <= MAXIMUM_ERROR_TEXT_LENGTH
    ? oneLine
    : `${oneLine.slice(0, MAXIMUM_ERROR_TEXT_LENGTH,)}...`;
}

/**
 Reads a `key=value` line from a Flatpak description file.

 @param text - Description file text

 @param key - Key to look for

 @returns The value without surrounding spaces, or undefined when the line is absent

 @example
 ```ts
 const key = descriptionValue({ text, key: 'GPGKey', });
 ```
 */
export function descriptionValue(
  {
    text,
    key,
  }: {
    readonly text: string;
    readonly key: string;
  },
): string | undefined {
  /**
   Prefix a line of the key starts with.
   */
  const prefix = `${key}=`;
  /**
   The first matching line.
   */
  const line = text.split('\n',)
    .find(function hasKey(candidate: string,): boolean {
      return candidate.trim()
        .startsWith(prefix,);
    },);
  if (line === undefined) return undefined;
  return line.trim()
    .slice(prefix.length,);
}

/**
 Extracts primary key fingerprints from `gpg --with-colons --show-keys` output.

 @param text - GnuPG colon listing

 @returns Fingerprints in listing order, uppercased

 @example
 ```ts
 const fingerprints = primaryFingerprintsFromGpg(listing);
 ```
 */
export function primaryFingerprintsFromGpg(text: string,): readonly string[] {
  /**
   Listing lines.
   */
  const lines = text.split('\n',);
  /**
   Fingerprints found so far.
   */
  const fingerprints: string[] = [];
  for (const [index, line,] of lines.entries()) {
    if (!line.startsWith('fpr:',)) continue;
    /**
     Record directly before the fingerprint; only a primary key's fingerprint counts.
     */
    const previous = lines[index - 1] ?? '';
    if (!previous.startsWith('pub:',)) continue;
    /**
     Fingerprint field of the colon record.
     */
    const fingerprint = line.split(':',)[9] ?? '';
    if (fingerprint !== '') fingerprints.push(fingerprint.toUpperCase(),);
  }
  return fingerprints;
}

/**
 The primary key fingerprints a GnuPG-readable key file holds.

 @param keyFile - Binary or armored public key file

 @param cwd - Directory gpg runs in

 @returns Fingerprints, uppercased, or undefined when gpg failed

 @example
 ```ts
 const fingerprints = await fingerprintsOfKeyFile({ keyFile, cwd });
 ```
 */
async function fingerprintsOfKeyFile(
  {
    keyFile,
    cwd,
  }: {
    readonly keyFile: string;
    readonly cwd: string;
  },
): Promise<{
  readonly fingerprints?: readonly string[];
  readonly error?: string;
}> {
  const run = await runProgram({
    file: 'gpg',
    args: [
      '--batch',
      '--with-colons',
      '--show-keys',
      keyFile,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd,
  },);
  if (run.status !== 0) {
    return { error: `gpg exited ${String(run.status,)}: ${shortErrorText(run.stderr || run.stdout,)}`, };
  }
  return { fingerprints: primaryFingerprintsFromGpg(run.stdout,), };
}

/**
 Writes a description file's base64 `GPGKey` as a binary key file and lists its fingerprints.

 @param descriptionName - Description file name for error messages

 @param text - Description file text

 @param workDir - Scratch folder

 @param failures - Failure list the check collects into

 @returns Fingerprints named by the description, or undefined when none could be read

 @example
 ```ts
 const keys = await publishedKeyFingerprints({ descriptionName, text, workDir, failures });
 ```
 */
async function publishedKeyFingerprints(
  {
    descriptionName,
    text,
    workDir,
    failures,
  }: {
    readonly descriptionName: string;
    readonly text: string;
    readonly workDir: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<readonly string[] | undefined> {
  /**
   Base64 key line of the description.
   */
  const encoded = descriptionValue({
    text,
    key: 'GPGKey',
  },);
  if ((encoded === undefined) || (encoded === '')) {
    recordFailure(failures, `${descriptionName} of the player's Flatpak repository has no GPGKey line, so its signing key cannot be checked.`,);
    return undefined;
  }
  /**
   Folder for the decoded key.
   */
  const keyDir = join(
    workDir,
    'flatpak-description-key',
  );
  await mkdir(
    keyDir,
    { recursive: true, },
  );
  /**
   Path of the decoded key file.
   */
  const keyFile = join(
    keyDir,
    descriptionName,
  );
  await writeFile(
    keyFile,
    Buffer.from(
      encoded.trim(),
      'base64',
    ),
  );
  /**
   Keys gpg read from the description.
   */
  const read = await fingerprintsOfKeyFile({
    keyFile,
    cwd: workDir,
  },);
  if (read.fingerprints === undefined) {
    recordFailure(failures, `${descriptionName} carries a GPGKey that gpg could not read: ${read.error ?? 'no key found'}`,);
    return undefined;
  }
  if (read.fingerprints.length === 0) {
    recordFailure(failures, `${descriptionName} carries a GPGKey that holds no public key.`,);
    return undefined;
  }
  return read.fingerprints;
}

/**
 The throwaway installation's environment: its own home, config, data, cache, runtime and Flatpak installation, so
 nothing of the runner or a previous run is read or changed.

 @param workDir - Scratch folder

 @returns The environment and the folders to hand to later steps

 @example
 ```ts
 const throwaway = await throwawayInstallation(workDir);
 ```
 */
async function throwawayInstallation(workDir: string,): Promise<{
  readonly env: Readonly<Record<string, string>>;
  readonly home: string;
  readonly runtime: string;
  readonly out: string;
}> {
  /**
   Root of the throwaway installation.
   */
  const root = join(
    workDir,
    'flatpak-installation',
  );
  await rm(
    root,
    {
      recursive: true,
      force: true,
    },
  );
  /**
   The throwaway person's home folder.
   */
  const home = join(
    root,
    'home',
  );
  /**
   Their runtime folder.
   */
  const runtime = join(
    root,
    'runtime',
  );
  /**
   Folder the player's and compositor's logs are kept in.
   */
  const out = join(
    root,
    'out',
  );
  await Promise.all([
    home,
    runtime,
    out,
  ].map(async function make(folder: string,): Promise<void> {
    await mkdir(
      folder,
      { recursive: true, },
    );
  },),);
  await chmod(
    runtime,
    PRIVATE_FOLDER_MODE,
  );
  return {
    env: {
      HOME: home,
      XDG_CONFIG_HOME: join(
        home,
        '.config',
      ),
      XDG_DATA_HOME: join(
        home,
        '.local',
        'share',
      ),
      XDG_CACHE_HOME: join(
        home,
        '.cache',
      ),
      XDG_RUNTIME_DIR: runtime,
      FLATPAK_USER_DIR: join(
        root,
        'installation',
      ),
    },
    home,
    runtime,
    out,
  };
}

/**
 The Flatpak remote whose URL is the player's own repository, read from the throwaway installation's repo config.

 @param repositoryConfig - Text of the installation's `repo/config`

 @param baseUrl - Repository origin

 @returns The remote name, or undefined when no remote names that URL

 @example
 ```ts
 const remote = remoteForRepository({ repositoryConfig: text, baseUrl, });
 ```
 */
function remoteForRepository(
  {
    repositoryConfig,
    baseUrl,
  }: {
    readonly repositoryConfig: string;
    readonly baseUrl: string;
  },
): string | undefined {
  /**
   Lines of the OSTree repository configuration.
   */
  const lines = repositoryConfig.split('\n',);
  /**
   Remote currently being read.
   */
  let current: string | undefined;
  /**
   Its URL, once read.
   */
  let url = '';
  /**
   Checks a finished remote block.
   */
  const matched = function matched(): string | undefined {
    if ((current === undefined) || (url === '')) return undefined;
    return url.replace(/\/+$/u, '') === `${baseUrl}/repo`
      ? current
      : undefined;
  };
  for (const raw of lines) {
    /**
     One trimmed configuration line.
     */
    const line = raw.trim();
    if (line.startsWith('[remote "',) && line.endsWith('"]',)) {
      /**
       Whether the block before this one was the repository's remote.
       */
      const found = matched();
      if (found !== undefined) return found;
      current = line.slice('[remote "'.length, -2,);
      url = '';
      continue;
    }
    if (line.startsWith('[',)) {
      /**
       Whether the block before this one was the repository's remote.
       */
      const found = matched();
      if (found !== undefined) return found;
      current = undefined;
      url = '';
      continue;
    }
    if (line.startsWith('url=',)) url = line.slice('url='.length,);
  }
  return matched();
}

/**
 Checks the release's Flatpak from the player's own repository.

 @param version - Product version the release publishes

 @param workDir - Scratch folder

 @param failures - Failure list the check collects into

 @example
 ```ts
 await checkFlatpakFromRepository({ version, workDir, failures });
 ```
 */
export async function checkFlatpakFromRepository(
  {
    version,
    workDir,
    failures,
  }: {
    readonly version: string;
    readonly workDir: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<void> {
  /**
   Repository origin, which a test or a trial can point elsewhere.
   */
  const baseUrl = (process.env.FLATPAK_REPOSITORY_URL ?? FLATPAK_REPOSITORY_URL).replace(/\/+$/u, '',);
  /**
   File each probe writes its body into.
   */
  const scratchFile = join(
    workDir,
    'flatpak-probe',
  );
  /**
   Repository files that did not answer HTTP 200.
   */
  const missing: string[] = [];
  /**
   Their HTTP answers, in the same order.
   */
  const answers: string[] = [];
  for (const path of REPOSITORY_PATHS) {
    /**
     Public address of one repository file.
     */
    const url = `${baseUrl}/${path}`;
    const answer = await probeHttp({
      url,
      scratchFile,
      cwd: workDir,
    },);
    if ((answer.httpStatus !== HTTP_OK_STATUS) || (answer.exitStatus !== 0)) {
      missing.push(url,);
      answers.push(`HTTP ${String(answer.httpStatus,)}, curl exit ${String(answer.exitStatus,)}`,);
    }
  }
  if (missing.length > 0) {
    recordFailure(failures, `The player's Flatpak repository at ${baseUrl} is empty or not published: ${missing.map(function describe(url: string, index: number,): string {
      return `${url} (${answers[index] ?? ''})`;
    },).join('; ',)}. The publish-flatpak job uploads the release's Flatpak, its description files and its signed summary there; until it has, the documented install command ${baseUrl}/${FLATPAKREF_PATH} has nothing to install.`,);
    return;
  }
  /**
   Downloaded description file texts by name.
   */
  const descriptions = new Map<string, string>();
  for (const name of [FLATPAKREPO_FILE, FLATPAKREF_FILE,]) {
    /**
     Public address of one description file.
     */
    const url = `${baseUrl}/${name}`;
    /**
     Where it is saved.
     */
    const output = join(
      workDir,
      name,
    );
    const answer = await downloadPublicFile({
      url,
      output,
      cwd: workDir,
    },);
    if (!arrivedAtHttp200(answer,)) {
      recordFailure(failures, `The Flatpak description file ${name} could not be downloaded from ${url} (curl exit ${String(answer.exitStatus,)}, HTTP ${String(answer.httpStatus,)}).`,);
      return;
    }
    descriptions.set(
      name,
      await readFile(
        output,
        'utf8',
      ),
    );
  }
  /**
   Fingerprints named by the repository description.
   */
  const repoKeys = await publishedKeyFingerprints({
    descriptionName: FLATPAKREPO_FILE,
    text: descriptions.get(FLATPAKREPO_FILE,) ?? '',
    workDir,
    failures,
  },);
  /**
   Fingerprints named by the app description the install reads.
   */
  const refKeys = await publishedKeyFingerprints({
    descriptionName: FLATPAKREF_FILE,
    text: descriptions.get(FLATPAKREF_FILE,) ?? '',
    workDir,
    failures,
  },);
  if ((repoKeys === undefined) || (refKeys === undefined)) return;
  /**
   Both descriptions' key sets as text, to compare.
   */
  const repoKeysText = repoKeys.toSorted()
    .join(', ',);
  const refKeysText = refKeys.toSorted()
    .join(', ',);
  if (repoKeysText !== refKeysText) {
    recordFailure(failures, `The Flatpak repository's two description files name different signing keys: ${FLATPAKREPO_FILE} names ${repoKeysText} and ${FLATPAKREF_FILE} names ${refKeysText}.`,);
  }
  /**
   The throwaway installation and its folders.
   */
  const throwaway = await throwawayInstallation(workDir,);
  /**
   Documented install address from the player's own repository.
   */
  const flatpakrefUrl = `${baseUrl}/${FLATPAKREF_PATH}`;
  /**
   The install as the README gives it, with no question asked.
   */
  const installed = await runProgram({
    file: 'flatpak',
    args: [
      'install',
      '--user',
      '--noninteractive',
      '--assumeyes',
      flatpakrefUrl,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: workDir,
    env: throwaway.env,
  },);
  if (installed.status !== 0) {
    recordFailure(failures, `The documented Flatpak install command (flatpak install --user ${flatpakrefUrl}) failed with exit status ${String(installed.status,)}: ${shortErrorText(installed.stderr || installed.stdout,)}`,);
    return;
  }
  say(`installed ${FLATPAK_APPLICATION_ID} from ${flatpakrefUrl}`,);
  /**
   What `flatpak info --user` printed.
   */
  const info = await runProgram({
    file: 'flatpak',
    args: [
      'info',
      '--user',
      FLATPAK_APPLICATION_ID,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: workDir,
    env: throwaway.env,
  },);
  if (info.status !== 0) {
    recordFailure(failures, `flatpak info --user ${FLATPAK_APPLICATION_ID} failed with exit status ${String(info.status,)}: ${shortErrorText(info.stderr || info.stdout,)}`,);
    return;
  }
  /**
   Version line of `flatpak info`.
   */
  const infoVersion = info.stdout.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .find(function versionLine(line: string,): boolean {
      return line.startsWith('Version:',);
    },);
  if (infoVersion === undefined) {
    recordFailure(failures, `The installed Flatpak reports no Version line in flatpak info, so its version could not be compared with ${version}.`,);
  }
  else {
    /**
     Version flatpak info reports.
     */
    const reported = infoVersion.slice('Version:'.length,)
      .trim();
    if (reported !== version) {
      recordFailure(failures, `The installed Flatpak reports version "${reported}"; the release is ${version}.`,);
    }
    else {
      say(`Flatpak info version ${reported}`,);
    }
  }
  /**
   The installed program's answer to `--version`.
   */
  const printed = await runProgram({
    file: 'flatpak',
    args: [
      'run',
      '--user',
      FLATPAK_APPLICATION_ID,
      '--version',
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: workDir,
    env: throwaway.env,
  },);
  /**
   The line the installed program printed.
   */
  const versionLine = withoutTrailingLineBreaks(printed.stdout,);
  /**
   The line it must print.
   */
  const expectedLine = `music-player ${version}`;
  if (printed.status !== 0) {
    recordFailure(failures, `The installed Flatpak program exited ${String(printed.status,)} for --version: ${shortErrorText(printed.stderr || printed.stdout,)}`,);
  }
  else if (versionLine !== expectedLine) {
    recordFailure(failures, `The installed Flatpak program printed "${versionLine}" for --version; expected "${expectedLine}".`,);
  }
  else {
    say(`Flatpak --version: ${versionLine}`,);
  }
  /**
   Text of the throwaway installation's repository config.
   */
  const repositoryConfigPath = join(
    throwaway.env['FLATPAK_USER_DIR'] ?? '',
    'repo',
    'config',
  );
  /**
   Whether the config file exists.
   */
  const configFacts = await pathFacts(repositoryConfigPath,);
  if (!configFacts.isFile) {
    recordFailure(failures, `The installed Flatpak left no repository config at ${repositoryConfigPath}, so its signing key could not be read.`,);
    return;
  }
  /**
   Name of the remote installed from the player's repository.
   */
  const remote = remoteForRepository({
    repositoryConfig: await readFile(
      repositoryConfigPath,
      'utf8',
    ),
    baseUrl,
  },);
  if (remote === undefined) {
    recordFailure(failures, `The installed Flatpak has no remote whose URL is ${baseUrl}/repo, so the repository it installed from could not be identified.`,);
    return;
  }
  /**
   Trusted keyring of that remote.
   */
  const trustedKeysPath = join(
    throwaway.env['FLATPAK_USER_DIR'] ?? '',
    'repo',
    `${remote}.trustedkeys.gpg`,
  );
  if (!(await pathFacts(trustedKeysPath,)).isFile) {
    recordFailure(failures, `The installed Flatpak remote ${remote} has no trusted keyring at ${trustedKeysPath}, so its signing key could not be compared with the published description.`,);
  }
  else {
    /**
     Keys the installed remote trusts.
     */
    const trusted = await fingerprintsOfKeyFile({
      keyFile: trustedKeysPath,
      cwd: workDir,
    },);
    if (trusted.fingerprints === undefined) {
      recordFailure(failures, `The signing keyring of the installed Flatpak remote ${remote} could not be read: ${trusted.error ?? 'no key found'}`,);
    }
    else {
      /**
       Installed remote's fingerprints as text.
       */
      const installedKeysText = trusted.fingerprints.toSorted()
        .join(', ',);
      if (installedKeysText !== refKeysText) {
        recordFailure(failures, `The installed Flatpak remote ${remote} trusts signing key(s) ${installedKeysText || 'none'}, but ${FLATPAKREF_FILE} names ${refKeysText}.`,);
      }
      else {
        say(`Flatpak signing key ${installedKeysText}`,);
      }
    }
  }
  try {
    await startWindow({
      home: throwaway.home,
      runtime: throwaway.runtime,
      out: throwaway.out,
      env: throwaway.env,
    },);
  }
  catch (error) {
    recordFailure(failures, `The installed Flatpak did not start and stay up in a headless compositor: ${error instanceof StepExitError ? 'its log or the compositor\'s log was printed above and has no window or has a panic' : String(error,)}.`,);
  }
}
