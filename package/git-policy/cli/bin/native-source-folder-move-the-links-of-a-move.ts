/**
 The `uses/` links a move renames, writes beside the ones a standing folder keeps, and removes, read from the folders each
 target folder's files use.
 */

import {
  readdir,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  escapeForRegExp,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';

/**
 Every folder under the crate's source root that holds source files, including a group folder's own children.

 @param crateRoot - the crate's root

 @param sourceRoot - the crate's source root under `src/`

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 const folders = await foldersUnder({ crateRoot: '/repo/package/git-policy/cli', sourceRoot: 'native' });
 ```
 */
export async function foldersUnder({
  crateRoot,
  sourceRoot,
}: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
},): Promise<readonly string[]> {
  /**
   The source root's own folder, which every folder below it is read from.
   */
  const root: string = join(
    crateRoot,
    'src',
    sourceRoot,
  );
  /**
   Each folder's path under `src/`.
   */
  const folders: string[] = [];
  for (const entry of await readdir(
    root,
    { withFileTypes: true, },
  )) {
    if (!entry.isDirectory()) continue;
    /**
     One folder of the source root, whose own folders are read too.
     */
    const path: string = join(
      root,
      entry.name,
    );
    /**
     What the folder itself holds, folders and files alike.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each folder's own entries are read before the next folder
    const children = await readdir(
      path,
      { withFileTypes: true, },
    );
    if (children.some(function isRust(child): boolean {
      return child.isFile()
        && child.name
          .endsWith('.rs',);
    },)) folders.push(`${sourceRoot}/${entry.name}`,);
    for (const child of children) {
      if (child.isDirectory()) folders.push(`${sourceRoot}/${entry.name}/${child.name}`,);
    }
  }
  return folders.toSorted();
}

/**
 The names of the entries one folder holds, never read through a link.

 @param folder - the folder to list

 @returns the names of its entries, in code unit order

 @example
 ```ts
 const names = await entryNamesOf({ folder: '/repo/package/git-policy/cli/src/lock/uses' });
 ```
 */
export async function entryNamesOf({ folder, }: {
  readonly folder: string;
},): Promise<readonly string[]> {
  return (await readdir(folder,)).toSorted();
}

/**
 The folders each target folder's moved files use, read from the rewritten text of the crate's sources.

 A use names a folder under `crate::`, with one segment for a folder of the source root and with two when the folder stands
 under a shelf (`crate::<shelf>::<folder>::`), so both shapes are read and the folder's own name is what the graph holds.

 @param placements - every placed file, with the rule that placed it

 @param newSourceText - every source file's text after the move, keyed by the path it stood at

 @param oldFolder - the old folder's own name

 @returns the folders each target folder uses, keyed by the target folder's name

 @example
 ```ts
 const used = foldersUsed({ placements, newSourceText, oldFolder: 'lock' });
 ```
 */
export function foldersUsed({
  placements,
  newSourceText,
  oldFolder,
}: {
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly oldFolder: string;
},): ReadonlyMap<string, ReadonlySet<string>> {
  /**
   The folders each target folder uses.
   */
  const used = new Map<string, Set<string>>();
  for (const placement of placements) used.set(
    placement.targetFolder,
    new Set(),
  );
  for (const placement of placements) {
    /**
     The file's text as the move writes it, whose test files count here: a `uses/` link follows the code a folder holds,
     and the file that makes a test-only use is a file of the folder all the same.
     */
    const text: string = newSourceText.get(`src/${placement.source}`,) ?? '';
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: one `crate::` path's first segment is a whole word with three spellings after it, which no string API reads at every place it stands; input: one rewritten Rust source file's text; backtracking: every class is one character's class and there is no quantifier over a group, so no repetition can nest
    for (const found of text.matchAll(/(?<![A-Za-z0-9_])crate::(?<first>[a-z_][a-z0-9_]*)(?:::|;)/gu)) {
      /**
       The folder the file names after `crate::`.
       */
      const first: string = found.groups
        ?.first
        ?? '';
      if (first === oldFolder) continue;
      if (first !== '') used.get(placement.targetFolder,)
        ?.add(first,);
    }
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: one `crate::` path's second segment is a whole word after a first, which no string API reads at every place it stands; input: one rewritten Rust source file's text; backtracking: every class is one character's class and there is no quantifier over a group, so no repetition can nest
    for (const found of text.matchAll(/(?<![A-Za-z0-9_])crate::[a-z_][a-z0-9_]*::(?<second>[a-z_][a-z0-9_]*)(?:::|;)/gu)) {
      /**
       The nested folder the file names after `crate::`.
       */
      const name = found.groups
        ?.second;
      if (name !== undefined) used.get(placement.targetFolder,)
        ?.add(name,);
    }
  }
  return used;
}

/**
 Whether a folder's own files use one target folder, read from the rewritten text.

 @param newSourceText - every source file's text after the move, keyed by the path it stood at

 @param folder - the folder's own path under `src/`

 @param target - the target folder the line names

 @param modulePaths - the segments each target folder is named by after the move

 @returns whether a file of that folder names the target folder after `crate::`

 @example
 ```ts
 usesFolder({ newSourceText, folder: 'health', target: 'the_lock', folderPaths });
 ```
 */
export function usesFolder({
  newSourceText,
  folder,
  target,
  modulePaths,
}: {
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly folder: string;
  readonly target: string;
  readonly modulePaths: ReadonlyMap<string, string>;
},): boolean {
  /**
   The segment the target folder is named by after the move.
   */
  const prefix: string = modulePaths.get(target,) ?? target;
  for (const [path, text] of newSourceText) {
    if (!path.startsWith(`src/${folder}/`,)) continue;
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the target folder's own segment is a pattern that has to be built from the group record at run time; input: one rewritten Rust source file's text; backtracking: the segment is escaped and both boundaries are one character each, so no repetition can nest
    if (new RegExp(
      `(?<![A-Za-z0-9_])crate::${escapeForRegExp({ text: prefix, },)}(?:::|;)`,
      'u',
    ).test(text,)) return true;
  }
  return false;
}
