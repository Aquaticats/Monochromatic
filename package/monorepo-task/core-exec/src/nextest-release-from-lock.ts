/**
 The cargo-nextest release every runner installs: the version `chromapm.lock.json` records, and a download whose SHA-256
 is checked against the checksum file the release publishes beside the archive.

 The lock holds the version and no platform archive, because `cargo-nextest`'s row installs from crates.io on Linux. So a
 runner that needs the binary downloads the release archive, reads the digest the release publishes for that archive, and
 refuses to unpack a download that does not match. The Windows crate tests and the Music Player's Windows, macOS and
 Flatpak test steps all install cargo-nextest this way, so the daily update moves every runner with the lock.

 Reads `chromapm.lock.json` from the current directory. Imports only `node:` modules and sibling files that do, because
 the workflow runs it with the runner's Node.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { loadDownloadRetry, } from './load-download-retry.ts';
import {
  failWith,
  jsonAt,
  readJsonFile,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

//region The lock's row

/**
 File the version is read from, at the repository root.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 Keys of the row that records the nextest version in {@link LOCK_PATH}.
 */
const NEXTEST_VERSION_KEYS = [
  'tools',
  'cargo:cargo-nextest',
  'version',
] as const;

/**
 The cargo-nextest version the lock records.

 @returns the version string

 @throws {@link StepExitError} With status 1 when the lock records no version

 @example
 ```ts
 const version = await lockedNextestVersion();
 ```
 */
export async function lockedNextestVersion(): Promise<string> {
  /**
   The version the lock records, of any JSON type.
   */
  const version: unknown = jsonAt({
    value: await readJsonFile(LOCK_PATH,),
    keys: NEXTEST_VERSION_KEYS,
  },);
  if (((typeof version) !== 'string') || (version === '')) {
    failWith({
      message: `::error::${LOCK_PATH} records no version of cargo-nextest at .tools."cargo:cargo-nextest".version, so nothing was installed.`,
      status: 1,
    },);
  }
  return version;
}

//endregion The lock's row

//region The release archive

/**
 Where the releases of nextest are downloaded from.
 */
const RELEASE_DOWNLOADS = 'https://github.com/nextest-rs/nextest/releases/download';

/**
 The `curl` words every download of this module starts with: HTTPS alone, redirects followed, and a failed request
 ending the step.
 */
const DOWNLOAD_ARGUMENTS: readonly string[] = [
  '--proto',
  '=https',
  '--tlsv1.2',
  '--location',
  '--silent',
  '--show-error',
  '--fail',
];

/**
 The address one file of a nextest release is downloaded from.

 @param version - the nextest version

 @param file - the file's name in that release

 @returns its address

 @example
 ```ts
 releaseAddressOf({ version: '0.9.154', file: 'cargo-nextest-0.9.154-x86_64-pc-windows-msvc.tar.gz' });
 ```
 */
export function releaseAddressOf({
  version,
  file,
}: {
  readonly version: string;
  readonly file: string;
},): string {
  return `${RELEASE_DOWNLOADS}/cargo-nextest-${version}/${file}`;
}

/**
 The name nextest publishes one version and target under, without the ending that says what kind of file it is.

 @param version - the nextest version

 @param target - the CPU and operating system part, such as `x86_64-pc-windows-msvc`

 @returns the name

 @example
 ```ts
 releaseNameOf({ version: '0.9.154', target: 'x86_64-pc-windows-msvc' });
 ```
 */
export function releaseNameOf({
  version,
  target,
}: {
  readonly version: string;
  readonly target: string;
},): string {
  return `cargo-nextest-${version}-${target}`;
}

/**
 The SHA-256 one checksum file of a release records for one archive.

 A checksum file holds one line for each archive, as `sha256sum` writes them: the digest, a blank, a star, the name.

 @param text - the checksum file's text

 @param archive - the archive's name

 @returns the digest

 @throws {@link StepExitError} With status 1 when the file records no digest for the archive

 @example
 ```ts
 publishedDigestOf({ text: '${digest} *cargo-nextest-0.9.154-x86_64-pc-windows-msvc.tar.gz', archive });
 ```
 */
export function publishedDigestOf({
  text,
  archive,
}: {
  readonly text: string;
  readonly archive: string;
},): string {
  for (const line of text.split('\n',)) {
    /**
     The line's digest and file name, which blanks separate.
     */
    const [digest, name,] = line.trim()
      .split(' ',)
      .filter(function hasText(word: string,): boolean {
        return word !== '';
      },);
    if ((digest !== undefined) && ((name === `*${archive}`) || (name === archive))) return digest;
  }
  return failWith({
    message: `::error::The checksum file of the nextest release records no SHA-256 for ${archive}, so nothing was installed. It holds: ${text.trim()}`,
    status: 1,
  },);
}

//endregion The release archive

//region Installing the archive

/**
 Downloads a cargo-nextest archive for one version and target, checks it against the digest its release publishes, and
 unpacks it into a folder, printing the version the job installed.

 The archive is not unpacked when the published checksum file does not name it or the check fails.

 @param version - Version of cargo-nextest, which names the release the archive is in

 @param target - CPU and operating system part of the archive name

 @param destination - Folder that receives the archive and the program, made when absent

 @param checksumProgram - The runner's program that checks `digest  path` lines: `sha256sum` or `shasum`

 @param checksumArguments - Its arguments

 @throws {@link StepExitError} With the failing command's status, or with status 1 when the checksum file names no digest

 @example
 ```ts
 await downloadLockedNextestArchive({ version, target: 'universal-apple-darwin', destination, checksumProgram: 'shasum', checksumArguments: ['--algorithm', '256', '--check'], });
 ```
 */
export async function downloadLockedNextestArchive({
  version,
  target,
  destination,
  checksumProgram,
  checksumArguments,
}: {
  readonly version: string;
  readonly target: string;
  readonly destination: string;
  readonly checksumProgram: string;
  readonly checksumArguments: readonly string[];
},): Promise<void> {
  /**
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  /**
   The name the release publishes this version and target under.
   */
  const releaseName = releaseNameOf({
    version,
    target,
  },);
  /**
   The archive file name.
   */
  const archive = `${releaseName}.tar.gz`;
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      destination,
    ],
    cwd: process.cwd(),
  },);
  /**
   Where the release's checksum file is downloaded to.
   */
  const checksumFile = join(
    destination,
    `${releaseName}.sha256`,
  );
  await runProgramOrEnd({
    file: 'curl',
    args: [
      ...DOWNLOAD_ARGUMENTS,
      ...curlDownloadRetryFlags(),
      '--output',
      checksumFile,
      releaseAddressOf({
        version,
        file: `${releaseName}.sha256`,
      },),
    ],
    cwd: process.cwd(),
  },);
  /**
   The archive's digest, as the release's checksum file records it.
   */
  const sha256 = publishedDigestOf({
    text: await readFile(
      checksumFile,
      'utf8',
    ),
    archive,
  },);
  await runProgramOrEnd({
    file: 'curl',
    args: [
      ...DOWNLOAD_ARGUMENTS,
      ...curlDownloadRetryFlags(),
      '--output',
      `${destination}/${archive}`,
      releaseAddressOf({
        version,
        file: archive,
      },),
    ],
    cwd: process.cwd(),
  },);
  /**
   Status of the checksum check; the archive is not unpacked when it fails.
   */
  const checksum = await runProgram({
    file: checksumProgram,
    args: checksumArguments,
    input: `${sha256}  ${destination}/${archive}\n`,
    cwd: process.cwd(),
  },);
  if (checksum.status !== 0)
    throw new StepExitError(checksum.status,);
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
    ],
    cwd: destination,
  },);
  say(`installed cargo-nextest ${version} for ${target}`,);
}

//endregion Installing the archive
