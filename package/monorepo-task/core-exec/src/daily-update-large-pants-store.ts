/**
 Throws away the store in which Pants keeps the files and results of its tasks, once it has become large.

 Only the background service of Pants makes that store smaller, an hour after the service starts, and the calls of this
 repository run without it. Everything in the store can be made again, so the whole folder goes.
 `doc/troubleshooting/pants-says-missing-digest-when-a-part-of-its-store-is-full.md` tells what happens when it fills up.

 @module
 */

import {
  lstat,
  readdir,
  rename,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  folderIsOpen,
  isMissingPathError,
  NO_PROCFS,
  openFilePaths,
} from './daily-update-pants-leftovers-process.ts';

/**
 Bytes in one GiB.
 */
const BYTES_PER_GIB = 1_073_741_824;

/**
 Size past which the store goes: a quarter of the limit `pants.toml` sets for its files
 (`local_store_files_max_size_bytes`), which leaves many days for a day on which no Pants runs at the time of the update.
 It took fifteen days to fill 4 GiB, from 2026-12-18 to 2027-01-02.
 */
export const LARGE_PANTS_STORE_BYTES: number = 16 * BYTES_PER_GIB;

/**
 Folders of the store that hold databases, each split into parts.
 */
const DATABASE_FOLDERS = [
  'cache',
  'directories',
  'files',
] as const;

/**
 Name of the file that holds the content of one part.
 */
const DATABASE_FILE = 'data.mdb';

/**
 End of the name the store gets before it is deleted. A new Pants then makes a new store at the old place, and what an
 interrupted deletion left is found again by this name.
 */
const SET_ASIDE_ENDING = '.thrown-away-by-the-daily-update';

/**
 Reads how large one file is.

 @param path - absolute path

 @returns its size in bytes, 0 when it is not there
 */
async function sizeOf(path: string,): Promise<number> {
  try {
    return (await lstat(path,)).size;
  }
  catch (error) {
    if (isMissingPathError(error,))
      return 0;
    throw error;
  }
}

/**
 Reads the names in a folder.

 @param folder - absolute path

 @returns the names, none when the folder is not there
 */
async function namesIn(folder: string,): Promise<readonly string[]> {
  try {
    return await readdir(folder,);
  }
  catch (error) {
    if (isMissingPathError(error,))
      return [];
    throw error;
  }
}

/**
 Adds up the databases of a store.

 @param store - absolute path of the store

 @returns their size in bytes, 0 when there is no store
 */
async function sizeOfDatabases(store: string,): Promise<number> {
  /**
   Size of each part of each database.
   */
  const sizes = await Promise.all(DATABASE_FOLDERS.map(async function sizesIn(name,): Promise<readonly number[]> {
    /**
     Folder of one database.
     */
    const folder = join(
      store,
      name,
    );
    /**
     Names of its parts.
     */
    const parts = await namesIn(folder,);
    return await Promise.all(parts.map(async function sizeOfPart(part,): Promise<number> {
      return await sizeOf(join(
        folder,
        part,
        DATABASE_FILE,
      ),);
    },),);
  },),);
  return sizes
    .flat()
    .reduce(
    function add(
      sum,
      size,
    ): number {
      return sum + size;
    },
    0,
    );
}

/**
 Throws the store away when it is large and no running process has a file in it open.

 A Pants that starts between the look at the open files and the renaming can end with an error, and its next run works.

 @param store - absolute path of the store

 @param largeBytes - size past which it goes

 @param procRoot - procfs root used to find a process that has the store open

 @returns one line for the journal

 @throws Error when a folder can be neither read nor removed

 @example
 ```ts
 await throwAwayLargePantsStore({ store: '/home/me/.cache/pants/lmdb_store', },);
 ```
 */
export async function throwAwayLargePantsStore({
  store,
  largeBytes = LARGE_PANTS_STORE_BYTES,
  procRoot = '/proc',
}: {
  readonly store: string;
  readonly largeBytes?: number;
  readonly procRoot?: string;
},): Promise<string> {
  /**
   Name under which the store waits for its deletion.
   */
  const setAside = `${store}${SET_ASIDE_ENDING}`;
  // What an interrupted update left.
  await rm(
    setAside,
    {
      force: true,
      recursive: true,
    },
  );
  /**
   Size of the store in bytes.
   */
  const size = await sizeOfDatabases(store,);
  /**
   The size as the journal says it.
   */
  const inWords = `${(size / BYTES_PER_GIB).toFixed(1,)} GiB`;
  if (size <= largeBytes)
    return `Pants store: kept, it holds ${inWords}`;
  /**
   Files that running processes have open.
   */
  const openPaths = await openFilePaths(procRoot,);
  if ((openPaths === NO_PROCFS) || folderIsOpen({
    openPaths,
    folder: store,
  },))
    return `Pants store: kept although it holds ${inWords}, because a running process uses it; the next update tries again`;
  await rename(
    store,
    setAside,
  );
  await rm(
    setAside,
    { recursive: true, },
  );
  return `Pants store: thrown away, it held ${inWords}`;
}
