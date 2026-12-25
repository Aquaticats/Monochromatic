/**
 Puts a checked download that `tar` does not unpack into the folder that goes on `PATH`: a download that is the program
 itself, as sops publishes, or one program of a zip archive, as bun and dprint publish.

 Imports only `node:` modules and sibling files that do, because the action runs on a runner that has no dependencies
 installed.

 @module
 */

import {
  chmod,
  copyFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  runProgram,
  runProgramOrEnd,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The mode an unpacked program gets, which every user may start.
 */
const PROGRAM_MODE = 0o755;

/**
 Extracts one program from a checked zip archive, without the folders above it, then prints its version.

 @param archive - Checked archive

 @param binDirectory - Folder that receives the program

 @param program - Program name, the last path segment of the archive member to extract

 @param archiveLabel - How the archive is named in a message

 @param versionArguments - Words the installed program takes to print its version

 @throws {@link StepExitError} With status 1 and a message when the archive has no such member, or with the failing
   `unzip` or program's own status

 @example
 ```ts
 await unzipProgram({ archive, binDirectory, program: 'bun', archiveLabel: 'bun', versionArguments: ['--version'], },);
 ```
 */
export async function unzipProgram(
  {
    archive,
    binDirectory,
    program,
    archiveLabel,
    versionArguments,
  }: {
    readonly archive: string;
    readonly binDirectory: string;
    readonly program: string;
    readonly archiveLabel: string;
    readonly versionArguments: readonly string[];
  },
): Promise<void> {
  /**
   The archive's member names, one per line.
   */
  const listing = await runProgram({
    file: 'unzip',
    args: [
      '-Z1',
      archive,
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  /**
   The first member whose whole name is the program or whose last path segment is it.
   */
  const member = listing.stdout
    .split('\n',)
    .find(function namesTool(line: string,) {
      return (line === program) || line.endsWith(`/${program}`,);
    },);
  if (member === undefined) {
    sayOnStandardError(
      `::error::repo-tools-setup: the archive of ${archiveLabel} holds no file named ${program}, so nothing was installed.`,
    );
    throw new StepExitError(1,);
  }
  // `unzip` has no long flags: `-o` overwrites without asking and `-j` leaves the member's folders out.
  await runProgramOrEnd({
    file: 'unzip',
    args: [
      '-o',
      '-j',
      archive,
      member,
      '-d',
      binDirectory,
    ],
    cwd: process.cwd(),
  },);
  /**
   Where the program stands from now on.
   */
  const placed = join(
    binDirectory,
    program,
  );
  await chmod(
    placed,
    PROGRAM_MODE,
  );
  await runProgramOrEnd({
    file: placed,
    args: versionArguments,
    cwd: process.cwd(),
  },);
}

/**
 Puts a checked download that is the program itself into the folder that goes on `PATH`, then prints its version.

 @param downloaded - Checked download

 @param binDirectory - Folder that receives the program

 @param program - Name the program gets there

 @param versionArguments - Words that make the program print its version

 @throws {@link StepExitError} With the program's own status when it cannot print its version

 @example
 ```ts
 await placeProgram({ downloaded, binDirectory, program: 'sops', versionArguments: ['--version',], },);
 ```
 */
export async function placeProgram(
  {
    downloaded,
    binDirectory,
    program,
    versionArguments,
  }: {
    readonly downloaded: string;
    readonly binDirectory: string;
    readonly program: string;
    readonly versionArguments: readonly string[];
  },
): Promise<void> {
  /**
   Where the program stands from now on.
   */
  const placed = join(
    binDirectory,
    program,
  );
  await copyFile(
    downloaded,
    placed,
  );
  await chmod(
    placed,
    PROGRAM_MODE,
  );
  await runProgramOrEnd({
    file: placed,
    args: versionArguments,
    cwd: process.cwd(),
  },);
}
