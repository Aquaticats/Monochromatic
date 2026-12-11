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

 @param options - the crate's root and the source root's path under `src/`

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
    const path: string = join(
      root,
      entry.name,
    );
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

 @param options - the placements, the rewritten sources and the old folder's name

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
    for (const found of text.matchAll(/(?<![A-Za-z0-9_])crate::([a-z_][a-z0-9_]*)(?:::|;)/gu)) {
      if (found[1] === oldFolder) continue;
      const name: string | undefined = found[1];
      if (name !== undefined) used.get(placement.targetFolder,)
        ?.add(name,);
    }
    for (const found of text.matchAll(/(?<![A-Za-z0-9_])crate::[a-z_][a-z0-9_]*::([a-z_][a-z0-9_]*)(?:::|;)/gu)) {
      const name: string | undefined = found[1];
      if (name !== undefined) used.get(placement.targetFolder,)
        ?.add(name,);
    }
  }
  return used;
}

/**
 Whether a folder's own files use one target folder, read from the rewritten text.

 @param options - the rewritten sources, the folder's path under `src/`, the target folder's name and its path after the
 move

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
  const prefix: string = modulePaths.get(target,) ?? target;
  for (const [path, text] of newSourceText) {
    if (!path.startsWith(`src/${folder}/`,)) continue;
    if (new RegExp(
      `(?<![A-Za-z0-9_])crate::${escapeForRegExp({ text: prefix, },)}(?:::|;)`,
      'u',
    ).test(text,)) return true;
  }
  return false;
}
