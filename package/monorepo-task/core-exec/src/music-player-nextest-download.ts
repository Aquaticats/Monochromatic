/**
 Downloading one cargo-nextest release archive of the Music Player's test steps: the macOS desktop job and the Flatpak
 job each put the program in a folder of their own, and each records the archive's SHA-256 beside its version.

 @module
 */

import { loadDownloadRetry, } from './load-download-retry.ts';
import {
  runProgram,
  runProgramOrEnd,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  DOWNLOAD_ARGUMENTS,
  releaseAddressOf,
} from './windows-nextest-install.ts';

/**
 Downloads a cargo-nextest archive into a folder, checks its SHA-256 and unpacks it there; an archive whose SHA-256
 differs is not unpacked.

 @param version - Version of cargo-nextest, which names the release the archive is in

 @param archive - File name of the archive in that release

 @param sha256 - SHA-256 the caller records for that file

 @param destination - Folder that receives the archive and the program, made when absent

 @param checksumProgram - The runner's program that checks `digest  path` lines: `sha256sum` or `shasum`

 @param checksumArguments - Its arguments

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await downloadNextestArchive({ version: '0.9.148', archive, sha256, destination, checksumProgram: 'sha256sum', checksumArguments: ['--check'], },);
 ```
 */
export async function downloadNextestArchive(
  {
    version,
    archive,
    sha256,
    destination,
    checksumProgram,
    checksumArguments,
  }: {
    readonly version: string;
    readonly archive: string;
    readonly sha256: string;
    readonly destination: string;
    readonly checksumProgram: string;
    readonly checksumArguments: readonly string[];
  },
): Promise<void> {
  /**
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  await runProgramOrEnd({
    file: 'mkdir',
    args: [
      '-p',
      destination,
    ],
    cwd: process.cwd(),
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
   Status of the checksum check.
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
}
