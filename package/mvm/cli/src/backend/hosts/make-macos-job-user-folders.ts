/**
 Makes the macOS job user's folders and its SSH key pair: its home and work
 folders on the big disk, a key folder only the administrator can read on the
 internal disk, and the public key in the account's authorized keys.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  requireOk,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Constants

/**
 Mode of the folder holding every job user of one name, so the job user can
 list names under it while its key folder stays private.
 */
const BASE_FOLDER_MODE = 0o755;

/**
 Mode of a folder others may pass through without listing.
 */
const TRAVERSE_FOLDER_MODE = 0o711;

/**
 Mode of a folder only the job user or the administrator may read.
 */
const PRIVATE_FOLDER_MODE = 0o700;

/**
 Mode of a file only its owner may read.
 */
const PRIVATE_FILE_MODE = 0o600;

/**
 Root's user and group ids as one owner argument.
 */
const ROOT_IDS = '0:0';

//endregion Constants

//region Types

/**
 Every path a job user's own folder holds.
 */
export type JobUserFolders = {
  /**
   User name every path below belongs to.
   */
  readonly name: string;
  /**
   Folder on the big disk holding the home and work folders of the job user.
   */
  readonly base: string;
  /**
   The account's home folder.
   */
  readonly home: string;
  /**
   The account's work folder.
   */
  readonly work: string;
  /**
   Folder on the internal disk, below the marker folder, holding the profile and key folder.
   */
  readonly internalFolder: string;
  /**
   Folder on the internal disk holding the job user's SSH key pair, readable by the administrator.
   */
  readonly sshFolder: string;
  /**
   Private key of the job user's SSH key pair.
   */
  readonly keyPath: string;
  /**
   Authorized keys file inside the account's home folder.
   */
  readonly authorizedKeys: string;
  /**
   Sandbox profile the job runs under.
   */
  readonly profilePath: string;
};

//endregion Types

//region Paths

/**
 Works out every path below one job user's folders.

 @param markerDir - folder holding one marker per user and the internal user folders

 @param name - user name

 @param root - root folder every job user's folder lies under on the big disk

 @returns the job user's folder paths

 @example
 ```ts
 jobUserFolders({ markerDir: '/var/db/macos-job-users', name: 'jobuser', root: '/Volumes/MacData/job-users' });
 ```
 */
export function jobUserFolders({
  markerDir,
  name,
  root,
}: {
  readonly markerDir: string;
  readonly name: string;
  readonly root: string;
},): JobUserFolders {
  /**
   Folder on the big disk holding the home and work folders of the job user.
   */
  const base = join(
    root,
    name,
  );
  /**
   The account's home folder.
   */
  const home = join(
    base,
    'home',
  );
  /**
   Folder on the internal disk holding the profile and key folder.
   */
  const internalFolder = join(
    markerDir,
    name,
  );
  /**
   Folder on the internal disk holding the job user's SSH key pair.
   */
  const sshFolder = join(
    internalFolder,
    'ssh',
  );
  return {
    authorizedKeys: join(
      home,
      '.ssh',
      'authorized_keys',
    ),
    base,
    home,
    internalFolder,
    keyPath: join(
      sshFolder,
      'id_ed25519',
    ),
    name,
    profilePath: join(
      internalFolder,
      'job-user.sb',
    ),
    sshFolder,
    work: join(
      base,
      'work',
    ),
  };
}

//endregion Paths

//region Making the folders and key

/**
 Makes the job user's internal, home, work and key folders, its SSH key pair
 and its authorized keys file.

 @param adminIds - owner of the key folder and its key, as user and group id

 @param folders - the job user's folder paths

 @param gid - group id of the job user

 @param log - receives progress lines

 @param run - stand-in for running a program

 @param uid - user id of the job user

 @throws Error when a step fails

 @example
 ```ts
 await makeJobUserFoldersAndKey({ adminIds, folders, gid, log, run, uid });
 ```
 */
export async function makeJobUserFoldersAndKey({
  adminIds,
  folders,
  gid,
  log,
  run,
  uid,
}: {
  readonly adminIds: string;
  readonly folders: JobUserFolders;
  readonly gid: number;
  readonly log: (line: string,) => void;
  readonly run: CommandRunner;
  readonly uid: number;
},): Promise<void> {
  /**
   Owner user id and group id of the job user, as one argument.
   */
  const owner = `${String(uid,)}:${String(gid,)}`;
  /**
   Folder holding the marker files and one internal folder per job user.
   */
  const markerDir = dirname(folders.internalFolder,);
  log(`step: create home, work, key and profile folders under ${folders.base} and ${folders.internalFolder}`,);
  await mkdir(
    folders.sshFolder,
    { recursive: true, },
  );
  await mkdir(
    folders.home,
    { recursive: true, },
  );
  await mkdir(
    folders.work,
    { recursive: true, },
  );
  await chmod(
    folders.base,
    BASE_FOLDER_MODE,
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
  await chmod(
    markerDir,
    TRAVERSE_FOLDER_MODE,
  );
  requireOk({
    answer: await run({
      args: [
        ROOT_IDS,
        folders.internalFolder,
      ],
      command: 'chown',
    },),
    what: 'own internal folder',
  },);
  await chmod(
    folders.internalFolder,
    TRAVERSE_FOLDER_MODE,
  );
  requireOk({
    answer: await run({
      args: [
        owner,
        folders.home,
        folders.work,
      ],
      command: 'chown',
    },),
    what: 'own home and work',
  },);
  await chmod(
    folders.home,
    PRIVATE_FOLDER_MODE,
  );
  await chmod(
    folders.work,
    PRIVATE_FOLDER_MODE,
  );
  requireOk({
    answer: await run({
      args: [
        adminIds,
        folders.sshFolder,
      ],
      command: 'chown',
    },),
    what: 'own key folder',
  },);
  await chmod(
    folders.sshFolder,
    PRIVATE_FOLDER_MODE,
  );
  log(`step: generate SSH key ${folders.keyPath}`,);
  requireOk({
    answer: await run({
      args: [
        '-t',
        'ed25519',
        '-f',
        folders.keyPath,
        '-N',
        '',
        '-C',
        folders.name,
      ],
      command: 'ssh-keygen',
    },),
    what: 'generate SSH key',
  },);
  await chmod(
    folders.keyPath,
    PRIVATE_FILE_MODE,
  );
  await chmod(
    folders.sshFolder,
    PRIVATE_FOLDER_MODE,
  );
  requireOk({
    answer: await run({
      args: [
        '-R',
        adminIds,
        folders.sshFolder,
      ],
      command: 'chown',
    },),
    what: 'own SSH key',
  },);
  /**
   Public key line `ssh-keygen` wrote beside the private key.
   */
  const publicKey = (await readFile(
    `${folders.keyPath}.pub`,
    'utf8',
  ))
    .trim();
  await mkdir(
    join(
      folders.home,
      '.ssh',
    ),
    { recursive: true, },
  );
  await writeFile(
    folders.authorizedKeys,
    `${publicKey}\n`,
    { mode: PRIVATE_FILE_MODE, },
  );
  requireOk({
    answer: await run({
      args: [
        '-R',
        owner,
        folders.home,
      ],
      command: 'chown',
    },),
    what: 'own home folder',
  },);
  await chmod(
    join(
      folders.home,
      '.ssh',
    ),
    PRIVATE_FOLDER_MODE,
  );
  await chmod(
    folders.authorizedKeys,
    PRIVATE_FILE_MODE,
  );
  log(`step: install SSH public key in ${folders.authorizedKeys}`,);
}

//endregion Making the folders and key
