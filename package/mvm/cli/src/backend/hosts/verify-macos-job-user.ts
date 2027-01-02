/**
 Checks a freshly made macOS job user: its user and group records, its
 folders and their modes, its sandbox profile, its SSH key and its creation
 marker, logging one line for each and failing when any is missing.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';

import {
  attributeNumber,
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
  jobUserSandboxProfile,
} from './macos-job-user-sandbox-profile.ts';
import {
  jobUserFolders,
  type JobUserFolders,
} from './make-macos-job-user-folders.ts';
import {
  defaultRunner,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Constants

/**
 Bits of a file mode that hold its permission bits.
 */
const PERMISSION_BITS = 0o777;

/**
 Mode of the marker folder, which others may pass through without listing.
 */
const MARKER_DIR_MODE = 0o711;

/**
 Mode of the job user's base folder on the big disk.
 */
const BASE_FOLDER_MODE = 0o755;

/**
 Mode of the job user's home, work and SSH folders.
 */
const PRIVATE_FOLDER_MODE = 0o700;

/**
 Mode of the job user's internal folder below the marker folder.
 */
const INTERNAL_FOLDER_MODE = 0o711;

/**
 Mode of the job user's sandbox profile.
 */
const PROFILE_MODE = 0o644;

/**
 Mode of the job user's private key, authorized keys file and marker.
 */
const PRIVATE_FILE_MODE = 0o600;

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
 Whether a path is a directory with the given permission bits.

 @param mode - expected permission bits

 @param path - path to test

 @returns whether the directory stands with those bits
 */
async function directoryHasMode({
  mode,
  path,
}: {
  readonly mode: number;
  readonly path: string;
},): Promise<boolean> {
  try {
    /**
     Filesystem information of the path.
     */
    const info = await stat(path,);
    return info.isDirectory() && ((info.mode & PERMISSION_BITS) === mode);
  }
  catch (error: unknown) {
    return false;
  }
}

/**
 Whether every job user folder stands as a directory with its mode.

 @param folders - the job user's folder paths

 @param markerDir - folder holding one marker per user

 @returns whether every folder stands with its mode
 */
async function foldersStand({
  folders,
  markerDir,
}: {
  readonly folders: JobUserFolders;
  readonly markerDir: string;
},): Promise<boolean> {
  /**
   Folders that must stand as directories with their modes.
   */
  const checks: readonly {
    readonly mode: number;
    readonly path: string;
  }[] = [
    {
      mode: MARKER_DIR_MODE,
      path: markerDir,
    },
    {
      mode: BASE_FOLDER_MODE,
      path: folders.base,
    },
    {
      mode: PRIVATE_FOLDER_MODE,
      path: folders.home,
    },
    {
      mode: PRIVATE_FOLDER_MODE,
      path: folders.work,
    },
    {
      mode: INTERNAL_FOLDER_MODE,
      path: folders.internalFolder,
    },
    {
      mode: PRIVATE_FOLDER_MODE,
      path: folders.sshFolder,
    },
  ];
  /**
   Whether each folder stands with its mode.
   */
  const results = await Promise.all(
    checks.map(async function checkFolder(check: {
      readonly mode: number;
      readonly path: string;
    },) {
      return await directoryHasMode(check,);
    },),
  );
  return results.every(function allStand(ok: boolean,): boolean {
    return ok;
  },);
}

/**
 Whether the job user's sandbox profile stands with its content and mode.

 @param folders - the job user's folder paths

 @returns whether the profile stands with its content and mode
 */
async function profileStands(folders: JobUserFolders,): Promise<boolean> {
  try {
    /**
     Filesystem information of the profile.
     */
    const profileInfo = await stat(folders.profilePath,);
    /**
     Text of the profile file.
     */
    const profileText = await readFile(
      folders.profilePath,
      'utf8',
    );
    return profileInfo.isFile()
      && ((profileInfo.mode & PERMISSION_BITS) === PROFILE_MODE)
      && (profileText === jobUserSandboxProfile({
        base: folders.base,
        internalFolder: folders.internalFolder,
        sshFolder: folders.sshFolder,
      },));
  }
  catch (error: unknown) {
    return false;
  }
}

/**
 Whether the job user's private key and authorized keys file stand with their
 modes and matching public key.

 @param folders - the job user's folder paths

 @returns whether the private key and authorized keys stand with their modes
 */
async function keyStands(folders: JobUserFolders,): Promise<boolean> {
  try {
    /**
     Filesystem information of the private key.
     */
    const keyInfo = await stat(folders.keyPath,);
    /**
     Public key line `ssh-keygen` wrote beside the private key.
     */
    const publicKey = (await readFile(
      `${folders.keyPath}.pub`,
      'utf8',
    ))
      .trim();
    /**
     Filesystem information of the authorized keys file.
     */
    const authorizedInfo = await stat(folders.authorizedKeys,);
    /**
     Text of the authorized keys file.
     */
    const authorizedText = await readFile(
      folders.authorizedKeys,
      'utf8',
    );
    return keyInfo.isFile()
      && ((keyInfo.mode & PERMISSION_BITS) === PRIVATE_FILE_MODE)
      && (publicKey !== '')
      && authorizedInfo.isFile()
      && ((authorizedInfo.mode & PERMISSION_BITS) === PRIVATE_FILE_MODE)
      && (authorizedText.trim() === publicKey);
  }
  catch (error: unknown) {
    return false;
  }
}

/**
 Whether the creation marker stands with its mode and matches the user.

 @param folders - the job user's folder paths

 @param marker - creation marker read from disk

 @param markerPath - path of the creation marker

 @param name - user name

 @param root - root folder the job user's folder lies under

 @returns whether the marker stands with its mode and matches the user
 */
async function markerStands({
  folders,
  marker,
  markerPath,
  name,
  root,
}: {
  readonly folders: JobUserFolders;
  readonly marker: JobUserMarker;
  readonly markerPath: string;
  readonly name: string;
  readonly root: string;
},): Promise<boolean> {
  try {
    /**
     Filesystem information of the creation marker.
     */
    const markerInfo = await stat(markerPath,);
    return markerInfo.isFile()
      && ((markerInfo.mode & PERMISSION_BITS) === PRIVATE_FILE_MODE)
      && (marker.name === name)
      && (marker.base === folders.base)
      && (marker.root === root);
  }
  catch (error: unknown) {
    return false;
  }
}

//endregion Helpers

//region Checking the job user

/**
 Checks the job user, group, folders, profile, key and marker and logs one
 line for each.

 @param log - receives progress lines, absent for standard output

 @param markerDir - folder holding one marker per user, absent for the default

 @param name - user name to check

 @param root - root folder the job user's folder lies under, absent for the default

 @param run - stand-in for running a program, absent for the real runner

 @throws Error when a check finds a part missing

 @example
 ```ts
 await verifyMacosJobUser({ name: 'jobuser' });
 ```
 */
export async function verifyMacosJobUser({
  log = writeStdoutLine,
  markerDir = DEFAULT_MARKER_DIR,
  name,
  root = DEFAULT_JOB_USER_ROOT,
  run = defaultRunner,
}: {
  readonly name: string;
  readonly root?: string;
  readonly markerDir?: string;
  readonly run?: CommandRunner;
  readonly log?: (line: string,) => void;
},): Promise<void> {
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
  /**
   Creation marker when one stands.
   */
  const marker = (existing.kind === 'found') ? existing.marker : undefined;
  /**
   Every path below the job user's own folder.
   */
  const folders = jobUserFolders({
    markerDir,
    name,
    root: (marker === undefined) ? root : marker.root,
  },);
  /**
   Parts of the setup the checks found missing.
   */
  const missing: string[] = [];
  /**
   Records one check's line and remembers a missing part.
   */
  function recordCheck({
    label,
    ok,
  }: {
    readonly label: string;
    readonly ok: boolean;
  },): void {
    log(`${ok ? 'ok' : 'missing'}: ${label}`,);
    if (!ok)
      missing.push(label,);
  }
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
  const userId = attributeNumber({
    key: 'UniqueID',
    output: userRead.stdout,
  },);
  recordCheck({
    label: `user ${name}`,
    ok: (userRead.code === 0) && userId.found
      && ((marker === undefined) || (userId.value === marker.uid)),
  },);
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
  /**
   Group identifier the record answers.
   */
  const groupId = attributeNumber({
    key: 'PrimaryGroupID',
    output: groupRead.stdout,
  },);
  recordCheck({
    label: `group ${name}`,
    ok: (groupRead.code === 0) && groupId.found
      && ((marker === undefined) || (groupId.value === marker.gid)),
  },);
  recordCheck({
    label: `folders ${folders.base} and ${folders.internalFolder}`,
    ok: await foldersStand({
      folders,
      markerDir,
    },),
  },);
  recordCheck({
    label: `profile ${folders.profilePath}`,
    ok: await profileStands(folders,),
  },);
  recordCheck({
    label: `key ${folders.keyPath}`,
    ok: await keyStands(folders,),
  },);
  recordCheck({
    label: `marker ${markerPath}`,
    ok: (marker === undefined)
      ? false
      : await markerStands({
        folders,
        marker,
        markerPath,
        name,
        root,
      },),
  },);
  if (missing.length > 0) {
    throw new Error(`verification of ${name} failed: missing ${missing.join(
      '; ',
    )}`,);
  }
}

//endregion Checking the job user
