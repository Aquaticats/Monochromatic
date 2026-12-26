/**
 The player's own Flatpak repository as a client sees it: its public description files and summary, and the throwaway
 installation the install command writes into.

 @module
 */

import {
  chmod,
  mkdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  HTTP_OK_STATUS,
  type HttpAnswer,
  probeHttp,
} from './music-player-release-public-http.ts';
import {
  failureRecorder,
  type ReleaseCheckFailure,
} from './music-player-release-public-result.ts';
import {
  FLATPAKREF_FILE,
} from './music-player-release-public-flatpak-signing-keys.ts';

export {
  FLATPAKREPO_FILE,
  FLATPAKREF_FILE,
} from './music-player-release-public-flatpak-signing-keys.ts';

/**
 Worker origin of the deployed Flatpak repository, where the documented install address lives.
 */
export const FLATPAK_REPOSITORY_URL = 'https://music-player-flatpak.aquaticat.workers.dev';

/**
 Path of the documented install address, relative to the repository origin.
 */
export const FLATPAKREF_PATH: string = FLATPAKREF_FILE;

/**
 One repository path and the answer its probe got.
 */
type ProbedRepositoryPath = {
  readonly url: string;
  readonly answer: HttpAnswer;
};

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
 One throwaway installation's folders and environment.
 */
export type ThrowawayInstallation = {
  /**
   Environment for every Flatpak command of the check.
   */
  readonly env: Readonly<Record<string, string>>;
  /**
   The throwaway person's home folder.
   */
  readonly home: string;
  /**
   Their `XDG_RUNTIME_DIR`.
   */
  readonly runtime: string;
  /**
   Folder the player's and compositor's logs are kept in.
   */
  readonly out: string;
  /**
   Their Flatpak installation root.
   */
  readonly flatpakUserDir: string;
};

/**
 Asks for the repository's description files, summary and config, saying plainly that the repository is empty or not
 published when any answer is not HTTP 200.

 @param baseUrl - Repository origin with no trailing slash

 @param workDir - Scratch folder

 @param failures - Failure list the check collects into

 @returns true when every repository file answered 200

 @example
 ```ts
 const published = await probeFlatpakRepository({ baseUrl, workDir, failures });
 ```
 */
export async function probeFlatpakRepository(
  {
    baseUrl,
    workDir,
    failures,
  }: {
    readonly baseUrl: string;
    readonly workDir: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<boolean> {
  /**
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
  /**
   Answers for every repository path, in the same order.
   */
  const answers = await Promise.all(REPOSITORY_PATHS.map(async function probeOne(
    path: string,
    index: number,
  ): Promise<ProbedRepositoryPath> {
    /**
     Public address of one repository file.
     */
    const url = `${baseUrl}/${path}`;
    /**
     The probe's answer.
     */
    const answer = await probeHttp({
      url,
      scratchFile: join(
        workDir,
        `flatpak-probe-${String(index,)}`,
      ),
      cwd: workDir,
    },);
    return {
      url,
      answer,
    };
  },),);
  /**
   Repository files that did not answer HTTP 200.
   */
  const missing = answers.filter(function didNotAnswer(entry: ProbedRepositoryPath,) {
    /**
     The probe's answer.
     */
    const { answer } = entry;
    /**
     Its HTTP status.
     */
    const { httpStatus } = answer;
    /**
     Its curl exit status.
     */
    const { exitStatus } = answer;
    return (httpStatus !== HTTP_OK_STATUS) || (exitStatus !== 0);
  },);
  if (missing.length === 0) return true;
  /**
   One description per failed probe.
   */
  const describedLines = missing.map(function describe(entry: ProbedRepositoryPath,) {
    /**
     The probe's answer.
     */
    const { answer } = entry;
    /**
     The probe's URL.
     */
    const { url } = entry;
    /**
     Its HTTP status.
     */
    const { httpStatus } = answer;
    /**
     Its curl exit status.
     */
    const { exitStatus } = answer;
    return `${url} (HTTP ${String(httpStatus,)}, curl exit ${String(exitStatus,)})`;
  },);
  /**
   The failed URLs with their answers, joined for one sentence.
   */
  const described = describedLines.join('; ',);
  recordFailure(`The player's Flatpak repository at ${baseUrl} is empty or not published: ${described}. The publish-flatpak job uploads the release's Flatpak, its description files and its signed summary there; until it has, the documented install command ${baseUrl}/${FLATPAKREF_PATH} has nothing to install.`,);
  return false;
}

/**
 Normalizes a URL by dropping its trailing slashes.

 @param value - URL text

 @returns The URL without trailing slashes

 @example
 ```ts
 const origin = stripTrailingSlashes('https://example.invalid/');
 ```
 */
export function stripTrailingSlashes(value: string,): string {
  for (let end = value.length; end > 0; end -= 1) {
    if (value[end - 1] !== '/') return value.slice(
      0,
      end,
    );
  }
  return '';
}

/**
 Makes the throwaway installation environment: its own home, config, data, cache, runtime and Flatpak installation, so
 nothing of the runner or a previous run is read or changed.

 @param workDir - Scratch folder

 @returns The environment and the folders to hand to later steps

 @example
 ```ts
 const throwaway = await throwawayInstallation(workDir);
 ```
 */
export async function throwawayInstallation(workDir: string,): Promise<ThrowawayInstallation> {
  /**
   Root of the throwaway installation.
   */
  const root = join(
    workDir,
    'flatpak-installation',
  );
  /**
   The throwaway person's home folder.
   */
  const home = join(
    root,
    'home',
  );
  /**
   Their runtime folder, with a short path: Flatpak's bus proxies listen on
   `.dbus-proxy/session-bus-proxy-XXXXXX` in it, and Linux takes at most 107 bytes for the path of a socket
   (`man 7 unix`). Under the installation's own folder it would be 123 on the runner; at 112, on a rented machine,
   no Flatpak started.
   */
  const runtime = join(
    workDir,
    'run',
  );
  /**
   Folder the player's and compositor's logs are kept in.
   */
  const out = join(
    root,
    'out',
  );
  /**
   Their Flatpak installation root.
   */
  const flatpakUserDir = join(
    root,
    'installation',
  );
  await Promise.all([
    root,
    runtime,
  ].map(async function removeOld(folder: string,): Promise<void> {
    await rm(
      folder,
      {
        recursive: true,
        force: true,
      },
    );
  },),);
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
      FLATPAK_USER_DIR: flatpakUserDir,
    },
    home,
    runtime,
    out,
    flatpakUserDir,
  };
}

/**
 The Flatpak remote whose URL is the player's own repository, read from the throwaway installation's repo config.

 @param repositoryConfig - Text of the installation's `repo/config`

 @param baseUrl - Repository origin with no trailing slash

 @returns The remote name, or the empty string when no remote names that URL

 @example
 ```ts
 const remote = remoteForRepository({ repositoryConfig: text, baseUrl, });
 ```
 */
export function remoteForRepository(
  {
    repositoryConfig,
    baseUrl,
  }: {
    readonly repositoryConfig: string;
    readonly baseUrl: string;
  },
): string {
  /**
   Repository URL the installed remote must name.
   */
  const wanted = `${baseUrl}/repo`;
  /**
   Omitted remote sections, each starting with the remote's name.
   */
  const remoteSections = repositoryConfig.split('[remote "')
    .slice(1,);
  for (const section of remoteSections) {
    /**
     Where the remote name ends.
     */
    const nameEnd = section.indexOf('"]',);
    if (nameEnd === (-1)) continue;
    /**
     Name of this remote.
     */
    const name = section.slice(
      0,
      nameEnd,
    );
    /**
     The remote's URL line, when it has one.
     */
    const urlLine = section.split('\n',)
      .map(function trimmed(line: string,): string {
        return line.trim();
      },)
      .find(function isUrl(line: string,): boolean {
        return line.startsWith('url=',);
      },);
    if (urlLine === undefined) continue;
    /**
     URL value without its key.
     */
    const url = urlLine.slice('url='.length,);
    if (stripTrailingSlashes(url,) === wanted) return name;
  }
  return '';
}
