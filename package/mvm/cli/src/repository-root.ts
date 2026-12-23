/**
 Finding the repository root a dev-tools recipe reads its lock file from.

 The recipe reads `chromapm.lock.json` under the root it is given, and an mvm
 command may run from any folder of the checkout, so the nearest folder holding
 that lock file above the starting folder is the root.

 @module
 */

import { access, } from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

//region Constants

/**
 File whose folder is the repository root the recipe reads.
 */
const REPOSITORY_MARKER = 'chromapm.lock.json';

//endregion Constants

//region Search

/**
 Finds the nearest folder at or above one starting folder that holds the
 repository's lock file.

 @param start - folder to start the search from

 @returns the folder holding the lock file, or the resolved starting folder when none above it does

 @example
 ```ts
 const root = await repositoryRootFrom(process.cwd());
 ```
 */
export async function repositoryRootFrom(start: string,): Promise<string> {
  /**
   Resolved folder the search starts from, returned when no folder above holds the lock file.
   */
  const resolvedStart = resolve(start,);
  for (
    let current = resolvedStart;
    ;
    current = dirname(current,)
  ) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one folder at a time up the tree, ending at the filesystem root
      await access(join(
        current,
        REPOSITORY_MARKER,
      ),);
      return current;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)))
        throw error;
    }
    if (dirname(current,) === current)
      return resolvedStart;
  }
}

//endregion Search
