/**
 The Linux x64 program of a public release: unpack the glibc archive and check that `--version` prints the release's
 version, the same first thing a person downloading that file runs.

 @module
 */

import {
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  isExecutable,
  pathFacts,
  runProgram,
  say,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  failureRecorder,
  type ReleaseCheckFailure,
  shortErrorText,
} from './music-player-release-public-result.ts';

/**
 Folder under the archive's top folder that holds the program.
 */
const PROGRAM_FOLDER = 'bin';

/**
 Program name inside the archive.
 */
const PROGRAM_NAME = 'music-player';

/**
 Checks the Linux x64 archive's program: unpacks it into a scratch folder and compares `--version` with the release's
 version.

 @param version - Product version the release publishes

 @param downloads - Folder holding the downloaded release files

 @param workDir - Scratch folder for the extracted archive

 @param failures - Failure list the check collects into

 @example
 ```ts
 await checkLinuxX64Program({ version, downloads, workDir, failures });
 ```
 */
export async function checkLinuxX64Program(
  {
    version,
    downloads,
    workDir,
    failures,
  }: {
    readonly version: string;
    readonly downloads: string;
    readonly workDir: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<void> {
  /**
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
  /**
   Release file name of the Linux x64 archive.
   */
  const archiveName = `music-player-${version}-linux-x64.tar.gz`;
  /**
   Path of the downloaded archive.
   */
  const archive = join(
    downloads,
    archiveName,
  );
  if (!(await pathFacts(archive,)).isFile) {
    recordFailure(`The Linux x64 program could not be started because ${archiveName} was not downloaded.`,);
    return;
  }
  /**
   Folder the archive is unpacked into.
   */
  const extracted = join(
    workDir,
    'linux-x64',
  );
  await mkdir(
    extracted,
    { recursive: true, },
  );
  /**
   What extracting the archive left.
   */
  const unpacked = await runProgram({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      extracted,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: workDir,
  },);
  if (unpacked.status !== 0) {
    recordFailure(`The Linux x64 archive ${archiveName} could not be unpacked with tar (exit ${String(unpacked.status,)}): ${shortErrorText(unpacked.stderr,)}`,);
    return;
  }
  /**
   Program path inside the unpacked archive.
   */
  const program = join(
    extracted,
    `music-player-${version}-linux-x64`,
    PROGRAM_FOLDER,
    PROGRAM_NAME,
  );
  if (!(await isExecutable(program,))) {
    recordFailure(`The Linux x64 archive ${archiveName} holds no runnable program at music-player-${version}-linux-x64/${PROGRAM_FOLDER}/${PROGRAM_NAME}.`,);
    return;
  }
  /**
   What `--version` printed.
   */
  const run = await runProgram({
    file: program,
    args: ['--version',],
    captureStdout: true,
    captureStderr: true,
    cwd: extracted,
  },);
  if (run.status !== 0) {
    recordFailure(`The Linux x64 program of ${archiveName} exited ${String(run.status,)} for --version: ${shortErrorText(run.stderr,)}`,);
    return;
  }
  /**
   The printed version line without trailing line breaks.
   */
  const printed = withoutTrailingLineBreaks(run.stdout,);
  /**
   The line the program of this version must print.
   */
  const expected = `music-player ${version}`;
  if (printed !== expected) {
    recordFailure(`The Linux x64 program of ${archiveName} printed "${printed}" for --version; expected "${expected}".`,);
    return;
  }
  say(`${archiveName}: ${printed}`,);
}
