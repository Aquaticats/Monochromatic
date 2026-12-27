/**
 Reads the `PATH` a start gives its session's own processes: the checkout's own folders first in the order
 `chromapm.plan.jsonc` names them, then the inherited path, each entry once.

 @module
 */

import {
  readdir,
  stat,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import { env, } from 'node:process';

//region Constants

/**
 Checkout-relative folders placed before the inherited search path, in the order `chromapm.plan.jsonc` names them:
 the shadow folders, the pants guard, the locked tools' folders, the workspace programs and each package's own bin folder.
 */
export const CHECKOUT_FOLDERS_ON_SEARCH_PATH: readonly string[] = [
  '.cache/search-shadow-bin',
  '.cache/pnpm-shadow-bin',
  '.cache/cargo-shadow-bin',
  'package/monorepo-task/core-exec/src/on-search-path-before-the-locked-pants',
  '.cache/chromapm-bin',
  '.cache/monochromatic-git-policy-cli-bin',
  'node_modules/.bin',
  'package/*/*/node_modules/.bin',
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
      && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR')))
      return false;
    throw error;
  }
}

/**
 Expands one checkout-relative folder pattern, whose whole segments named `*` stand for each folder at that position in
 sorted order.

 @param checkout - absolute path of the checkout whose folders lead the path

 @param pattern - checkout-relative folder pattern

 @returns each checkout-relative folder the pattern names

 @throws Error when a folder cannot be listed for a reason other than being absent

 @example
 ```ts
 await expandFolderPattern({ checkout: '/repo', pattern: 'package/*' });
 ```
 */
async function expandFolderPattern({
  checkout,
  pattern,
}: {
  readonly checkout: string;
  readonly pattern: string;
},): Promise<readonly string[]> {
  /**
   Checkout-relative folders reached so far.
   */
  let candidates: readonly string[] = [''];
  for (const segment of pattern.split('/',)) {
    /**
     Checkout-relative folders after this segment.
     */
    const next: string[] = [];
    if (segment === '*') {
      for (const candidate of candidates) {
        /**
         Names in this candidate folder.
         */
        let names: readonly string[];
        try {
          names = await readdir(join(checkout, candidate,),);
        }
        catch (error) {
          if (Error.isError(error,)
            && ('code' in error)
            && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR')))
            continue;
          throw error;
        }
        for (const name of [...names,].sort()) {
          /**
           Folder this name spells inside the checkout.
           */
          const relative = (candidate === '') ? name : `${candidate}/${name}`;
          if (await isFolder(join(checkout, relative,),))
            next.push(relative,);
        }
      }
    }
    else {
      for (const candidate of candidates)
        next.push((candidate === '') ? segment : `${candidate}/${segment}`,);
    }
    candidates = next;
  }
  return candidates;
}

/**
 Builds the search path a start gives its session's processes: every checkout folder that is there comes first in the
 declared order, then the inherited entries that those folders do not already name, each once.

 @param checkout - absolute path of the checkout whose folders lead the path

 @param searchPath - search path the process inherited

 @returns the search path string

 @throws Error when a checkout folder cannot be inspected for a reason other than being absent

 @example
 ```ts
 await searchPathWithCheckoutFolders({ checkout: '/repo', searchPath: '/usr/bin:/bin', });
 ```
 */
export async function searchPathWithCheckoutFolders({
  checkout,
  searchPath,
}: {
  readonly checkout: string;
  readonly searchPath: string;
},): Promise<string> {
  /**
   Unique search path entries in their final order.
   */
  const entries = new Map<string, string>();
  for (const pattern of CHECKOUT_FOLDERS_ON_SEARCH_PATH) {
    for (const folder of await expandFolderPattern({
      checkout,
      pattern,
    },)) {
      /**
       Absolute folder in the checkout.
       */
      const absolute = join(
        checkout,
        folder,
      );
      if (await isFolder(absolute,))
        entries.set(
          absolute,
          absolute,
        );
    }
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

/**
 Reads the `PATH` the session's own processes get, which a systemd unit does not inherit from the shell that started this command.

 It is read before any check that asks about the session, and reading it makes nothing: it is one question of the environment
 the run is about to be started with, and a start refused after it leaves no worktree, no run folder and no unit.

 @param checkoutFolder - the folder the session's environment is read in

 @param searchPath - search path the process inherited

 @returns the `PATH` the session's own processes get

 @example
 ```ts
 const path = await sessionPathOfAStart({ checkoutFolder: '/repo', searchPath: '/usr/bin:/bin', });
 ```
 */
export async function sessionPathOfAStart({
  checkoutFolder,
  searchPath = env.PATH ?? '',
}: {
  readonly checkoutFolder: string;
  readonly searchPath?: string;
},): Promise<string> {
  return searchPathWithCheckoutFolders({
    checkout: checkoutFolder,
    searchPath,
  },);
}
