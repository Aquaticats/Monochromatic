/**
 Creates the macOS user GitHub jobs run as: hidden on the login screen, not an
 administrator, in a group of its own, with a random password made here and
 handed to `sysadminctl` only on standard input, an SSH keypair, its home and
 work folders below `/Volumes/MacData`, and a small sandbox profile on the
 internal disk that hides the rest of the big disk. A second run changes
 nothing, and a failed step takes back what it made.

 Runs on the Mac as root (`sudo node create-macos-job-user.ts <name> [root]`).

 @module
 */

import {
  access,
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';

import type {
  DirectoryRecordWait,
} from './macos-job-user-directory-record.ts';
import {
  assertJobUserName,
  DEFAULT_JOB_USER_ROOT,
  DEFAULT_MARKER_DIR,
  jobUserMarkerPath,
  readJobUserMarker,
  type JobUserMarker,
} from './macos-job-user-marker.ts';
import {
  jobUserFolders,
  makeJobUserFoldersAndKey,
} from './make-macos-job-user-folders.ts';
import {
  deleteJobUserGroup,
  deleteJobUserRecord,
  removeSshSignInGroup,
} from './delete-macos-job-user-account.ts';
import {
  addSshSignInGroup,
  makeMacosJobUserAccount,
} from './make-macos-job-user-account.ts';
import {
  writeJobUserSandboxProfile,
} from './macos-job-user-sandbox-profile.ts';
import {
  defaultRunner,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Types

/**
 What creating a job user needs; tests replace the runner and folders.
 */
export type CreateJobUserOptions = {
  /**
   User name to create or confirm.
   */
  readonly name: string;
  /**
   Root folder every job user's folder lies under, absent for the default.
   */
  readonly root?: string;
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
  /**
   Wait settings of a fresh directory record, absent for the defaults.
   */
  readonly recordWait?: DirectoryRecordWait;
};

//endregion Types

//region Constants

/**
 Mode of the creation marker file.
 */
const MARKER_FILE_MODE = 0o600;

//endregion Constants

//region Helpers

/**
 Writes one progress line to standard output.

 @param line - progress line to write

 @example
 ```ts
 writeStdoutLine('step: create group jobuser');
 ```
 */
function writeStdoutLine(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Whether a path stands on the filesystem.

 @param path - path to test

 @returns whether the path can be reached

 @example
 ```ts
 await pathStands('/Volumes/MacData/job-users/jobuser');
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

//endregion Helpers

//region Creating the job user

/**
 Creates the macOS job user, or says each step is already there when a
 complete user of that name stands.

 @param log - receives progress lines, absent for standard output

 @param markerDir - folder holding one marker per user, absent for the default

 @param name - user name

 @param recordWait - wait settings of a fresh directory record, absent for the defaults

 @param root - root folder every job user's folder lies under, absent for the default

 @param run - stand-in for running a program, absent for the real runner

 @throws Error when the name or root is invalid, an unrelated record exists, a
 step fails (after taking back what was made), or a marker is incomplete

 @example
 ```ts
 await createMacosJobUser({ name: 'jobuser' });
 ```
 */
export async function createMacosJobUser({
  log = writeStdoutLine,
  markerDir = DEFAULT_MARKER_DIR,
  name,
  recordWait,
  root = DEFAULT_JOB_USER_ROOT,
  run = defaultRunner,
}: CreateJobUserOptions,): Promise<void> {
  assertJobUserName(name,);
  /**
   Every path below the job user's own folder.
   */
  const folders = jobUserFolders({
    markerDir,
    name,
    root,
  },);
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
  /**
   Whether the job user's folder stands.
   */
  const folderStands = await pathStands(folders.base,);
  /**
   Whether the internal folder holding the profile and key pair stands.
   */
  const internalFolderStands = await pathStands(folders.internalFolder,);
  /**
   Answer of reading the existing user record.
   */
  const userRead = await run({
    args: [
      '/Local/Default',
      '-read',
      `/Users/${name}`,
    ],
    command: 'dscl',
  },);
  if (existing.kind === 'found') {
    /**
     Creation marker that already stands for this name.
     */
    const {marker} = existing;
    if (
      (marker.name !== name)
      || (userRead.code !== 0)
      || (!folderStands)
      || (!internalFolderStands)
    ) {
      throw new Error(`refusing ${name}: its creation marker does not match a complete user`,);
    }
    log(`already exists: user ${name} (unchanged)`,);
    log(`already exists: group ${name} (unchanged)`,);
    log(`already exists: home and work folders under ${folders.base} (unchanged)`,);
    log('already exists: SSH key and authorized key (unchanged)',);
    log(`already exists: sandbox profile ${folders.profilePath} (unchanged)`,);
    log(`already exists: creation marker ${markerPath} (unchanged)`,);
    return;
  }
  /**
   Answer of reading any existing group record of that name.
   */
  const groupRead = await run({
    args: [
      '/Local/Default',
      '-read',
      `/Groups/${name}`,
    ],
    command: 'dscl',
  },);
  if ((userRead.code === 0) || (groupRead.code === 0)) {
    throw new Error(`refusing ${name}: a user or group of that name exists but has no creation marker; if an earlier create was interrupted, delete them with sysadminctl -deleteUser ${name} and, when the group still stands, dseditgroup -o delete ${name}, then run again`,);
  }
  if (folderStands) {
    throw new Error(`refusing ${name}: folder ${folders.base} already stands without a creation marker; move it aside or delete it, then run again`,);
  }
  /**
   Group and user identifiers of the account this call made.
   */
  const account = await makeMacosJobUserAccount({
    home: folders.home,
    log,
    name,
    ...(recordWait === undefined ? {} : { recordWait, }),
    run,
    work: folders.work,
  },);
  /**
   Owner of the key folder, as user and group id.
   */
  const adminIds = `${process.env
    .SUDO_UID
    ?? '0'}:${process.env
      .SUDO_GID
      ?? '0'}`;
  /**
   What this call has made after the account, so a failed step takes it back.
   */
  const made = {
    /**
     Whether the job user's folder stands.
     */
    base: false,
    /**
     Whether the internal folder holding the profile and key pair stands.
     */
    internal: false,
    /**
     Whether the creation marker stands.
     */
    marker: false,
    /**
     Whether this call added the user to `com.apple.access_ssh`.
     */
    sshGroup: false,
  };
  try {
    made.base = true;
    made.internal = true;
    await makeJobUserFoldersAndKey({
      adminIds,
      folders,
      gid: account.gid,
      log,
      run,
      uid: account.uid,
    },);
    await writeJobUserSandboxProfile({
      folders,
      log,
      run,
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
      made.sshGroup = await addSshSignInGroup({
        log,
        name,
        run,
      },);
    }
    else {
      log('step: com.apple.access_ssh is absent, so remote login is not limited by it',);
    }
    /**
     Creation marker of the job user this call made.
     */
    const marker: JobUserMarker = {
      base: folders.base,
      gid: account.gid,
      name,
      root,
      uid: account.uid,
    };
    await mkdir(
      markerDir,
      { recursive: true, },
    );
    await writeFile(
      markerPath,
      `${JSON.stringify(marker,)}\n`,
      { mode: MARKER_FILE_MODE, },
    );
    made.marker = true;
    log(`step: write creation marker ${markerPath}`,);
  }
  catch (error: unknown) {
    if (made.marker) {
      await rm(
        markerPath,
        { force: true, },
      );
      log(`take back: creation marker ${markerPath}`,);
    }
    if (made.sshGroup) {
      await removeSshSignInGroup({
        name,
        run,
      },);
      log(`take back: ${name} from com.apple.access_ssh`,);
    }
    if (made.base) {
      await rm(
        folders.base,
        {
          force: true,
          recursive: true,
        },
      );
      log(`take back: folder ${folders.base}`,);
    }
    if (made.internal) {
      await rm(
        folders.internalFolder,
        {
          force: true,
          recursive: true,
        },
      );
      log(`take back: folder ${folders.internalFolder}`,);
    }
    await deleteJobUserRecord({
      name,
      run,
    },);
    log(`take back: user ${name}`,);
    await deleteJobUserGroup({
      name,
      run,
    },);
    log(`take back: group ${name}`,);
    throw error;
  }
}

//endregion Creating the job user

//region Command line

/**
 Runs the script from its command line: `<name> [root]`.

 @param args - command-line words after the program name

 @throws Error when the user name is missing

 @example
 ```ts
 await main(['jobuser']);
 ```
 */
async function main(args: readonly string[],): Promise<void> {
  /**
   User name and optional root folder given on the command line.
   */
  const [
    name,
    root,
  ] = args;
  if (name === undefined) {
    throw new Error('usage: create-macos-job-user.ts <name> [root]',);
  }
  await createMacosJobUser({
    name,
    ...(root === undefined ? {} : { root, }),
  },);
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
