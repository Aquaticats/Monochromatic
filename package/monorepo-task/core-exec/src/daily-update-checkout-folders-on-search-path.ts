/**
 Builds the search path of the daily update's steps: the checkout's own folders first, in the order the repository
 declaration named them, then what the process inherited.

 @module
 */

import { stat, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

//region Constants

/**
 Checkout-relative folders placed before the inherited search path, in the order the repository declaration listed them:
 the shadow folders, the pants guard, the locked tools' folders and the workspace programs.
 */
export const CHECKOUT_FOLDERS_ON_SEARCH_PATH: readonly string[] = [
  '.cache/search-shadow-bin',
  '.cache/pnpm-shadow-bin',
  '.cache/cargo-shadow-bin',
  'package/monorepo-task/core-exec/src/on-search-path-before-the-locked-pants',
  '.cache/chromapm-bin',
  '.cache/monochromatic-git-policy-cli-bin',
  'node_modules/.bin',
];

//endregion Constants

//region Building the path

/**
 Whether a path holds a folder.

 @param path - absolute path to inspect

 @returns true when the path is an existing folder

 @throws Error when the path cannot be inspected for a reason other than being absent

 @example
 ```ts
 await isFolder('/repo/node_modules/.bin'); // true when the folder is there
 ```
 */
async function isFolder(path: string,): Promise<boolean> {
  try {
    /**
     What the path holds.
     */
    const info = await stat(path,);
    return info.isDirectory();
  }
  catch (error) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Builds the search path the daily update gives its steps: every checkout folder that is there comes first in the
 declared order, then the inherited entries that those folders do not already name, each once.

 @param checkout - absolute path of the checkout whose folders lead the path

 @param searchPath - search path the process inherited

 @returns the search path string

 @throws Error when a checkout folder cannot be inspected for a reason other than being absent

 @example
 ```ts
 await searchPathWithCheckoutFolders({ checkout: '/repo', searchPath: '/usr/bin:/bin', },);
 ```
 */
export async function searchPathWithCheckoutFolders({
  checkout,
  searchPath = '',
}: {
  readonly checkout: string;
  readonly searchPath?: string;
},): Promise<string> {
  /**
   Unique search path entries in their final order.
   */
  const entries = new Map<string, string>();
  /**
   Each declared folder with whether the checkout holds it.
   */
  const folders = await Promise.all(CHECKOUT_FOLDERS_ON_SEARCH_PATH.map(async function folderOf(folder,) {
    /**
     Absolute folder in the checkout.
     */
    const absolute = join(
      checkout,
      folder,
    );
    return {
      absolute,
      present: await isFolder(absolute,),
    };
  },),);
  for (const {
    absolute,
    present,
  } of folders) {
    if (present)
      entries.set(
        absolute,
        absolute,
      );
  }
  if (searchPath !== '') {
    for (const entry of searchPath.split(delimiter,)) {
      if (!entries.has(entry,))
        entries.set(
          entry,
          entry,
        );
    }
  }
  return [...entries.values(),].join(delimiter,);
}

//endregion Building the path
