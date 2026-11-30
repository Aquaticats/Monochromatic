/**
 The folder a run's guard is read from when the run is armed: the folder of this package's own source, found from the folder the running
 module is in.

 A driver started from a checkout runs `src` itself, so the folder is the one its code sits in. A driver started from the package's
 build runs `dist/final/node`, and the package ships its sources beside that build, so the folder is `../../../src`. Which of the two
 holds the guard's entry is the answer, and a folder that holds no entry is a stop: a run armed from it would be handed links to a copy
 of nothing.

 @module
 */

import { access, } from 'node:fs/promises';
import { join, } from 'node:path';
import { GUARD_ENTRY_FILE_NAME, } from './names-of-a-runs-own-guard.ts';
import { errorCodeOf, } from './error-code-of.ts';

//region Constants

/**
 The source layout a built entry sits in, relative to the folder of the running module: `dist/final/node` beside `src`, which is where
 an installed package keeps the sources it ships.
 */
const SOURCE_FOLDER_BESIDE_A_BUILD = [
  '..',
  '..',
  '..',
  'src',
] as const;

//endregion Constants

//region Finding it

/**
 Says whether a path is there, without reading it.

 @param path - the path to look for

 @returns whether it is there

 @example
 ```ts
 const there = await isThere('/pkg/src/system-manager-guard-of-a-run.ts');
 ```
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    // A path that is not there is exactly what the caller asked about.
    if (errorCodeOf(error,) === 'ENOENT') {
      return false;
    }
    throw error;
  }
}

/**
 One folder a guard's source could be in, and whether it holds the guard's entry.
 */
type AWhereTheEntryIs = {
  /**
   The folder.
   */
  readonly candidate: string;

  /**
   Whether that folder holds the entry the guard's links ask.
   */
  readonly holds: boolean;
};

/**
 Finds the folder the guard's own source files are in.

 @param folder - the folder the running module is in, which is `import.meta.dirname` of the driver's own code

 @returns the folder the guard's files are read from

 @throws Error when neither layout holds the guard's entry, because a run whose guard cannot be found would be armed with links to
 files that are not there

 @example
 ```ts
 const source = await guardsSourceFolderOf({ folder: import.meta.dirname });
 ```
 */
export async function guardsSourceFolderOf({ folder, }: { readonly folder: string },): Promise<string> {
  /**
   The two folders a guard's source is found in: the one the module is in, and the one beside a build of it.
   */
  const candidates = [
    folder,
    join(
      folder,
      ...SOURCE_FOLDER_BESIDE_A_BUILD,
    ),
  ];
  /**
   Each candidate, and whether it holds the guard's entry.
   */
  const tried = await Promise.all(candidates.map(async function holdsTheEntry(candidate,): Promise<AWhereTheEntryIs> {
    return {
      candidate,
      holds: await isThere(join(
        candidate,
        GUARD_ENTRY_FILE_NAME,
      )),
    };
  },),);
  /**
   The first folder that holds the entry.
   */
  const found = tried.find(function holdsIt(one,) {
    return one.holds;
  },);
  if (found === undefined) {
    throw new Error(
      `this run's guard cannot be armed: none of ${candidates.join(', ')} holds ${GUARD_ENTRY_FILE_NAME}, so this driver can neither copy the guard into the run's folder nor say which code would answer the run's calls. Nothing was started.`,
    );
  }
  return found.candidate;
}

//endregion Finding it
