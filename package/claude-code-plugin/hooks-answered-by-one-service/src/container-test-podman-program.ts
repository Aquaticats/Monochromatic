/**
 Finding the `podman` program the container proof runs, and keeping one copy of it on that program's search path so a run's
 hand-over program does not find itself again through a second link.

 @module
 */

import {
  access,
  realpath,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

/**
 Says whether a path is there, without throwing for a missing one.

 @param path - the path to look for

 @returns whether the path can be reached

 @example
 ```ts
 const there = await pathExists('/run/bin/podman');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (Error.isError(error,)) {
      return false;
    }
    return false;
  }
}

/**
 Reads a path's real file, or empty text when it cannot be read.

 @param path - the path to resolve

 @returns the real path, or empty text

 @example
 ```ts
 const real = await realFileOf('/run/bin/podman');
 ```
 */
async function realFileOf(path: string,): Promise<string> {
  try {
    return await realpath(path,);
  }
  catch (error) {
    return Error.isError(error,) ? '' : '';
  }
}

/**
 Finds the `podman` program to run. A folder on the search path that holds the record a run's launcher writes beside its podman
 entry is preferred, so the hand-over program reads that record instead of finding itself again further along the path.

 @returns the program path or name to run

 @example
 ```ts
 const podman = await podmanProgram();
 ```
 */
export async function podmanProgram(): Promise<string> {
  /**
   The search path's folders without empty entries.
   */
  const folders = (process.env
    .PATH
    ?? '')
    .split(':',)
    .filter(function isNotEmpty(folder,) {
      return folder !== '';
    },);
  /**
   Each folder's podman entry, whether it is there, and whether a launcher's record sits beside it.
   */
  const candidates = await Promise.all(folders.map(async function candidateIn(
    folder: string,
  ): Promise<{
    readonly candidate: string;
    readonly usable: boolean;
    readonly hasRecord: boolean;
  }> {
    /**
     The podman entry in this folder.
     */
    const candidate = join(
      folder,
      'podman',
    );
    /**
     Whether the entry is there.
     */
    const usable = await pathExists(candidate,);
    return {
      candidate,
      usable,
      hasRecord: usable && await pathExists(join(
        folder,
        'account-podman.json',
      ),),
    };
  },),);
  /**
   The entry with a launcher's record beside it, when one is on the path.
   */
  const withRecord = candidates.find(function hasRecord(candidate,) {
    return candidate.usable && candidate.hasRecord;
  },);
  if (withRecord !== undefined) {
    return withRecord.candidate;
  }
  /**
   The first podman entry on the path, used when no folder holds a record.
   */
  const first = candidates.find(function isUsable(candidate,) {
    return candidate.usable;
  },);
  return first?.candidate ?? 'podman';
}

/**
 Removes from the search path every other folder whose podman entry reaches the same program as the chosen one, so a hand-over
 program does not find itself again through a second link and hand its command over once more.

 @param podman - the chosen podman program

 @returns a search path with that one podman entry left

 @example
 ```ts
 const path = await searchPathWithOnePodman({ podman: '/run/bin/podman', });
 ```
 */
export async function searchPathWithOnePodman({
  podman,
}: {
  readonly podman: string;
},): Promise<string> {
  /**
   The chosen program's real file.
   */
  const chosenReal = await realFileOf(podman,);
  if (chosenReal === '') {
    return process.env
      .PATH
      ?? '';
  }
  /**
   The chosen program's folder, whose entry stays even when its real file is the same.
   */
  const chosenFolder = resolve(
    podman,
    '..',
  );
  /**
   Every folder on the search path without empty entries.
   */
  const folders = (process.env
    .PATH
    ?? '')
    .split(':',)
    .filter(function isNotEmpty(folder,) {
      return folder !== '';
    },);
  /**
   Whether each folder is kept.
   */
  const keep = await Promise.all(folders.map(async function keepsFolder(folder,) {
    if (resolve(folder,) === chosenFolder) {
      return true;
    }
    return (await realFileOf(join(
      folder,
      'podman',
    ),)) !== chosenReal;
  },),);
  return folders.filter(function keptAt(
    _folder,
    index,
  ) {
    return keep[index] === true;
  },)
    .join(':',);
}
