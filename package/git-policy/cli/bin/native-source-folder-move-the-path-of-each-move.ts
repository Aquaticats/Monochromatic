/**
 The paths a move writes: the source root's level when it goes, the folder a link lands in, and each target folder's path and
 module path.
 */

import {
  dirname,
  join,
  relative,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';

/**
 The target one renamed link holds after the move, written relative to the folder the link now stands in.

 A link's target is a folder. A link that points at the folder this move splits takes the target folder its own new name
 spells, which is the only place that folder's path is written; every other link's target is another folder, which keeps
 its path with the source root's own level taken off it.

 @param oldTarget - the path the link pointed at

 @param newLink - the link's path after the move

 @param crateRoot - the crate's root

 @param sourceFolder - the moved folder's path under `src/`

 @param sourceRoot - the source root the move may take the level of

 @param levelTake - whether this move takes the source root's level

 @param folderPaths - the path each target folder has after the move

 @returns the target the link holds after the move, relative to the folder the link stands in

 @example
 ```ts
 linkTargetAfterTheMove({ oldTarget: '/repo/package/git-policy/cli/src/native/invocation', newLink: '/repo/package/git-policy/cli/src/a_group/the_lock/uses/invocation', crateRoot, sourceFolder: 'invocation', sourceRoot: 'native', levelTake: true });
 ```
 */
export function linkTargetAfterTheMove({
  oldTarget,
  newLink,
  crateRoot,
  sourceFolder,
  sourceRoot,
  levelTake,
  folderPaths
}: {
  readonly oldTarget: string;
  readonly newLink: string;
  readonly crateRoot: string;
  readonly sourceFolder: string;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
  readonly folderPaths: ReadonlyMap<string, string>;
}): string {
  /**
   The folder the link pointed at, as a path under the crate's root.
   */
  const underTheCrate: string = relative(
    crateRoot,
    oldTarget,
  );
  /**
   The moved folder's own path under the crate's root, which a link to it names.
   */
  const movedFolder: string = `src/${sourceFolder}`;
  /**
   Whether the link pointed at the folder this move splits, or at something inside it.
   */
  const insideTheMove: boolean = (underTheCrate === movedFolder) || underTheCrate.startsWith(`${movedFolder}/`,);
  /**
   The target folder the link's own new name spells, which is the name of the folder the link now points at.
   */
  const spelled: string = lastSegment({ path: relative(
    crateRoot,
    newLink,
  ), },);
  /**
   The folder the link points at after the move: the folder its own new name spells, and otherwise the same folder with
   the source root's level taken off it, as an absolute path.
   */
  const folder: string = insideTheMove
    ? join(
      crateRoot,
      'src',
      folderPaths.get(spelled,) ?? spelled,
    )
    : join(
      crateRoot,
      levelTake ? withoutLevel({
        path: underTheCrate,
        sourceRoot,
      },) : underTheCrate,
    );
  return relative(
    dirname(newLink,),
    folder,
  );
}

/**
 One path under `src/` with the source root's level taken off it.

 @param path - the path as a line of the allow list, or as the crate's own reading spells it

 @param sourceRoot - the source root the move takes

 @returns the path with the source root's folder removed from its front

 @example
 ```ts
 withoutLevel({ path: 'native/a_group/a_folder/x.rs', sourceRoot: 'native' }); // 'a_group/a_folder/x.rs'
 ```
 */
export function withoutLevel({
  path,
  sourceRoot,
}: {
  readonly path: string;
  readonly sourceRoot: string;
},): string {
  /**
   The path of a file the crate's own reading names, which carries the crate's `src/` in front of the source root.
   */
  const underSrc: string = `src/${sourceRoot}/`;
  if (path.startsWith(underSrc,)) return `src/${path.slice(underSrc.length,)}`;
  /**
   The source root's own folder, which a path under `src/` begins with when the move takes its level.
   */
  const prefix: string = `${sourceRoot}/`;
  return path.startsWith(prefix,) ? path.slice(prefix.length,) : path;
}

/**
 One folder's path under `src/` after the move, as a line of the allow list writes it.

 Only the source root's own level moves beside the moved folder, so every other folder keeps its path with that one level
 taken off. A line whose two ends land in one folder tolerates nothing, because the folder rule reads a use inside one
 folder as no folder dependency at all (`layout_folder_uses.rs`, `group_by_folder`).

 @param path - the path the line writes

 @param levelTake - whether this move takes the source root's level

 @param sourceRoot - the source root the move takes the level of

 @returns the folder's path after the move, under `src/`

 @example
 ```ts
 folderAfterTheMove({ path: 'src/native/reader_folder', levelTake: true, sourceRoot: 'native' }); // 'src/reader_folder'
 ```
 */
export function folderAfterTheMove({
  path,
  levelTake,
  sourceRoot,
}: {
  readonly path: string;
  readonly levelTake: boolean;
  readonly sourceRoot: string;
},): string {
  /**
   The path with the crate's `src/` always in front of it, which a line of the list writes.
   */
  const underSrc: string = path.startsWith('src/',) ? path : `src/${path}`;
  return levelTake ? withoutLevel({
    path: underSrc,
    sourceRoot,
  },) : underSrc;
}

/**
 The path of each target folder under `src/` after the move, read from where its files land.

 @param placements - the placements the move writes

 @returns each target folder's path under `src/`

 @example
 ```ts
 targetFolderPaths({ placements }); // Map { 'the_lock' => 'a_group/the_lock' }
 ```
 */
export function targetFolderPaths({ placements, }: {
  readonly placements: readonly FilePlacement[];
},): ReadonlyMap<string, string> {
  /**
   Each target folder's own path, the folder in front of the file name.
   */
  const paths = new Map<string, string>();
  for (const placement of placements)
    paths.set(
      placement.targetFolder,
      dirname(placement.target,),
    );
  return paths;
}

/**
 Every target folder the move writes, each once, in code unit order.

 @param placements - the placements the move writes

 @returns each target folder's name

 @example
 ```ts
 targetsOf({ placements }); // ['the_lock']
 ```
 */
export function targetsOf({ placements, }: {
  readonly placements: readonly FilePlacement[];
},): readonly string[] {
  return [...new Set(placements.map(function targetOf(placement): string {
    return placement.targetFolder;
  },),),].toSorted();
}

/**
 The module path a target folder's items are named by: its own segments under `src/`, joined by `::`.

 @param path - the target folder's own path under `src/`, as `folderPaths` reads it

 @returns the segments a `crate::` path names the folder by

 @example
 ```ts
 modulePrefixOf({ path: 'a_group/the_lock' }); // 'a_group::the_lock'
 modulePrefixOf({ path: 'the_lock' }); // 'the_lock'
 ```
 */
export function modulePrefixOf({ path, }: {
  readonly path: string;
},): string {
  return path.split('/',)
    .join('::',);
}

/**
 The last segment of a path.

 @param path - a path with at least one segment

 @returns everything after the last slash

 @example
 ```ts
 lastSegment({ path: 'lock' }); // 'lock'
 ```
 */
export function lastSegment({ path, }: {
  readonly path: string;
},): string {
  return path.slice(path.lastIndexOf('/',) + 1,);
}
