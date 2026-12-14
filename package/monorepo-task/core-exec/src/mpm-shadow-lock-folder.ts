/**
 Looking inside a store folder of a toolchain root: which version folders exist, whether an install finished, where its
 program is, and removing what a killed task left. The layout is the one the program's installer keeps for an archive-route
 tool that this repository publishes (`archive_staging.rs`, `published_archive.rs`, `layout.rs`).

 Every name both eras use comes from `mpm-shadow-lock-layout.ts`, so a folder written before the rename to `chromapm` is
 found by the same search as one written since.

 Imports only `node:` modules, so it runs from source on a checkout without `node_modules`.

 @module
 */

import {
  readdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  COMPLETE_MARKERS,
  CURRENT_LINK_NAME,
  isNotFound,
  PROGRAM_NAMES,
  statsAt,
} from './mpm-shadow-lock-layout.ts';
import { compareVersions, } from './mpm-shadow-lock-read.ts';

//region Finding the program in an install

/**
 How many folder levels below a version folder the program is searched for (`MAX_BIN_SEARCH_DEPTH` in `layout.rs`).
 */
export const SEARCH_DEPTH = 3;

/**
 The program inside a folder: a regular file named either of the program's names in the folder itself or up to three folders
 below, the same search the program's installer makes (`layout.rs`, `find_bin_under`). The primary name is looked for first at
 every level, so a folder written since the rename wins over one written before it.

 @param directory - Folder to search

 @param depth - How many more levels to go down

 @returns Path of the file, or an empty string when there is none

 @example
 ```ts
 const program = await findProgramUnder({ directory: versionFolder, depth: 3, },);
 ```
 */
export async function findProgramUnder(
  {
    directory,
    depth,
  }: {
    readonly directory: string;
    readonly depth: number;
  },
): Promise<string> {
  /**
   The path each of the program's names would have straight in this folder, empty where it is not a regular file.
   */
  const direct: readonly string[] = await Promise.all(PROGRAM_NAMES.map(async function named(name,) {
    /**
     The path this name would have.
     */
    const path = join(
      directory,
      name,
    );
    /**
     What is there, following a link to the program an install nests.
     */
    const found = await statsAt({
      path,
      followLinks: true,
    },);
    return (found.found
      && found.stats
        .isFile()) ? path : '';
  },),);
  /**
   The first name that is a regular file here.
   */
  const file = direct.find(function isThere(path,) {
    return path !== '';
  },);
  if (file !== undefined)
    return file;
  if (depth === 0)
    return '';
  /**
   Subfolders, in name order.
   */
  const entries = await readdir(
    directory,
    { withFileTypes: true, },
  );
  /**
   Names of the subfolders.
   */
  const folders = entries.filter(function isFolder(entry,) {
    return entry.isDirectory();
  },)
    .map(function toName(entry,) {
      return entry.name;
    },)
    .toSorted();
  /**
   What each subfolder holds.
   */
  const found = await Promise.all(folders.map(function search(name,) {
    return findProgramUnder({
      directory: join(
        directory,
        name,
      ),
      depth: depth - 1,
    },);
  },),);
  return found.find(function hasProgram(path,) {
    return path !== '';
  },) ?? '';
}

/**
 Whether a version folder holds a finished install: a completion marker as a regular file (a link of that name does not
 count) and the program (`published_archive.rs`, `is_finished`). Either era's marker counts.

 @param versionDirectory - A version folder of a store

 @returns True when the install finished

 @example
 ```ts
 await isFinishedVersion(join(toolDirectory, '0.3.0',),); // true
 ```
 */
export async function isFinishedVersion(versionDirectory: string,): Promise<boolean> {
  /**
   Which of the marker names are regular files there, an era's link of that name not counting.
   */
  const marks: readonly boolean[] = await Promise.all(COMPLETE_MARKERS.map(async function checkMarker(name,) {
    /**
     What is at that name.
     */
    const found = await statsAt({
      path: join(
        versionDirectory,
        name,
      ),
      followLinks: false,
    },);
    return found.found
      && found.stats
        .isFile();
  },),);
  /**
   Whether any of them was there.
   */
  const marked = marks.includes(true,);
  return marked && (await findProgramUnder({
    directory: versionDirectory,
    depth: SEARCH_DEPTH,
  },) !== '');
}

/**
 The version folders of a store, newest first: plain folders that are not hidden and not `current`.

 @param toolDirectory - A store folder of a toolchain root

 @returns Folder names; empty when the store folder does not exist

 @example
 ```ts
 const names = await listVersionNames(join(toolchainRoot, TOOL_DIRECTORY_NAME,),); // ['0.3.1', '0.3.0']
 ```
 */
export async function listVersionNames(toolDirectory: string,): Promise<readonly string[]> {
  try {
    /**
     Everything in the tool folder.
     */
    const entries = await readdir(
      toolDirectory,
      { withFileTypes: true, },
    );
    return entries.filter(function isVersionFolder(entry,) {
      return entry.isDirectory() && (!entry.name
        .startsWith('.',))
        && (entry.name !== CURRENT_LINK_NAME);
    },)
      .map(function toName(entry,) {
        return entry.name;
      },)
      .toSorted(function newestFirst(
        left,
        right,
      ) {
        return compareVersions({
          left: right,
          right: left,
        },);
      },);
  }
  catch (error) {
    if (isNotFound(error,))
      return [];
    throw error;
  }
}

//endregion Finding the program in an install

//region Cleaning what a killed task left

/**
 How old a hidden leftover must be before it is removed, in milliseconds. A process id that no longer exists in this process
 namespace can still belong to a live task in another one (a container that shares the data home), whose staging folder is
 being written now; a download and an unpacking take seconds, so a leftover that was touched in the last ten minutes is left.
 */
export const STALE_LEFTOVER_AGE_MS = 600_000;

/**
 Whether a hidden leftover was last changed longer ago than {@link STALE_LEFTOVER_AGE_MS}.

 @param path - The leftover

 @returns True when it is old enough to remove; false when it was changed recently or is already gone

 @example
 ```ts
 await isOldEnough(join(toolDirectory, '.0.2.1.staging.4242',),);
 ```
 */
async function isOldEnough(path: string,): Promise<boolean> {
  /**
   What is at the leftover, the link itself and not what it names.
   */
  const found = await statsAt({
    path,
    followLinks: false,
  },);
  return found.found && ((Date.now()
    - found.stats
      .mtimeMs) >= STALE_LEFTOVER_AGE_MS);
}

/**
 A hidden leftover and whether it is old enough to remove.

 @example
 ```ts
 const aged: AgedLeftover = { name: '.0.2.1.staging.4242', old: true, };
 ```
 */
type AgedLeftover = {
  readonly name: string;
  readonly old: boolean;
};

/**
 Whether the process id in a hidden leftover's name belongs to a process that is gone.

 @param pid - Process id taken from the name

 @returns True when no such process exists; false when it runs, exists under another user, or the id is 0

 @example
 ```ts
 isGone(4242,);
 ```
 */
function isGone(pid: number,): boolean {
  if (pid === 0)
    return false;
  try {
    process.kill(
      pid,
      0,
    );
    return false;
  }
  catch (error) {
    return Error.isError(error,) && ('code' in error)
      && (error.code === 'ESRCH');
  }
}

/**
 Whether a name is `.<version>.<purpose>.<pid>` for one of the purposes this module and the installer give a hidden
 sibling.

 @param name - Entry name in the tool folder

 @returns True for a staging folder, a download or a moved-aside copy

 @example
 ```ts
 hasLeftoverPurpose('.0.3.0.staging.4242',); // true
 ```
 */
function hasLeftoverPurpose(name: string,): boolean {
  return [
    '.staging.',
    '.download.',
    '.replaced.',
  ].some(function namesPurpose(purpose,) {
    return name.includes(purpose,);
  },);
}

/**
 The process id at the end of a leftover's name.

 @param name - Entry name in the tool folder

 @returns The number after the last dot, or 0 when that is not a positive integer

 @example
 ```ts
 pidOf('.0.2.1.staging.4242',); // 4242
 ```
 */
function pidOf(name: string,): number {
  /**
   The text after the last dot as a number.
   */
  const pid = Number(name.slice(name.lastIndexOf('.',) + 1,),);
  return Number.isInteger(pid,) && (pid > 0) ? pid : 0;
}

/**
 Removes the hidden leftovers a killed task left in a store folder: staging folders, downloads and moved-aside copies that
 were named after the id of a process that is gone (`.<version>.staging.<pid>`, `.<version>.download.<pid>`,
 `.<version>.replaced.<pid>`) and were last changed at least ten minutes ago. The age check covers a live task in another
 process id namespace that shares the data home, whose id this namespace does not know.

 @param toolDirectory - A store folder of a toolchain root

 @param log - Prints one note for the person running the task

 @example
 ```ts
 await removeStaleHidden({ toolDirectory, log, },);
 ```
 */
export async function removeStaleHidden(
  {
    toolDirectory,
    log,
  }: {
    readonly toolDirectory: string;
    readonly log: (line: string,) => void;
  },
): Promise<void> {
  /**
   Everything in the tool folder.
   */
  const entries = await readdir(
    toolDirectory,
    { withFileTypes: true, },
  );
  /**
   The hidden leftovers whose process is gone.
   */
  const gone = entries.map(function toName(entry,) {
    return entry.name;
  },)
    .filter(function isLeftoverOfAGoneProcess(name,) {
      return name.startsWith('.',) && hasLeftoverPurpose(name,)
        && isGone(pidOf(name,),);
    },);
  /**
   For each, whether it was also last changed long enough ago.
   */
  const aged = await Promise.all(gone.map(async function checkAge(name,): Promise<AgedLeftover> {
    return {
      name,
      old: await isOldEnough(join(
        toolDirectory,
        name,
      ),),
    };
  },),);
  /**
   The names of the old ones.
   */
  const stale = aged.filter(function isOld(entry: AgedLeftover,) {
    return entry.old;
  },)
    .map(function toName(entry: AgedLeftover,) {
      return entry.name;
    },);
  await Promise.all(stale.map(async function remove(name,) {
    await rm(
      join(
        toolDirectory,
        name,
      ),
      {
        recursive: true,
        force: true,
      },
    );
    log(`removed ${join(
      toolDirectory,
      name,
    )}, left by a task that was killed`,);
  },),);
}

//endregion Cleaning what a killed task left
