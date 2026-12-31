/**
 The folder one machine keeps under the account's `vms` directory: who makes it,
 what it is allowed to hold, what a destroy removes, and which folders name a
 machine nothing is behind any more.

 `mvm` writes one folder per machine under {@link VMS_DIR}, holding the disk, the
 seed ISO, the domain XML, `meta.json`, and, where the guest has one, the
 `shared` folder its files travel through (`create.ts`, `clone.ts`). The folder is
 the machine's scratch area, not a place a person keeps work of their own, which
 is why a destroy takes the whole of it
 (`package/mvm/cli/doc/moving-files-in-and-out-of-a-machine.md`).

 A cloud backend keeps no such folder of its own: its disk lives at the provider,
 and the folder a name there has on this host was made by something else, such as
 a `push` that named the local backend for a machine that backend does not have.
 The questions below are the ones every destroy asks before it removes anything.

 @module
 */

import {
  readdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  SHARED_DIR_NAME,
  validateName,
  VMS_DIR,
} from './config.ts';
import { isAbsentPathError, } from './path-exists.ts';

//region What a machine's folder is

/**
 File name of the disk a create, a clone and a template bake give a machine.
 */
export const MACHINE_DISK_FILE_NAME = 'disk.qcow2';

/**
 Names of the files a machine record leaves in its folder.

 A folder holding any of them belongs to a machine this host knows: a libvirt
 machine's disk, domain XML or metadata, or the `image` text an older `mvm` wrote
 before `meta.json` existed. A folder holding none of them was made by something
 else, so a destroy on a backend that keeps no folder of its own leaves it alone
 rather than deleting it.
 */
export const MACHINE_RECORD_FILES: readonly string[] = [
  MACHINE_DISK_FILE_NAME,
  'domain.xml',
  'image',
  'meta.json',
];

/**
 Absolute path of one machine's folder under {@link VMS_DIR}.

 @param name - VM name without the mvm- prefix

 @returns path of the folder, whether or not anything is there

 @example
 ```ts
 machineFolder({ name: 'dev-01' }); // '<data dir>/vms/dev-01'
 ```
 */
export function machineFolder({ name, }: { readonly name: string; },): string {
  return join(
    VMS_DIR,
    name,
  );
}

/**
 Absolute path of the disk this host made for one machine.

 A create, a clone and the template bake all write the machine's disk under
 {@link MACHINE_DISK_FILE_NAME} inside its folder, and a domain definition points
 there, so this is the path a destroy names as the storage it may have left.

 @param name - VM name without the mvm- prefix

 @returns path of the disk file, whether or not anything is there

 @example
 ```ts
 machineDiskPath({ name: 'dev-01' }); // '<data dir>/vms/dev-01/disk.qcow2'
 ```
 */
export function machineDiskPath({ name, }: { readonly name: string; },): string {
  return join(
    machineFolder({ name, },),
    MACHINE_DISK_FILE_NAME,
  );
}

/**
 Names of the folders that stand under {@link VMS_DIR}, sorted.

 @returns the names, or none when no folder stands there

 @example
 ```ts
 const folders = await machineFolderNames(); // ['dev-01', 'left-over']
 ```
 */
export async function machineFolderNames(): Promise<readonly string[]> {
  try {
    /**
     Entries of the vms directory, files and folders alike.
     */
    const entries = await readdir(
      VMS_DIR,
      { withFileTypes: true, },
    );
    return entries
      .filter(function isFolder(entry,) {
        return entry.isDirectory();
      },)
      .map(function named(entry,) {
        return entry.name;
      },)
      .toSorted();
  }
  catch (error: unknown) {
    if (isAbsentPathError(error,))
      return [];
    throw error;
  }
}

/**
 Whether a folder holds the records of a machine this host knows.

 @param folder - absolute path of one machine's folder

 @returns whether any of {@link MACHINE_RECORD_FILES} is there

 @example
 ```ts
 await folderHoldsMachineRecords({ folder: machineFolder({ name: 'dev-01' }) });
 ```
 */
export async function folderHoldsMachineRecords({
  folder,
}: {
  readonly folder: string;
},): Promise<boolean> {
  try {
    /**
     Entries of the folder itself.
     */
    const entries = await readdir(folder,);
    return entries
      .some(function isRecordFile(entry,) {
        return MACHINE_RECORD_FILES.includes(entry,);
      },);
  }
  catch (error: unknown) {
    // A folder that is not there holds no records, and a folder this process may
    // not read is not the same answer.
    if (isAbsentPathError(error,))
      return false;
    throw error;
  }
}

/**
 The names that stand under {@link VMS_DIR} without a machine behind them.

 A name is accounted for when the backend's own listing carries it; every other
 folder names a machine that was destroyed, one whose create never finished, or
 one another backend has. The answer names them and decides nothing about them:
 a person reads it before removing anything.

 @param folders - what stands under {@link VMS_DIR}

 @param machines - the names the backend's listing carries

 @returns the folder names no listing carries, in the order given

 @example
 ```ts
 namesWithNoMachine({ folders: ['dev-01', 'left-over'], machines: ['dev-01'] }); // ['left-over']
 ```
 */
export function namesWithNoMachine({
  folders,
  machines,
}: {
  readonly folders: readonly string[];
  readonly machines: readonly string[];
},): readonly string[] {
  return folders.filter(function unaccounted(name,) {
    return !machines.includes(name,);
  },);
}

//endregion What a machine's folder is

//region Removing one

/**
 Counts the files inside one machine's shared folder, which a destroy reports
 before the folder goes.

 The shared folder is where a guest's files land (`README.md`, "Shared
 directory"), so a destroy that finds none says nothing and one that finds some
 says how many, because a file a person still wanted is gone with the machine.

 @param folder - absolute path of one machine's folder

 @returns how many regular files the shared folder holds, at any depth

 @example
 ```ts
 await sharedFolderFileCount({ folder: machineFolder({ name: 'dev-01' }) });
 ```
 */
export async function sharedFolderFileCount({
  folder,
}: {
  readonly folder: string;
},): Promise<number> {
  try {
    /**
     Every entry under the shared folder, at any depth.
     */
    const entries = await readdir(
      join(
        folder,
        SHARED_DIR_NAME,
      ),
      {
        recursive: true,
        withFileTypes: true,
      },
    );
    return entries
      .filter(function isFile(entry,) {
        return entry.isFile();
      },)
      .length;
  }
  catch (error: unknown) {
    if (isAbsentPathError(error,))
      return 0;
    throw error;
  }
}

/**
 Removes one machine's folder and everything in it, saying what went with it.

 A machine that has been destroyed leaves nothing of itself under
 {@link VMS_DIR}: no disk, no metadata, and no shared folder. A folder that is not
 there is not an error, because a create that never made one and a destroy that
 already ran both leave nothing to remove.

 @param name - VM name without the mvm- prefix

 @param rl - tagged logger the removal is reported through

 @returns how many files the shared folder held, which the caller may report

 @throws Error when the name is not a valid VM name, before anything is removed

 @example
 ```ts
 await removeMachineFolder({ name: 'dev-01', rl });
 ```
 */
export async function removeMachineFolder({
  name,
  rl,
}: {
  readonly name: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<number> {
  validateName(name,);
  /**
   Folder holding everything this host kept for the machine.
   */
  const folder = machineFolder({ name, },);
  /**
   Files in the shared folder, counted before the folder goes so the line below
   can name them.
   */
  const sharedFiles = await sharedFolderFileCount({ folder, },);
  if (sharedFiles > 0) {
    rl.info(
      `the shared folder of ${name} held ${String(sharedFiles,)} ${
        (sharedFiles === 1) ? 'file' : 'files'
      }, which a destroy takes with the machine; pull a file you want to keep before destroying`,
    );
  }
  await rm(
    folder,
    {
      force: true,
      recursive: true,
    },
  );
  rl.debug(`removed ${folder}`,);
  return sharedFiles;
}

//endregion Removing one
