/**
 The step of `.github/actions/pants-setup` that installs Node from the archive nodejs.org publishes and puts it on `PATH`.

 On Linux and macOS the archive of the pinned version is the row of `chromapm.lock.json`, checked against the SHA-256 recorded
 there. The lock records no Windows archive, and no archive of a version the `node-version` input names beside the pinned one:
 those are checked against the `SHASUMS256.txt` of the release. That list comes from the same server as the archive, so it
 shows the transfer arrived whole, not where the file came from.

 @module
 */

import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  readJsonFile,
  requiredEnvironment,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';
import {
  fetchFile,
  listedSha256,
  requireSha256,
} from './pants-setup-download.ts';
import {
  addToPath,
  exactVersion,
  LOCK_PATH,
  lockText,
  RUNNER_PLATFORMS,
  type RunnerPlatform,
  withPathFirst,
} from './pants-setup-values.ts';

//region What to download

/**
 Where one Node archive is, and the digest it must have.
 */
type ArchiveSource = {
  /**
   Address of the archive.
   */
  readonly url: string;
  /**
   SHA-256 it must have.
   */
  readonly sha256: string;
  /**
   Where that digest is recorded.
   */
  readonly recordedBy: string;
};

/**
 The lock's row for this platform, when the version asked for is the pinned one and the platform has rows at all.

 @param version - Version to install

 @param platform - Names of this runner platform

 @returns The source, or nothing when the lock cannot answer for this version and platform

 @throws {@link StepExitError} With status 1 when the pinned version has no address or SHA-256 for a platform the lock serves

 @example
 ```ts
 const [source] = await lockedSources({ version, platform, },);
 ```
 */
async function lockedSources(
  {
    version,
    platform,
  }: {
    readonly version: string;
    readonly platform: RunnerPlatform;
  },
): Promise<readonly ArchiveSource[]> {
  /**
   The platform's id in the lock.
   */
  const { lockPlatform, } = platform;
  if (lockPlatform === undefined)
    return [];
  /**
   The lock.
   */
  const lock = await readJsonFile(LOCK_PATH,);
  if (version !== lockText({
    lock,
    keys: [
      'tools',
      'node',
      'version',
    ],
  },))
    return [];
  /**
   Keys that lead to this platform's archive row.
   */
  const row = [
    'tools',
    'node',
    'artifacts',
    lockPlatform,
  ];
  /**
   Address the lock records.
   */
  const url = lockText({
    lock,
    keys: [
      ...row,
      'url',
    ],
  },);
  /**
   Digest the lock records.
   */
  const sha256 = lockText({
    lock,
    keys: [
      ...row,
      'sha256',
    ],
  },);
  if ((url === '') || (sha256 === ''))
    failWith({
      message: `::error::pants-setup: ${LOCK_PATH} has no node url and sha256 for ${lockPlatform}; run 'chromapm update'.`,
      status: 1,
    },);
  return [
    {
      url,
      sha256,
      recordedBy: LOCK_PATH,
    },
  ];
}

/**
 The release's own file and digest, for what the lock does not record.

 @param version - Version to install

 @param fileName - Name of the archive in the release

 @param folder - Folder to download the digest list into

 @returns The source

 @throws {@link StepExitError} With status 1 when the list does not name the file, or with curl's status

 @example
 ```ts
 const source = await releaseSource({ version, fileName, folder, },);
 ```
 */
async function releaseSource(
  {
    version,
    fileName,
    folder,
  }: {
    readonly version: string;
    readonly fileName: string;
    readonly folder: string;
  },
): Promise<ArchiveSource> {
  /**
   Where the release's files are.
   */
  const release = `https://nodejs.org/dist/v${version}`;
  /**
   The release's digest list.
   */
  const recordedBy = `${release}/SHASUMS256.txt`;
  /**
   Where the list lands.
   */
  const list = join(
    folder,
    `node-v${version}-SHASUMS256.txt`,
  );
  await fetchFile({
    url: recordedBy,
    output: list,
  },);
  /**
   The archive's digest in that list.
   */
  const sha256 = listedSha256({
    list: await readFile(
      list,
      'utf8',
    ),
    fileName,
  },);
  if (sha256 === '')
    failWith({
      message: `::error::pants-setup: ${recordedBy} does not list ${fileName}, so it cannot be checked and was not downloaded.`,
      status: 1,
    },);
  say(`pants-setup: ${LOCK_PATH} records no archive ${fileName}; it is checked against the release's own list, which shows a whole transfer and not its origin`,);
  return {
    url: `${release}/${fileName}`,
    sha256,
    recordedBy,
  };
}

//endregion What to download

//region Unpacking

/**
 Unpacks a Linux or macOS archive, whose one top folder holds `bin`, `lib` and the rest.

 @param archive - Checked archive

 @param folder - `RUNNER_TEMP`

 @param version - Version installed

 @returns The folder that holds `node` and `npm`

 @throws {@link StepExitError} With tar's status

 @example
 ```ts
 const bin = await unpackTarball({ archive, folder, version, },);
 ```
 */
async function unpackTarball(
  {
    archive,
    folder,
    version,
  }: {
    readonly archive: string;
    readonly folder: string;
    readonly version: string;
  },
): Promise<string> {
  /**
   Folder the archive's contents land in.
   */
  const installed = join(
    folder,
    `node-${version}`,
  );
  await mkdir(
    installed,
    { recursive: true, },
  );
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      installed,
      '--strip-components=1',
    ],
    cwd: process.cwd(),
  },);
  return join(
    installed,
    'bin',
  );
}

/**
 Unpacks a Windows zip with the `tar.exe` of Windows itself. It is named by its full path: the step runs under Git's bash,
 whose own GNU `tar` comes first on `PATH` and takes the colon of `D:\` for the name of another machine.

 @param archive - Checked zip

 @param folder - `RUNNER_TEMP`

 @param version - Version installed

 @param top - Name of the one folder the zip holds

 @returns The folder that holds `node.exe` and `npm.cmd`

 @throws {@link StepExitError} With tar's status

 @example
 ```ts
 const root = await unpackZip({ archive, folder, version, top: 'node-v26.15.1-win-x64', },);
 ```
 */
async function unpackZip(
  {
    archive,
    folder,
    version,
    top,
  }: {
    readonly archive: string;
    readonly folder: string;
    readonly version: string;
    readonly top: string;
  },
): Promise<string> {
  /**
   Folder the zip's contents land in.
   */
  const stage = join(
    folder,
    `node-stage-${version}`,
  );
  await mkdir(
    stage,
    { recursive: true, },
  );
  await runProgramOrEnd({
    file: join(
      requiredEnvironment('SystemRoot',),
      'System32',
      'tar.exe',
    ),
    args: [
      '-xf',
      archive,
      '-C',
      stage,
    ],
    cwd: process.cwd(),
  },);
  return join(
    stage,
    top,
  );
}

//endregion Unpacking

/**
 Installs the Node version the job asks for and puts it on `PATH`.

 Reads `NODE_VERSION`, `RUNNER_PLATFORM` (`<runner.os>-<runner.arch>`), `RUNNER_TEMP` and `GITHUB_PATH`, and on Windows
 `SystemRoot`.

 @throws {@link StepExitError} With status 1 for an unsupported runner, a misspelled version or a wrong checksum, or with
   the status of the failing download, `tar`, `node` or `npm`

 @example
 ```ts
 await installNode();
 ```
 */
export async function installNode(): Promise<void> {
  /**
   Version to install.
   */
  const version = exactVersion({
    version: requiredEnvironment('NODE_VERSION',),
    what: 'the Node version',
  },);
  /**
   The runner platform, such as `Linux-X64`.
   */
  const runnerPlatform = requiredEnvironment('RUNNER_PLATFORM',);
  /**
   Names of this platform.
   */
  const platform = RUNNER_PLATFORMS.get(runnerPlatform,);
  if (platform === undefined)
    failWith({
      message: `::error::pants-setup: unsupported runner ${runnerPlatform}. Node is installed on ${[...RUNNER_PLATFORMS.keys(),].join(', ',)}.`,
      status: 1,
    },);
  /**
   Where the download and the installation go.
   */
  const folder = requiredEnvironment('RUNNER_TEMP',);
  /**
   Whether this is a Windows runner, whose release is a zip.
   */
  const windows = runnerPlatform.startsWith('Windows-',);
  /**
   Name of the release's one top folder.
   */
  const top = `node-v${version}-${platform.nodeName}`;
  /**
   Name of the archive in the release.
   */
  const fileName = `${top}${windows ? '.zip' : '.tar.gz'}`;
  /**
   The lock's answer, when it has one.
   */
  const [locked,] = await lockedSources({
    version,
    platform,
  },);
  /**
   Where to download from and what to check against.
   */
  const source = locked ?? await releaseSource({
    version,
    fileName,
    folder,
  },);
  /**
   Where the archive lands.
   */
  const archive = join(
    folder,
    fileName,
  );
  await fetchFile({
    url: source.url,
    output: archive,
  },);
  await requireSha256({
    path: archive,
    expected: source.sha256,
    recordedBy: source.recordedBy,
  },);
  /**
   The folder that goes on `PATH`.
   */
  const programs = windows
    ? await unpackZip({
      archive,
      folder,
      version,
      top,
    },)
    : await unpackTarball({
      archive,
      folder,
      version,
    },);
  // Both run before the folder goes on PATH; npm is a script that looks for `node` on PATH, so it gets this one first.
  await runProgramOrEnd({
    file: join(
      programs,
      windows ? 'node.exe' : 'node',
    ),
    args: ['--version',],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: join(
      programs,
      windows ? 'npm.cmd' : 'npm',
    ),
    args: ['--version',],
    cwd: process.cwd(),
    env: withPathFirst(programs,),
  },);
  await addToPath([programs,],);
}
