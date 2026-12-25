/**
 Installing cargo-nextest on a Windows runner from its release archive, whose SHA-256 is checked before it is unpacked.

 The repository's own tool setup publishes programs for Linux runners alone, because `chromapm.lock.json` records no
 Windows archive, so a Windows job downloads nextest here. The programs it starts (`mkdir`, `curl`, `sha256sum`, `tar`
 and `cygpath`) are the ones of Git for Windows, so the step that calls it runs under `shell: bash`.

 Imports only `node:` modules and sibling files that do, because a job runs it with the runner's own Node.

 @module
 */

import { loadDownloadRetry, } from './load-download-retry.ts';
import {
  appendToRunnerFile,
  runProgram,
  runProgramOrEnd,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

//region The release archive

/**
 Where the releases of nextest are downloaded from.
 */
const RELEASE_DOWNLOADS = 'https://github.com/nextest-rs/nextest/releases/download';

/**
 The `curl` words every download of this module starts with: HTTPS alone, redirects followed, and a failed request
 ending the step.
 */
export const DOWNLOAD_ARGUMENTS: readonly string[] = [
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

//endregion The release archive

//region Installing

/**
 Downloads one nextest archive, checks its SHA-256, unpacks it and puts it on `PATH` for the later steps of the job.

 @param version - the nextest version

 @param target - the CPU and operating system part of the archive name

 @param sha256 - the archive's SHA-256, which is checked before anything is unpacked

 @param runnerTemp - the runner's temporary folder

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await installNextestOnWindows({ version: '0.9.154', target: 'x86_64-pc-windows-msvc', sha256, runnerTemp });
 ```
 */
export async function installNextestOnWindows({
  version,
  target,
  sha256,
  runnerTemp,
}: {
  readonly version: string;
  readonly target: string;
  readonly sha256: string;
  readonly runnerTemp: string;
},): Promise<void> {
  /**
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  /**
   The archive file name.
   */
  const archive = `${releaseNameOf({
    version,
    target,
  },)}.tar.gz`;
  /**
   Where nextest is unpacked and put on PATH.
   */
  const dest = `${runnerTemp}/nextest`;
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      dest,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'curl',
    args: [
      ...DOWNLOAD_ARGUMENTS,
      ...curlDownloadRetryFlags(),
      '--output',
      `${dest}/${archive}`,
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
    file: 'sha256sum',
    args: ['--check',],
    input: `${sha256}  ${dest}/${archive}\n`,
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
    cwd: dest,
  },);
  /**
   What `cygpath --windows` prints for the unpacked directory.
   */
  const windowsPathRun = await runProgram({
    file: 'cygpath',
    args: [
      '--windows',
      dest,
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (windowsPathRun.status !== 0)
    throw new StepExitError(windowsPathRun.status,);
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${withoutTrailingLineBreaks(windowsPathRun.stdout,)}\n`,
  },);
}

//endregion Installing
