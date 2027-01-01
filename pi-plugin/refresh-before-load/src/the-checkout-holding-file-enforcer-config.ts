/**
 Finds the checkout a session opened in: the nearest folder holding both `.git` and `file-enforcer.config.jsonc`.

 The walk stops at the first `.git` it meets: a repository that holds no config is not a checkout this hook serves, and
 climbing out of it would pick up an enclosing repository's config. That stop is what keeps a session inside a linked
 worktree in that worktree, because a linked worktree's own `.git` is a file in its root.

 @module
 */

import {
  lstat,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region Constants

/**
 Name of the config file whose folder is the root `file-enforcer` works in.
 */
export const FILE_ENFORCER_CONFIG_FILE_NAME = 'file-enforcer.config.jsonc';

//endregion Constants

//region Types

/**
 Where a start folder's checkout is, as the walk found it.
 */
export type CheckoutLookup =
  | {
    /**
     A checkout of a repository holding the config file.
     */
    readonly kind: 'checkout';

    /**
     Its root, the folder holding both `.git` and the config.
     */
    readonly root: string;
  }
    | {
    /**
     No checkout of a repository holding the config file, which is silent.
     */
      readonly kind: 'none';
    }
    | {
    /**
     A path on the way could not be examined, which is not the same as one that is absent.
     */
      readonly kind: 'unreadable';

    /**
     What could not be examined, in one plain sentence.
     */
      readonly problem: string;
    };

/**
 Whether one path is there, or an operating system error kept the look from answering.
 */
type PathPresence =
  | { readonly kind: 'present'; }
    | { readonly kind: 'absent'; }
    | {
      readonly kind: 'unreadable';
      readonly problem: string;
    };

//endregion Types

/**
 Tells whether a failed filesystem call found nothing there.

 @param error - the value the call rejected with

 @returns true only for the operating system's own "no such file or directory" or a non-folder path component

 @example
 ```ts
 isAbsentPath(Object.assign(new Error('missing'), { code: 'ENOENT' })); // true
 ```
 */
function isAbsentPath(error: unknown,): boolean {
  if ((typeof error) !== 'object')
    return false;
  if (error === null)
    return false;
  if (!('code' in error))
    return false;
  return (error.code === 'ENOENT') || (error.code === 'ENOTDIR');
}

/**
 Says what a failed filesystem call reported, without assuming its shape.

 @param error - the value the call rejected with

 @returns its message, or the value as text

 @example
 ```ts
 problemText(new Error('permission denied')); // 'permission denied'
 ```
 */
/**
 Looks at one path without following it, telling "not there" from "could not look".

 @param path - the absolute path to examine

 @returns whether the path is there, absent, or could not be examined

 @example
 ```ts
 await presenceOf('/repo/.git');
 ```
 */
async function presenceOf(path: string,): Promise<PathPresence> {
  try {
    await lstat(path,);
    return { kind: 'present', };
  }
  catch (error) {
    if (isAbsentPath(error,))
      return { kind: 'absent', };
    return {
      kind: 'unreadable',
      problem: caughtValueText(error,),
    };
  }
}

/**
 Walks up from one folder until it finds a checkout or the filesystem root.

 @param folder - the folder to examine first

 @returns the checkout root, or that there is none, or what could not be examined

 @example
 ```ts
 await checkoutAtOrAbove({ folder: '/repo/package/a-package' });
 ```
 */
async function checkoutAtOrAbove({ folder, }: { readonly folder: string; },): Promise<CheckoutLookup> {
  /**
   Whether this candidate root holds a Git marker.
   */
  const git = await presenceOf(join(
    folder,
    '.git',
  ),);
  if (git.kind === 'unreadable') {
    return {
      kind: 'unreadable',
      problem: `cannot examine ${join(
        folder,
        '.git',
      )}: ${git.problem}`,
    };
  }
  if (git.kind === 'present') {
    /**
     Whether this candidate root also holds the file enforcer config.
     */
    const config = await presenceOf(join(
      folder,
      FILE_ENFORCER_CONFIG_FILE_NAME,
    ),);
    if (config.kind === 'unreadable') {
      return {
        kind: 'unreadable',
        problem: `cannot examine ${join(
          folder,
          FILE_ENFORCER_CONFIG_FILE_NAME,
        )}: ${config.problem}`,
      };
    }
    if (config.kind === 'present') {
      return {
        kind: 'checkout',
        root: folder,
      };
    }
    return { kind: 'none', };
  }
  /**
   The next folder up, which equals this one at the filesystem root.
   */
  const parent = dirname(folder,);
  if (parent === folder)
    return { kind: 'none', };
  return await checkoutAtOrAbove({ folder: parent, },);
}

/**
 Walks up from a folder to the checkout whose root holds both `.git` and `file-enforcer.config.jsonc`.

 @param start - the folder the session opened in

 @returns the checkout root, or that there is none, or what could not be examined

 @example
 ```ts
 await checkoutOf({ start: '/repo/package' }); // { kind: 'checkout', root: '/repo' }
 ```
 */
export async function checkoutOf({ start, }: { readonly start: string; },): Promise<CheckoutLookup> {
  return await checkoutAtOrAbove({ folder: resolve(start,), },);
}
