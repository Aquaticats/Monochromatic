/**
 Reads which files running processes hold open from procfs, so the Pants leftover cleanup can keep a folder a running
 Pants process still writes to.

 @module
 */

import {
  readdir,
  readlink,
} from 'node:fs/promises';
import {
  join,
  sep,
} from 'node:path';

//region Constants

/**
 Answer of {@link openFilePaths} when the machine has no procfs tree.
 */
export const NO_PROCFS: unique symbol = Symbol('procfs tree is absent on this machine',);

/**
 Error codes of a process entry that ended or belongs to another account.
 */
const UNREADABLE_PROCESS_CODES: ReadonlySet<string> = new Set([
  'EACCES',
  'ENOENT',
  'EPERM',
  'ESRCH',
],);

//endregion Constants

//region Errors and names

/**
 Whether an error says a path is not there.

 @param error - the caught value

 @returns true for a missing path error

 @example
 ```ts
 isMissingPathError(Object.assign(new Error('gone',), { code: 'ENOENT', },)); // true
 ```
 */
export function isMissingPathError(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'));
}

/**
 Whether an error says a procfs entry ended or belongs to another account.

 @param error - the caught value

 @returns true when a process scan can step over this entry
 */
function isUnreadableProcessError(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && ((typeof error.code) === 'string')
    && UNREADABLE_PROCESS_CODES.has(error.code,);
}

/**
 Whether a text is one or more digits.

 @param text - text to check

 @returns true when every character is an ASCII digit and the text is not empty

 @example
 ```ts
 isDigits('123'); // true
 ```
 */
export function isDigits(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

//endregion Errors and names

//region Procfs reads

/**
 Read the directory entries of a procfs root, or answer that the machine has none.

 @param procRoot - procfs root

 @returns entries, or {@link NO_PROCFS} when no procfs tree exists
 */
async function procfsEntries(procRoot: string,): Promise<readonly string[] | typeof NO_PROCFS> {
  try {
    return await readdir(procRoot,);
  }
  catch (error) {
    if (isMissingPathError(error,))
      return NO_PROCFS;
    throw error;
  }
}

/**
 Read one process's open descriptor names.

 @param procRoot - procfs root

 @param entry - process identifier entry

 @returns descriptor names, empty when the process ended or cannot be read
 */
async function descriptorNames({
  procRoot,
  entry,
}: {
  readonly procRoot: string;
  readonly entry: string;
},): Promise<readonly string[]> {
  try {
    return await readdir(join(
      procRoot,
      entry,
      'fd',
    ),);
  }
  catch (error) {
    if (isUnreadableProcessError(error,))
      return [];
    throw error;
  }
}

/**
 Read one process's open descriptor paths into a shared set.

 @param procRoot - procfs root

 @param entry - process identifier entry

 @param paths - set receiving every absolute path a process holds open
 */
async function addOpenPathsOfProcess({
  procRoot,
  entry,
  paths,
}: {
  readonly procRoot: string;
  readonly entry: string;
  readonly paths: Set<string>;
},): Promise<void> {
  if (!isDigits(entry,))
    return;
  /**
   Descriptor names of this process.
   */
  const descriptors = await descriptorNames({
    procRoot,
    entry,
  },);
  await Promise.all(descriptors.map(async function readDescriptor(descriptor) {
    try {
      /**
       Target path of this descriptor.
       */
      const target = await readlink(join(
        procRoot,
        entry,
        'fd',
        descriptor,
      ),);
      if (target.startsWith('/',))
        paths.add(target,);
    }
    catch (error) {
      if (!isUnreadableProcessError(error,))
        throw error;
    }
  },),);
}

/**
 Read the file paths every process holds open from a procfs tree.

 @param procRoot - procfs root, `/proc` on Linux

 @returns the open paths, or {@link NO_PROCFS} when no procfs tree exists

 @example
 ```ts
 await openFilePaths('/proc',);
 ```
 */
export async function openFilePaths(procRoot: string,): Promise<ReadonlySet<string> | typeof NO_PROCFS> {
  /**
   Process entries of the procfs root.
   */
  const entries = await procfsEntries(procRoot,);
  if (entries === NO_PROCFS)
    return NO_PROCFS;
  /**
   Every path a process holds open.
   */
  const paths = new Set<string>();
  await Promise.all(entries.map(async function readProcess(entry) {
    await addOpenPathsOfProcess({
      procRoot,
      entry,
      paths,
    },);
  },),);
  return paths;
}

/**
 Whether any open path lies in a folder.

 @param openPaths - paths processes hold open

 @param folder - absolute folder path

 @returns true when a path is the folder or lies below it

 @example
 ```ts
 folderIsOpen({ openPaths: new Set(['/r/logs',]), folder: '/r', }); // true
 ```
 */
export function folderIsOpen({
  openPaths,
  folder,
}: {
  readonly openPaths: ReadonlySet<string>;
  readonly folder: string;
},): boolean {
  /**
   Prefix that includes the folder separator, so a sibling with the same prefix does not match.
   */
  const prefix = folder.endsWith(sep,) ? folder : `${folder}${sep}`;
  for (const openPath of openPaths) {
    if ((openPath === folder) || openPath.startsWith(prefix,))
      return true;
  }
  return false;
}

//endregion Procfs reads
