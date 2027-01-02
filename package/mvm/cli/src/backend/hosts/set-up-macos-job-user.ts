/**
 Sets up the Mac for jobs in one run as root: installs the Node it was started
 with, the scripts that remove the job user and the remove command below the
 marker folder, creates the job user, and checks each part afterwards.

 @module
 */

import {
  access,
  chmod,
  mkdir,
  rm,
} from 'node:fs/promises';

import {
  createMacosJobUser,
} from './create-macos-job-user.ts';
import {
  deleteJobUserGroup,
  deleteJobUserRecord,
  removeSshSignInGroup,
} from './delete-macos-job-user-account.ts';
import {
  installStagedTools,
} from './install-staged-macos-job-user-tools.ts';
import type {
  DirectoryRecordWait,
} from './macos-job-user-directory-record.ts';
import {
  assertJobUserName,
  DEFAULT_JOB_USER_ROOT,
  DEFAULT_MARKER_DIR,
  jobUserMarkerPath,
  readJobUserMarker,
} from './macos-job-user-marker.ts';
import {
  jobUserFolders,
} from './make-macos-job-user-folders.ts';
import {
  defaultRunner,
  requireOk,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';
import {
  removeStaging,
  stageRemovalTools,
} from './stage-macos-job-user-tools.ts';
import {
  verifyMacosJobUser,
} from './verify-macos-job-user.ts';

//region Types

/**
 What setting up the Mac needs; tests replace the runner, paths and source
 folder.
 */
export type SetUpJobUserOptions = {
  /**
   User name to create and check.
   */
  readonly name: string;
  /**
   Root folder every job user's folder lies under, absent for the default.
   */
  readonly root?: string;
  /**
   Folder holding one marker per user and the installed tools, absent for the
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
  /**
   Wait settings of a fresh directory record, absent for the defaults.
   */
  readonly recordWait?: DirectoryRecordWait;
  /**
   Node binary to install, absent for the running Node.
   */
  readonly nodePath?: string;
  /**
   Folder holding the removal scripts to install, absent for this file's
   folder.
   */
  readonly scriptDir?: string;
};

//endregion Types

//region Constants

/**
 Root's user and group ids as one owner argument.
 */
const ROOT_IDS = '0:0';

/**
 Mode of the marker folder, which others may pass through without listing.
 */
const MARKER_DIR_MODE = 0o711;

//endregion Constants

//region Helpers

/**
 Writes one progress line to standard output.

 @param line - progress line to write
 */
function writeStdoutLine(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Whether a path stands on the filesystem.

 @param path - path to test

 @returns whether the path can be reached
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
 Removes staging a failed setup left and the marker folder when this run made
 it.

 @param markerDir - folder holding the marker folder's contents

 @param markerDirStood - whether the marker folder stood before this run
 */
async function cleanFailedStaging({
  markerDir,
  markerDirStood,
}: {
  readonly markerDir: string;
  readonly markerDirStood: boolean;
},): Promise<void> {
  await removeStaging(markerDir,);
  if (!markerDirStood) {
    await rm(
      markerDir,
      {
        force: true,
        recursive: true,
      },
    );
  }
}

/**
 Takes back the user, group, folders and marker of a setup whose check failed.

 @param log - receives progress lines

 @param markerDir - folder holding the marker folder's contents

 @param name - user name

 @param root - root folder the job user's folder lies under

 @param run - stand-in for running a program
 */
async function takeBackJobUser({
  log,
  markerDir,
  name,
  root,
  run,
}: {
  readonly log: (line: string,) => void;
  readonly markerDir: string;
  readonly name: string;
  readonly root: string;
  readonly run: CommandRunner;
},): Promise<void> {
  /**
   Creation marker read from disk.
   */
  const existing = await readJobUserMarker({
    markerDir,
    name,
  },);
  /**
   Creation marker when one stands.
   */
  const marker = (existing.kind === 'found') ? existing.marker : undefined;
  /**
   Root folder the created user's folder lies under.
   */
  const usedRoot = (marker === undefined) ? root : marker.root;
  /**
   Every path below the job user's own folder.
   */
  const folders = jobUserFolders({
    markerDir,
    name,
    root: usedRoot,
  },);
  await removeSshSignInGroup({
    name,
    run,
  },);
  await deleteJobUserRecord({
    name,
    run,
  },);
  await deleteJobUserGroup({
    name,
    run,
  },);
  await rm(
    folders.base,
    {
      force: true,
      recursive: true,
    },
  );
  await rm(
    folders.internalFolder,
    {
      force: true,
      recursive: true,
    },
  );
  await rm(
    jobUserMarkerPath({
      markerDir,
      name,
    },),
    { force: true, },
  );
  log(`take back: user ${name}, group ${name}, folders and marker`,);
}

//endregion Helpers

//region Setting up the job user

/**
 Installs the removal tools, creates the job user and checks every part.

 @param log - receives progress lines, absent for standard output

 @param markerDir - folder holding one marker per user and the tools, absent for the default

 @param name - user name to create and check

 @param nodePath - Node binary to install, absent for the running Node

 @param recordWait - wait settings of a fresh directory record, absent for the defaults

 @param root - root folder every job user's folder lies under, absent for the default

 @param run - stand-in for running a program, absent for the real runner

 @param scriptDir - folder holding the removal scripts, absent for this file's folder

 @throws Error when the name is invalid, a step fails, or a check finds a part missing

 @example
 ```ts
 await setUpMacosJobUser({ name: 'jobuser' });
 ```
 */
export async function setUpMacosJobUser({
  log = writeStdoutLine,
  markerDir = DEFAULT_MARKER_DIR,
  name,
  nodePath = process.execPath,
  recordWait,
  root = DEFAULT_JOB_USER_ROOT,
  run = defaultRunner,
  scriptDir = import.meta.dirname,
}: SetUpJobUserOptions,): Promise<void> {
  assertJobUserName(name,);
  /**
   Whether the marker folder stood before this run.
   */
  const markerDirStood = await pathStands(markerDir,);
  await mkdir(
    markerDir,
    { recursive: true, },
  );
  await chmod(
    markerDir,
    MARKER_DIR_MODE,
  );
  requireOk({
    answer: await run({
      args: [
        ROOT_IDS,
        markerDir,
      ],
      command: 'chown',
    },),
    what: 'own marker folder',
  },);
  try {
    await stageRemovalTools({
      markerDir,
      name,
      nodePath,
      run,
      scriptDir,
    },);
  }
  catch (error: unknown) {
    await cleanFailedStaging({
      markerDir,
      markerDirStood,
    },);
    throw error;
  }
  /**
   Whether this run makes the job user, rather than finding an earlier one.
   */
  const madeJobUser = (await readJobUserMarker({
    markerDir,
    name,
  },)).kind === 'absent';
  try {
    await createMacosJobUser({
      log,
      markerDir,
      name,
      ...(recordWait === undefined ? {} : { recordWait, }),
      root,
      run,
    },);
  }
  catch (error: unknown) {
    await cleanFailedStaging({
      markerDir,
      markerDirStood,
    },);
    throw error;
  }
  try {
    await verifyMacosJobUser({
      log,
      markerDir,
      name,
      root,
      run,
    },);
    await installStagedTools(markerDir,);
  }
  catch (error: unknown) {
    if (madeJobUser) {
      await takeBackJobUser({
        log,
        markerDir,
        name,
        root,
        run,
      },);
    }
    await cleanFailedStaging({
      markerDir,
      markerDirStood,
    },);
    throw error;
  }
}

//endregion Setting up the job user

//region Command line

/**
 Runs the script from its command line: `<name>`.

 @param args - command-line words after the program name

 @throws Error when the user name is missing
 */
async function main(args: readonly string[],): Promise<void> {
  /**
   User name given on the command line.
   */
  const [name,] = args;
  if (name === undefined) {
    throw new Error('usage: set-up-macos-job-user.ts <name>',);
  }
  await setUpMacosJobUser({ name, },);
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
