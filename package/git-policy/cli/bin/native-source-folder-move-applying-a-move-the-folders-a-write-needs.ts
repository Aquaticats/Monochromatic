/**
 The folders one written path needs, and whether anything stands at one of them.

 The step that writes the plan asks this before a write: `foldersToMake` names every folder the write creates, shallowest
 first, so a stop knows which of them it made, and `isThere` answers whether a path already holds something.

 The siblings of `native-source-folder-move-applying-a-move.ts` stand in dependency order: this file first, which reads the
 disk alone, then the surface, which writes the plan with it.
 */

import {
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { isMissingPathError, } from './native-gate-paths.ts';

/**
 The folders one written path needs, from the shallowest that does not exist down to its own folder, each under the
 crate's root.

 @param crateRoot - the crate's root, which every folder the write creates stands under

 @param path - the path the move writes, relative to the crate's root

 @returns each folder the write creates, shallowest first

 @example
 ```ts
 await foldersToMake({ crateRoot, path: 'src/native/the_lock/uses/testing' });
 ```
 */
export async function foldersToMake({
  crateRoot,
  path
}: {
  readonly crateRoot: string;
  readonly path: string;
},): Promise<readonly string[]> {
  /**
   The folders the write creates, shallowest first.
   */
  const made: string[] = [];
  /**
   The path's own folder, and each folder above it down to the crate's root.
   */
  const above: string[] = [];
  for (let folder = dirname(path,); (folder !== '.') && (folder !== '/'); folder = dirname(folder,)) above.push(folder,);
  for (const folder of above.toReversed())
    // oxlint-disable-next-line eslint/no-await-in-loop -- one folder is looked at before the next
    if (!await isThere({ path: join(
      crateRoot,
      folder,
    ), },)) made.push(folder,);
  return made;
}

/**
 Tells whether anything stands at a path.

 @param path - the path to look at

 @returns true when a file, a folder or a link stands there

 @throws the kernel's own failure when the path cannot be looked at for a reason other than standing nowhere

 @example
 ```ts
 await isThere({ path: '/repo/package/git-policy/cli/src' });
 ```
 */
export async function isThere({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (caught) {
    if (isMissingPathError({ error: caught, },)) return false;
    throw caught;
  }
}

/**
 Tells whether a caught value is the kernel answering with one of the codes a step reads as an answer rather than a fault.

 @param caught - the caught value

 @param codes - the codes that are answers

 @returns true when the value carries one of the codes

 @example
 ```ts
 answersWithOneOf({
  caught,
  codes: ['EINVAL', 'ENOENT'],
});
 ```
 */
export function answersWithOneOf({
  caught,
  codes,
}: {
  readonly caught: unknown;
  readonly codes: readonly string[];
},): boolean {
  /**
   The code the kernel answered with, when the value carries one.
   */
  const code: unknown = ((typeof caught) === 'object') && (caught !== null)
    ? Reflect.get(
      caught,
      'code',
    )
    : undefined;
  return ((typeof code) === 'string') && codes.includes(code,);
}
