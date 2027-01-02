/**
 The command installed on the Mac removes the job user, its folders, the
 installed tools and itself, then checks that nothing is left and names what
 remains.

 @module
 */

import {
  access,
  readdir,
  rm,
  rmdir,
} from 'node:fs/promises';

import {
  assertJobUserName,
  DEFAULT_MARKER_DIR,
  jobUserMarkerPath,
  readJobUserMarker,
} from './macos-job-user-marker.ts';
import {
  jobUserFolders,
} from './make-macos-job-user-folders.ts';
import {
  jobUserRemoveCommandPath,
  jobUserToolsFolder,
} from './macos-job-user-tools.ts';
import {
  removeMacosJobUser,
} from './remove-macos-job-user.ts';
import {
  defaultRunner,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Types

/**
 What removing the installed job user needs; tests replace the runner and
 marker folder.
 */
export type RemoveTheJobUserOptions = {
  /**
   User name to remove.
   */
  readonly name: string;
  /**
   Folder holding the marker folder's tools and command, absent for the
   default.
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

//region Helpers

/**
 Writes one progress line to standard output.

 @param line - progress line to write

 @example
 ```ts
 writeStdoutLine('nothing is left');
 ```
 */
function writeStdoutLine(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Whether a path still stands on the filesystem.

 @param path - path to test

 @returns whether the path can be reached

 @example
 ```ts
 await pathStands('/var/db/macos-job-users');
 ```
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    return false;
  }
}

/**
 Removes a folder only when nothing remains inside it.

 @param path - folder to remove when empty
 */
async function removeFolderWhenEmpty(path: string,): Promise<void> {
  if (!(await pathStands(path,)))
    return;
  /**
   Names still inside the folder.
   */
  const entries = await readdir(path,);
  if (entries.length === 0)
    await rmdir(path,);
}

//endregion Helpers

//region Removing the installed job user

/**
 Removes the user, its folders, the tools and the command, and checks all of
 them are gone.

 @param log - receives progress lines, absent for standard output

 @param markerDir - folder holding the marker folder's contents, absent for the default

 @param name - user name to remove

 @param run - stand-in for running a program, absent for the real runner

 @throws Error when the name is invalid, the marker does not match, a step
 fails, or something is left afterwards

 @example
 ```ts
 await removeTheJobUser({ name: 'jobuser' });
 ```
 */
export async function removeTheJobUser({
  log = writeStdoutLine,
  markerDir = DEFAULT_MARKER_DIR,
  name,
  run = defaultRunner,
}: RemoveTheJobUserOptions,): Promise<void> {
  assertJobUserName(name,);
  /**
   Path of the job user's creation marker.
   */
  const markerPath = jobUserMarkerPath({
    markerDir,
    name,
  },);
  /**
   Creation marker read from disk.
   */
  const existing = await readJobUserMarker({
    markerDir,
    name,
  },);
  if (existing.kind === 'absent') {
    await removeMacosJobUser({
      log,
      markerDir,
      name,
      run,
    },);
    return;
  }
  /**
   Creation marker found for this name.
   */
  const { marker } = existing;
  /**
   Root folder holding the job user's own folder.
   */
  const rootFolder = marker.root;
  /**
   Every path below the job user's own folder.
   */
  const folders = jobUserFolders({
    markerDir,
    name,
    root: rootFolder,
  },);
  await removeMacosJobUser({
    log,
    markerDir,
    name,
    run,
  },);
  /**
   Folder holding the installed Node and removal scripts.
   */
  const toolsFolder = jobUserToolsFolder(markerDir,);
  /**
   Path of the installed remove command.
   */
  const commandPath = jobUserRemoveCommandPath(markerDir,);
  await rm(
    toolsFolder,
    {
      force: true,
      recursive: true,
    },
  );
  await rm(
    commandPath,
    { force: true, },
  );
  await removeFolderWhenEmpty(markerDir,);
  await removeFolderWhenEmpty(rootFolder,);
  /**
   Parts still standing after the removal.
   */
  const left: string[] = [];
  /**
   Checks one part is gone and logs it when it is left.
   */
  async function checkGone({
    label,
    stands,
  }: {
    readonly label: string;
    readonly stands: () => Promise<boolean>;
  },): Promise<void> {
    if (await stands()) {
      left.push(label,);
      log(`left: ${label}`,);
    }
  }
  await checkGone({
    label: `user ${name}`,
    stands: async function userStands(): Promise<boolean> {
      /**
       Answer of reading the user record.
       */
      const answer = await run({
        args: [
          '/Local/Default',
          '-read',
          `/Users/${name}`,
        ],
        command: 'dscl',
      },);
      return answer.code === 0;
    },
  },);
  await checkGone({
    label: `group ${name}`,
    stands: async function groupStands(): Promise<boolean> {
      /**
       Answer of reading the group record.
       */
      const answer = await run({
        args: [
          '/Local/Default',
          '-read',
          `/Groups/${name}`,
        ],
        command: 'dscl',
      },);
      return answer.code === 0;
    },
  },);
  await checkGone({
    label: `folder ${folders.base}`,
    stands: async function baseStands(): Promise<boolean> {
      return await pathStands(folders.base,);
    },
  },);
  await checkGone({
    label: `folder ${folders.internalFolder}`,
    stands: async function internalStands(): Promise<boolean> {
      return await pathStands(folders.internalFolder,);
    },
  },);
  await checkGone({
    label: `folder ${rootFolder}`,
    stands: async function rootFolderStands(): Promise<boolean> {
      return await pathStands(rootFolder,);
    },
  },);
  await checkGone({
    label: `marker ${markerPath}`,
    stands: async function markerStands(): Promise<boolean> {
      return await pathStands(markerPath,);
    },
  },);
  await checkGone({
    label: `tools ${toolsFolder}`,
    stands: async function toolsStand(): Promise<boolean> {
      return await pathStands(toolsFolder,);
    },
  },);
  await checkGone({
    label: `command ${commandPath}`,
    stands: async function commandStands(): Promise<boolean> {
      return await pathStands(commandPath,);
    },
  },);
  await checkGone({
    label: `marker folder ${markerDir}`,
    stands: async function markerDirStands(): Promise<boolean> {
      return await pathStands(markerDir,);
    },
  },);
  if (left.length > 0) {
    throw new Error(`left after removing ${name}: ${left.join('; ')}`,);
  }
  log('nothing is left',);
}

//endregion Removing the installed job user

//region Command line

/**
 Runs the script from its command line: `<name> [markerDir]`.

 @param args - command-line words after the program name

 @throws Error when the user name is missing

 @example
 ```ts
 await main(['jobuser']);
 ```
 */
async function main(args: readonly string[],): Promise<void> {
  /**
   User name and optional marker folder given on the command line.
   */
  const [
    name,
    markerDir,
  ] = args;
  if (name === undefined) {
    throw new Error('usage: remove-the-job-user.ts <name> [markerDir]',);
  }
  await removeTheJobUser({
    name,
    ...(markerDir === undefined ? {} : { markerDir, }),
  },);
}

if (import.meta.main) {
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
