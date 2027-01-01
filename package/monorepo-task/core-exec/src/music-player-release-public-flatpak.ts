/**
 The Flatpak of a public release as a person installs it from the player's own repository: installs with the command the
 README gives into a throwaway user installation, compares the installed version and the remote's signing key with the
 published release, starts the program with `--version`, and opens it once on a headless compositor.

 @module
 */

import {
  readFile,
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
  FLATPAKREF_PATH,
  FLATPAK_REPOSITORY_URL,
  probeFlatpakRepository,
  remoteForRepository,
  stripTrailingSlashes,
  throwawayInstallation,
} from './music-player-release-public-flatpak-repository.ts';
import {
  FLATPAKREF_FILE,
  PUBLISHED_KEY_UNREADABLE,
  publishedFlatpakKeys,
} from './music-player-release-public-flatpak-signing-keys.ts';
import { fingerprintsOfKeyFile, } from './gpg-key-fingerprints.ts';
import {
  failureRecorder,
  type ReleaseCheckFailure,
  shortErrorText,
} from './music-player-release-public-result.ts';
import {
  FLATPAK_APPLICATION_ID,
} from './music-player-release-platforms.ts';

/**
 Line prefix flatpak info prints before the app's version.
 */
const INFO_VERSION_PREFIX = 'Version:';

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
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
  /**
   Repository origin, which a trial can point elsewhere.
   */
  const baseUrl = stripTrailingSlashes(
    process.env
      .FLATPAK_REPOSITORY_URL
      ?? FLATPAK_REPOSITORY_URL,
  );
  if (!(await probeFlatpakRepository({
    baseUrl,
    workDir,
    failures,
  },))) return;
  /**
   Signing keys the two description files name.
   */
  const keys = await publishedFlatpakKeys({
    baseUrl,
    workDir,
    failures,
  },);
  if (keys === PUBLISHED_KEY_UNREADABLE) return;
  /**
   Keys the repository description names.
   */
  const { repoKeys } = keys;
  /**
   Keys the app description names.
   */
  const { refKeys } = keys;
  /**
   Repository description's keys in one order.
   */
  const sortedRepoKeys = repoKeys.toSorted();
  /**
   Repository description's key set as text.
   */
  const repoKeysText = sortedRepoKeys.join(', ',);
  /**
   App description's keys in one order.
   */
  const sortedRefKeys = refKeys.toSorted();
  /**
   App description's key set as text.
   */
  const refKeysText = sortedRefKeys.join(', ',);
  if (repoKeysText !== refKeysText) {
    recordFailure(`The Flatpak repository's two description files name different signing keys: music-player.flatpakrepo names ${repoKeysText} and ${FLATPAKREF_FILE} names ${refKeysText}.`,);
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
    recordFailure(`The documented Flatpak install command (flatpak install --user ${flatpakrefUrl}) failed with exit status ${String(installed.status,)}: ${shortErrorText(installed.stderr || installed.stdout,)}`,);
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
    recordFailure(`flatpak info --user ${FLATPAK_APPLICATION_ID} failed with exit status ${String(info.status,)}: ${shortErrorText(info.stderr || info.stdout,)}`,);
    return;
  }
  /**
   Standard output of `flatpak info`.
   */
  const infoOutput = info.stdout;
  /**
   Lines of `flatpak info`.
   */
  const infoLines = infoOutput.split('\n',);
  /**
   Lines of `flatpak info` with surrounding spaces removed.
   */
  const trimmedInfoLines = infoLines.map(function trimmed(line: string,): string {
    return line.trim();
  },);
  /**
   Version line of `flatpak info`.
   */
  const infoVersion = trimmedInfoLines.find(function versionLine(line: string,): boolean {
    return line.startsWith(INFO_VERSION_PREFIX,);
  },);
  if (infoVersion === undefined) {
    recordFailure(`The installed Flatpak reports no Version line in flatpak info, so its version could not be compared with ${version}.`,);
  }
  else {
    /**
     Version flatpak info reports.
     */
    const reported = infoVersion.slice(INFO_VERSION_PREFIX.length,)
      .trim();
    if (reported !== version) {
      recordFailure(`The installed Flatpak reports version "${reported}"; the release is ${version}.`,);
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
    recordFailure(`The installed Flatpak program exited ${String(printed.status,)} for --version: ${shortErrorText(printed.stderr || printed.stdout,)}`,);
  }
  else if (versionLine !== expectedLine) {
    recordFailure(`The installed Flatpak program printed "${versionLine}" for --version; expected "${expectedLine}".`,);
  }
  else {
    say(`Flatpak --version: ${versionLine}`,);
  }
  /**
   Path of the throwaway installation's repository config.
   */
  const repositoryConfigPath = join(
    throwaway.flatpakUserDir,
    'repo',
    'config',
  );
  if (!(await pathFacts(repositoryConfigPath,)).isFile) {
    recordFailure(`The installed Flatpak left no repository config at ${repositoryConfigPath}, so its signing key could not be read.`,);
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
  if (remote === '') {
    recordFailure(`The installed Flatpak has no remote whose URL is ${baseUrl}/repo, so the repository it installed from could not be identified.`,);
    return;
  }
  /**
   Trusted keyring of that remote.
   */
  const trustedKeysPath = join(
    throwaway.flatpakUserDir,
    'repo',
    `${remote}.trustedkeys.gpg`,
  );
  if (!(await pathFacts(trustedKeysPath,)).isFile) {
    recordFailure(`The installed Flatpak remote ${remote} has no trusted keyring at ${trustedKeysPath}, so its signing key could not be compared with the published description.`,);
  }
  else {
    /**
     Keys the installed remote trusts.
     */
    const trusted = await fingerprintsOfKeyFile({
      keyFile: trustedKeysPath,
      cwd: workDir,
    },);
    if (trusted.error !== '') {
      recordFailure(`The signing keyring of the installed Flatpak remote ${remote} could not be read: ${trusted.error}`,);
    }
    else {
      /**
       Installed remote's fingerprints.
       */
      const trustedFingerprints = trusted.fingerprints;
      /**
       Installed remote's fingerprints in one order.
       */
      const sortedTrustedKeys = trustedFingerprints.toSorted();
      /**
       Installed remote's fingerprints as text.
       */
      const installedKeysText = sortedTrustedKeys.join(', ',);
      if (installedKeysText !== refKeysText) {
        recordFailure(`The installed Flatpak remote ${remote} trusts signing key(s) ${installedKeysText || 'none'}, but ${FLATPAKREF_FILE} names ${refKeysText}.`,);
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
    recordFailure(`The installed Flatpak did not start and stay up in a headless compositor: ${error instanceof StepExitError ? 'its log or the compositor\'s log was printed above and has no window or has a panic' : String(error,)}.`,);
  }
}
