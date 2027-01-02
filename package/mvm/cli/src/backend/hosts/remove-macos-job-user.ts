/**
 Removes a macOS job user this script made: its group, its internal folder with
 the profile and key folder, its home and work folder and its creation marker,
 and nothing else. A name with no matching marker is refused.

 Runs on the Mac as root (`sudo node remove-macos-job-user.ts <name>`).

 @module
 */

import { rm, } from 'node:fs/promises';

import {
  attributeNumber,
} from './macos-job-user-directory-record.ts';
import {
  assertJobUserName,
  DEFAULT_MARKER_DIR,
  jobUserMarkerPath,
  readJobUserMarker,
} from './macos-job-user-marker.ts';
import {
  endMacosJobUserProcesses,
} from './end-macos-job-user-processes.ts';
import {
  jobUserFolders,
} from './make-macos-job-user-folders.ts';
import {
  commandFailure,
  defaultRunner,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Types

/**
 What removing a job user needs; tests replace the runner and marker folder.
 */
export type RemoveJobUserOptions = {
  /**
   User name to remove.
   */
  readonly name: string;
  /**
   Folder holding one marker per user, absent for the default.
   */
  readonly markerDir?: string;
  /**
   Stand-in for running a program, absent for the real runner.
   */
  readonly run?: CommandRunner;
  /**
   Receives progress lines, absent for standard output.
   */
  readonly log?: (line: string,) => void;
};

//endregion Types

//region Removing the job user

/**
 Writes one progress line to standard output.

 @param line - progress line to write

 @example
 ```ts
 writeStdoutLine('step: delete user jobuser');
 ```
 */
function writeStdoutLine(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Removes the job user only when a creation marker of this script proves it made
 that user.

 @param log - receives progress lines, absent for standard output

 @param markerDir - folder holding one marker per user, absent for the default

 @param name - user name

 @param run - stand-in for running a program, absent for the real runner

 @throws Error when the name is invalid, no marker stands, the marker does not
 match the user, or a step fails

 @example
 ```ts
 await removeMacosJobUser({ name: 'jobuser' });
 ```
 */
export async function removeMacosJobUser({
  log = writeStdoutLine,
  markerDir = DEFAULT_MARKER_DIR,
  name,
  run = defaultRunner,
}: RemoveJobUserOptions,): Promise<void> {
  assertJobUserName(name,);
  /**
   Path of the job user's creation marker.
   */
  const markerPath = jobUserMarkerPath({
    markerDir,
    name,
  },);
  /**
   Creation marker already standing for this name.
   */
  const existing = await readJobUserMarker({
    markerDir,
    name,
  },);
  if (existing.kind === 'absent') {
    throw new Error(`refusing ${name}: no creation marker stands at ${markerPath}, so this script did not make that user; if an earlier create was interrupted, delete the leftover user with sysadminctl -deleteUser ${name} and any leftover group with dseditgroup -o delete ${name}, then run the create again`,);
  }
  /**
   Creation marker this script wrote for the user.
   */
  const {marker} = existing;
  /**
   The job user's folder paths.
   */
  const folders = jobUserFolders({
    markerDir,
    name,
    root: marker.root,
  },);
  /**
   Answer of reading the user record.
   */
  const userRead = await run({
    args: [
      '/Local/Default',
      '-read',
      `/Users/${name}`,
    ],
    command: 'dscl',
  },);
  /**
   User identifier the record answers.
   */
  const recordUid = attributeNumber({
    key: 'UniqueID',
    output: userRead.stdout,
  },);
  if ((marker.name !== name) || (userRead.code !== 0)
    || (!recordUid.found)
    || (recordUid.value !== marker.uid)) {
    throw new Error(`refusing ${name}: the creation marker does not match the user record`,);
  }
  await endMacosJobUserProcesses({
    run,
    uid: marker.uid,
  },);
  /**
   Answer of reading the `com.apple.access_ssh` group.
   */
  const accessSsh = await run({
    args: [
      '/Local/Default',
      '-read',
      '/Groups/com.apple.access_ssh',
    ],
    command: 'dscl',
  },);
  if (accessSsh.code === 0) {
    /**
     Answer of the membership check.
     */
    const member = await run({
      args: [
        '-o',
        'checkmember',
        '-m',
        name,
        'com.apple.access_ssh',
      ],
      command: 'dseditgroup',
    },);
    if (member.code === 0) {
      /**
       Answer of removing the user from the group.
       */
      const answer = await run({
        args: [
          '-o',
          'edit',
          '-d',
          name,
          '-t',
          'user',
          'com.apple.access_ssh',
        ],
        command: 'dseditgroup',
      },);
      if (answer.code !== 0) {
        throw commandFailure({
          answer,
          what: `remove ${name} from com.apple.access_ssh`,
        },);
      }
      log(`step: remove ${name} from com.apple.access_ssh`,);
    }
  }
  log(`step: delete user ${name}`,);
  /**
   Answer of deleting the user record.
   */
  const deleted = await run({
    args: [
      '-deleteUser',
      name,
    ],
    command: 'sysadminctl',
  },);
  if (deleted.code !== 0) {
    throw commandFailure({
      answer: deleted,
      what: `delete user ${name}`,
    },);
  }
  /**
   Answer of reading the group record.
   */
  const groupRead = await run({
    args: [
      '/Local/Default',
      '-read',
      `/Groups/${name}`,
    ],
    command: 'dscl',
  },);
  if (groupRead.code === 0) {
    log(`step: delete group ${name}`,);
    /**
     Answer of deleting the group record.
     */
    const deletedGroup = await run({
      args: [
        '-o',
        'delete',
        name,
      ],
      command: 'dseditgroup',
    },);
    if (deletedGroup.code !== 0) {
      throw commandFailure({
        answer: deletedGroup,
        what: `delete group ${name}`,
      },);
    }
  }
  else {
    log(`step: group ${name} is already absent`,);
  }
  log(`step: remove folder ${marker.base}`,);
  await rm(
    marker.base,
    {
      force: true,
      recursive: true,
    },
  );
  log(`step: remove folder ${folders.internalFolder}`,);
  await rm(
    folders.internalFolder,
    {
      force: true,
      recursive: true,
    },
  );
  log(`step: remove creation marker ${markerPath}`,);
  await rm(
    markerPath,
    { force: true, },
  );
}

//endregion Removing the job user

//region Command line

/**
 Runs the script from its command line: `<name>`.

 @param args - command-line words after the program name

 @throws Error when the user name is missing

 @example
 ```ts
 await main(['jobuser']);
 ```
 */
async function main(args: readonly string[],): Promise<void> {
  /**
   User name given on the command line.
   */
  const [name,] = args;
  if (name === undefined) {
    throw new Error('usage: remove-macos-job-user.ts <name>',);
  }
  await removeMacosJobUser({ name, },);
}

if (import.meta.url === `file://${process.argv[1] ?? ''}`) {
  try {
    await main(process.argv
      .slice(2,),);
  }
  catch (error: unknown) {
    if (Error.isError(error,)) {
      process.stderr
        .write(`${error.message}\n`,);
    }
    else {
      process.stderr
        .write(`${String(error,)}\n`,);
    }
    process.exitCode = 1;
  }
}

//endregion Command line
