/**
 The folders a line of the allow list names, read as module paths, as folders inside the moved one, and as the shelves a group
 folder becomes.
 */

import type {
  Dirent,
} from 'node:fs';
import {
  readdir,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  underSourceRoot,
} from './source-root-paths.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  productionTextOf,
} from './native-source-folder-move-the-files-a-move-rewrites.ts';
import {
  targetsOf,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  escapeForRegExp,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';

/**
 One folder's own entries, read without following a link.

 @param folder - the folder's own path

 @returns each entry the folder holds, and none when the folder stands nowhere

 @throws Error when the folder is there and cannot be read

 @example
 ```ts
 await entriesOf({ folder: '/repo/package/git-policy/cli/src' });
 ```
 */
async function entriesOf({ folder, }: {
  readonly folder: string;
},): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      folder,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    /**
     A folder that stands nowhere answers nothing, which is what a move of a folder an earlier move took away reads.
     */
    if (Error.isError(error) && ('code' in error)
      && (error.code === 'ENOENT')) return [];
    throw error;
  }
}

/**
 A folder's path with the source root's own level taken off it, which is how a `crate::` path names it.

 @param path - the folder's path under `src/`

 @param sourceRoot - the source root's path under `src/`

 @returns the folder's path as a module path writes it

 @example
 ```ts
 modulePathOfFolder({ path: 'native/invocation', sourceRoot: 'native' }); // 'invocation'
 modulePathOfFolder({ path: 'invocation', sourceRoot: '' }); // 'invocation'
 ```
 */
export function modulePathOfFolder({
  path,
  sourceRoot,
}: {
  readonly path: string;
  readonly sourceRoot: string;
},): string {
  if (sourceRoot === '') return path;
  /**
   The source root's own path, which a folder under it carries in front of its module path.
   */
  const prefix: string = `${sourceRoot}/`;
  return path.startsWith(prefix,) ? path.slice(prefix.length,) : path;
}

/**
 Whether a folder holds a child folder of one name, in the tree the move meets or the tree it writes.

 A path whose next segment names a folder inside names that folder, not the folder above it. A target folder the move
 writes does not stand on disk while the move is planned, so the target folders' own paths are asked beside the tree.

 @param folder - the folder's path under `src/`

 @param name - the one name asked for


 @param folderPaths - the path each target folder has after the move

 @returns whether a folder of that name stands inside the folder, now or after the move

 @example
 ```ts
 isFolderInside({ folder: 'invocation', name: 'typed_network_command_relay', crateRoot, folderPaths }); // true
 ```
 */
function isFolderInside({
  folder,
  name,
  sourcePaths,
  folderPaths,
}: {
  readonly folder: string;
  readonly name: string;
  readonly sourcePaths: readonly string[];
  readonly folderPaths: ReadonlyMap<string, string>;
},): boolean {
  /**
   The folder the name spells under the folder, which a crate path reaches only where a source file of it stands.
   */
  const below: string = `src/${folder}/${name}/`;
  if (sourcePaths.some(function standsBelow(path): boolean {
    return path.startsWith(below,);
  },)) return true;
  /**
   The path the name stands at under the folder, which a target folder the move writes may give it.
   */
  const afterTheMove: string = `${folder}/${name}`;
  return [...folderPaths.values(),].some(function targetThere(path): boolean {
    return path === afterTheMove;
  },);
}

/**
 The names of the source folders that stand directly inside one folder, which a move of that folder carries no part of.

 A folder's own `uses/` folder holds links and no source, so it names no module and is no folder inside. A folder that
 stands nowhere answers no name, which is what a move of a folder an earlier move already took away reads.

 
 @param folder - the folder's path under `src/`

 @returns the name of each folder standing directly inside the folder

 @example
 ```ts
 const children = await sourceFoldersInside({ crateRoot, folder: 'invocation' }); // Set { 'typed_network_command_relay' }
 ```
 */
export async function sourceFoldersInside({
  crateRoot,
  folder,
}: {
  readonly crateRoot: string;
  readonly folder: string;
},): Promise<ReadonlySet<string>> {
  /**
   The name of each folder standing directly inside the folder.
   */
  const names = new Set<string>();
  /**
   The folder itself, which a move reads before its first rename.
   */
  const below: string = join(
    crateRoot,
    'src',
    folder,
  );
  /**
   The folder's own entries, and none when it stands nowhere.
   */
  const entries = await entriesOf({ folder: below, },);
  for (const entry of entries) {
    if ((!entry.isDirectory()) || (entry.name === 'uses')) continue;
    names.add(entry.name,);
  }
  return names;
}

/**
 Every group folder the target tree holds, each as a path under `src/`.

 A group is a folder whose index is a `mod.rs` and that holds a source folder. The target tree's shelves of more than one
 folder are groups, and a lifted library's own folder holds the library's target folders, so it is one too. A folded
 library's folder stands under a shelf that is already a group.

 @param group - the group record

 @param sourceRoot - the source root the crate's sources stand below

 @param levelTake - whether the move takes the source root's level

 @returns each group folder's path under `src/`

 @example
 ```ts
 groupPathsOf({ group, sourceRoot: '' }); // ['the_background_commit_helper', ...]
 ```
 */
export function groupPathsOf({
  group,
  sourceRoot,
  levelTake,
}: {
  readonly group: TheGroupOfEachTargetFolder;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
},): readonly string[] {
  /**
   Each group folder's path under `src/`.
   */
  const paths: string[] = [];
  /**
   The path one shelf or library folder stands at beside the target folders the move writes, which a level take lifts
   with every other entry of the source root.

   @param name - the shelf or library folder's own name

   @returns the folder's path under `src/` after the move
   */
  function pathOf(name: string): string {
    return levelTake ? name : underSourceRoot({
      sourceFolder: sourceRoot,
      path: name,
    },);
  }
  for (const [name, shelf] of group.shelves) {
    if (shelf.kind === 'group') paths.push(pathOf(name,),);
  }
  for (const library of group.libraries
    .values()) {
    if (library.holds_target_folders && (library.stands === 'lifted')) paths.push(pathOf(library.spelled_as,),);
  }
  return paths;
}

/**
 The entry a folder belongs to: the outermost group above it, or the folder itself outside every group.

 @param path - the folder's path under `src/`

 @param groups - every group folder's path under `src/`

 @returns the entry's path under `src/`

 @example
 ```ts
 entryOf({ path: 'reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save', groups }); // 'reading_what_a_commit_would_save'
 ```
 */
export function entryOf({
  path,
  groups,
}: {
  readonly path: string;
  readonly groups: readonly string[];
},): string {
  /**
   The groups the folder stands in or is, the outermost first.
   */
  const above: readonly string[] = groups.filter(function holds(group): boolean {
    return (path === group) || path.startsWith(`${group}/`,);
  },)
    .toSorted(function shortestFirst(
      left,
      right
    ): number {
      return left.split('/',)
        .length
        - right.split('/',)
          .length;
    },);
  return above[0] ?? path;
}

/**
 Whether one text names a folder: the folder's own module, or a module file that stands directly in it.

 The linter reads a use of a module whose file stands in a folder as a use of that folder, and a use of a folder inside it
 as a use of that folder. So a path whose next segment names a folder is no use of the folder above it.

 @param text - the file's own text

 @param folder - the folder's path under `src/`

 @param sourceRoot - the source root the crate's sources stand below

 @param sourcePaths - every source file's path under the crate's root, which is how a folder inside the folder is read

 @param folderPaths - the path each target folder has after the move

 @returns whether the text names the folder

 @example
 ```ts
 textNamesFolder({ text: 'use crate::invocation::action::Action;', folder: 'invocation', sourcePaths: ['src/invocation/action.rs'] }); // true
 textNamesFolder({ text: 'use crate::invocation::typed_network_command_relay::Relay;', folder: 'invocation', sourcePaths: ['src/invocation/typed_network_command_relay/relay.rs'] }); // false
 ```
 */
export function textNamesFolder({
  text,
  folder,
  sourceRoot,
  sourcePaths,
  folderPaths = new Map(),
}: {
  readonly text: string;
  readonly folder: string;
  readonly sourceRoot: string;
  readonly sourcePaths: readonly string[];
  readonly folderPaths?: ReadonlyMap<string, string>;
},): boolean {
  if (folder === '') return false;
  /**
   The folder's path as a `crate::` path writes it: the source root's own level is no part of a module path.
   */
  const prefix: string = `crate::${modulePathOfFolder({
    path: folder,
    sourceRoot,
  },)
    .split('/',)
    .join('::',)}`;
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the folder's own module path is read from the caller, so the pattern is built at run time, and only a lookahead spells where the path ends; input: one file's text; backtracking: one escaped literal and a fixed-width lookahead, so no repetition can nest
  if (new RegExp(
    `${escapeForRegExp({ text: prefix, },)}(?![A-Za-z0-9_:])`,
    'u',
  ).test(text,)) return true;
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the folder's own module path is read from the caller, so the pattern is built at run time, and one segment below it is what the reading keeps; input: one file's text; backtracking: one escaped literal and one bounded name class, so no repetition can nest
  for (const found of text.matchAll(new RegExp(
    `${escapeForRegExp({ text: `${prefix}::`, },)}(?<name>[A-Za-z_][A-Za-z0-9_]*)`,
    'gu',
  ))) {
    /**
     The path segment that stands under the folder here.
     */
    const name = found.groups
      ?.name;
    if (name === undefined) continue;
    if (isFolderInside({
      folder,
      name,
      sourcePaths,
      folderPaths,
    },)) continue;
    return true;
  }
  return false;
}

/**
 Whether one target folder's moved files use a folder, read from the text they take there.

 @param placements - the files the move places

 @param newSourceText - every source file's text after the move

 @param target - the target folder asked about

 @param folder - the folder's path under `src/`

 @param folderPaths - the path each target folder has after the move

 @param sourceRoot - the source root the crate's sources stand below

 @returns whether a file of the target folder names the folder

 @example
 ```ts
 targetUsesFolder({ placements, newSourceText, target: 'the_lock', folder: 'health/doctor_zfs_route', folderPaths });
 ```
 */
export function targetUsesFolder({
  placements,
  newSourceText,
  target,
  folder,
  folderPaths,
  sourceRoot,
}: {
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly target: string;
  readonly folder: string;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly sourceRoot: string;
},): boolean {
  for (const placement of placements) {
    if (placement.targetFolder !== target) continue;
    /**
     The placement's own path as the tree holds it, which decides whether the file is one only tests compile.
     */
    const standing: string = `src/${placement.source}`;
    if (textNamesFolder({
      text: productionTextOf({
        text: newSourceText.get(standing,) ?? '',
        path: standing,
      },),
      folder,
      sourceRoot,
      sourcePaths: [...newSourceText.keys(),],
      folderPaths,
    },)) return true;
  }
  return false;
}

/**
 The shelves one move's target folders stand under, each once, which is what a group folder the move carries away
 becomes.

 @param placements - the files the move places

 @param folderPaths - the path each target folder has after the move

 @returns each shelf's path under `src/`, in code unit order

 @example
 ```ts
 shelvesOfTheMove({ placements, folderPaths }); // ['a_group_of_two_folders']
 ```
 */
export function shelvesOfTheMove({
  placements,
  folderPaths,
}: {
  readonly placements: readonly FilePlacement[];
  readonly folderPaths: ReadonlyMap<string, string>;
},): readonly string[] {
  /**
   The folder each target folder stands in, which is the shelf, or no shelf when it stands directly under `src/`.
   */
  const shelves: ReadonlySet<string> = new Set(targetsOf({ placements, },)
    .map(function shelfOf(target): string {
      return dirname(folderPaths.get(target,) ?? target,);
    },),);
  return [...shelves,].filter(function isAShelf(path): boolean {
    return (path !== '.') && (path !== '');
  },)
    .toSorted();
}
