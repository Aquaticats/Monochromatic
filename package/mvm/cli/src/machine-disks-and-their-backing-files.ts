/**
 Which machines' disks name a file as their qcow2 backing file. A guest a create
 makes is a qcow2 overlay over a template, so replacing or removing that template
 changes the data under the guest. Read by `mvm update`, which keeps a template a
 guest's disk names, and by the removal of old ReactOS templates.

 A disk that cannot be read makes the answer unknown, and both readers then keep
 every file such a disk might name.

 @module
 */

import {
  readdir,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { VMS_DIR, } from './config.ts';
import {
  NO_BACKING_FILE,
  qcow2BackingFileName,
} from './qcow2-backing-file.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Returned when a disk under the machines folder could not be read, so which files
 the disks name is not known.
 */
export const DISKS_UNREADABLE: unique symbol = Symbol('a machine disk whose backing file could not be read',);

/**
 One qcow2 disk under the machines folder and the folder it is in.
 */
type MachineDisk = {
  /**
   The disk's path.
   */
  readonly disk: string;
  /**
   The machine folder's name, which is the machine's name, or a bake's.
   */
  readonly machine: string;
};

/**
 A file's identity, its device and inode, which names the file however a path reaches it.

 @param path - the file

 @returns the identity as `device:inode`

 @throws Error when the file cannot be read

 @example
 ```ts
 const identity = await fileIdentityOf('/home/user/.cache/mvm/images/template-ubuntu.qcow2');
 ```
 */
export async function fileIdentityOf(path: string,): Promise<string> {
  /**
   The file's status.
   */
  const status = await stat(path,);
  return `${String(status.dev,)}:${String(status.ino,)}`;
}

/**
 Every qcow2 disk under the machines folder: each machine's own, and a bake's.

 @returns the disks and their machines

 @example
 ```ts
 const disks = await disksUnderMachines();
 ```
 */
async function disksUnderMachines(): Promise<readonly MachineDisk[]> {
  /**
   The machines folder's entries, or none when it does not exist yet.
   */
  const folders = await (async function listed(): Promise<readonly string[]> {
    try {
      return await readdir(VMS_DIR,);
    }
    catch (error) {
      if (hasErrorCode({
        code: 'ENOENT',
        error,
      },)) {
        tagged({
          tag: disksUnderMachines.name,
          l,
        },)
          .debug(`no machines folder yet: ${String(error,)}`,);
        return [];
      }
      throw error;
    }
  })();
  /**
   Each folder's disks.
   */
  const perFolder = await Promise.all(folders.map(async function disksIn(machine,): Promise<readonly MachineDisk[]> {
    /**
     The folder's path.
     */
    const path = join(
      VMS_DIR,
      machine,
    );
    if (!(await stat(path,)).isDirectory())
      return [];
    return (await readdir(path,))
      .filter(function isDisk(name,) {
        return name.endsWith('.qcow2',);
      },)
      .map(function inFolder(name,) {
        return {
          disk: join(
            path,
            name,
          ),
          machine,
        };
      },);
  },),);
  return perFolder.flat();
}

/**
 The machines whose disks name each file as their backing file, by the file's identity.

 @returns machine names by `device:inode` of the file their disks name, or {@link DISKS_UNREADABLE}

 @example
 ```ts
 const named = await machinesByBackingFile();
 ```
 */
export async function machinesByBackingFile(): Promise<ReadonlyMap<string, readonly string[]> | typeof DISKS_UNREADABLE> {
  /**
   Logger scoped to this check.
   */
  const rl = tagged({
    tag: machinesByBackingFile.name,
    l,
  },);
  /**
   Machines found so far, by the identity of the file their disks name.
   */
  const named = new Map<string, string[]>();
  for (const {
    disk,
    machine,
  } of await disksUnderMachines()) {
    try {
      /**
       The file this disk names as its backing file.
       */
      // oxlint-disable-next-line no-await-in-loop -- one header read per disk; a disk that cannot be read ends the check
      const backing = await qcow2BackingFileName(disk,);
      if (backing === NO_BACKING_FILE)
        continue;
      /**
       The backing file's identity, the name read relative to the disk's folder when relative.
       */
      // oxlint-disable-next-line no-await-in-loop -- one stat per disk
      const identity = await fileIdentityOf(resolve(
        dirname(disk,),
        backing,
      ),);
      named.set(
        identity,
        [
          ...(named.get(identity,) ?? []),
          machine,
        ],
      );
    }
    catch (error) {
      rl.info(`${disk} could not be read, so every file a machine's disk may name is kept: ${String(error,)}`,);
      return DISKS_UNREADABLE;
    }
  }
  return named;
}

/**
 Stands for a file that does not exist, which no disk can be using.
 */
const NO_SUCH_FILE: unique symbol = Symbol('a file that does not exist',);

/**
 The machines whose disks name a file as their backing file.

 @param path - the file, such as a template

 @returns the machines' names, none when the file does not exist, or {@link DISKS_UNREADABLE}

 @example
 ```ts
 const holders = await machinesBackedBy(join(IMAGES_DIR, 'template-ubuntu.qcow2'));
 ```
 */
export async function machinesBackedBy(path: string,): Promise<readonly string[] | typeof DISKS_UNREADABLE> {
  /**
   The file's identity, when it exists.
   */
  const identity = await (async function identified(): Promise<string | typeof NO_SUCH_FILE> {
    try {
      return await fileIdentityOf(path,);
    }
    catch (error) {
      if (hasErrorCode({
        code: 'ENOENT',
        error,
      },))
        return NO_SUCH_FILE;
      throw error;
    }
  })();
  if (identity === NO_SUCH_FILE)
    return [];
  /**
   Machines by the file their disks name.
   */
  const named = await machinesByBackingFile();
  if (named === DISKS_UNREADABLE)
    return DISKS_UNREADABLE;
  return named.get(identity,) ?? [];
}
