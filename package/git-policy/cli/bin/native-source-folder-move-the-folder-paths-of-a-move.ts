/**
 The path each target folder has after a move, the module path a `crate::` line names it by, the target folder of each placed
 file, and the whole path of each folder standing inside the moved one.

 @module
 */

import {
  dirname,
  relative,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import { modulePathOfFolder, } from './native-source-folder-move-the-folders-a-line-names.ts';
import { targetFolderPaths, } from './native-source-folder-move-the-path-of-each-move.ts';
import type {
  MovedPath,
  PathRewrite,
} from './native-source-folder-move-types.ts';

/**
 The maps a move reads a placed file's folders from.
 */
export type TheFolderMaps = {
  /**
   The path each target folder has after the move.
   */
  readonly folderPaths: ReadonlyMap<string, string>;
  /**
   The segments each target folder is named by after the move, which a `crate::` path holds.
   */
  readonly modulePaths: ReadonlyMap<string, string>;
  /**
   The target folder of each placed file, keyed by its path under the crate's root.
   */
  readonly folderOf: ReadonlyMap<string, string>;
  /**
   The old path of each moved file, so its rewritten text is written at its new path.
   */
  readonly newPathOf: ReadonlyMap<string, string>;
};

/**
 The path each target folder has after the move, and the folder and module path of each placed file.

 @param placements - the placements the move writes

 @param placementMoved - the paths the move renames

 @returns the four maps a rewrite and a widening read

 @example
 ```ts
 const { folderPaths, modulePaths, folderOf, newPathOf } = theFolderMapsOf({ placements, placementMoved });
 ```
 */
export function theFolderMapsOf({
  placements,
  placementMoved,
}: {
  readonly placements: readonly FilePlacement[];
  readonly placementMoved: readonly MovedPath[];
},): TheFolderMaps {
  /**
   The path each target folder has after the move, which a line naming a folder is rewritten to.
   */
  const folderPaths: ReadonlyMap<string, string> = targetFolderPaths({ placements, },);
  /**
   The segments each target folder is named by after the move, which a `crate::` path holds and no source root enters.
   */
  const modulePaths: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [
    string,
    string
  ] {
    return [
      placement.targetFolder,
      placement.modulePath,
    ];
  },),);
  /**
   The target folder of each placed file, keyed by its path under the crate's root, which the widening reads a user's
   folder from.
   */
  const folderOf: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [
    string,
    string
  ] {
    return [
      `src/${placement.source}`,
      placement.targetFolder,
    ];
  },),);
  /**
   The old path of each moved file, so its rewritten text is written at its new path.
   */
  const newPathOf: ReadonlyMap<string, string> = new Map(placementMoved.map(function byOldPath(path): [
    string,
    string
  ] {
    return [
      path.from,
      path.to,
    ];
  },),);
  return {
    folderPaths,
    modulePaths,
    folderOf,
    newPathOf,
  };
}

/**
 The whole path of every folder standing inside the moved folder, once for the folder rather than once for each of its
 files.

 A `use` item that names a nested folder's several re-exports in one brace group writes the folder's path and no module of
 it, so the per-module rewrite reaches no such line, and the folder's own path is rewritten to the path of the folder its
 files land in. A folder whose files land in several target folders is named by a page's sentence, and a program's own path
 for it stands as it is.

 @param placements - the placements the move writes

 @param sourceFolder - the folder the move was handed

 @param sourceRoot - the source root the folder stands below

 @param standing - the path pairs the move has already written

 @returns the pairs of each nested folder no earlier pair names, in the order the placements name them

 @example
 ```ts
 paths.push(...nestedFolderRewritesOf({ placements, sourceFolder, sourceRoot, standing: paths }));
 ```
 */
export function nestedFolderRewritesOf({
  placements,
  sourceFolder,
  sourceRoot,
  standing,
}: {
  readonly placements: readonly FilePlacement[];
  readonly sourceFolder: string;
  readonly sourceRoot: string;
  readonly standing: readonly PathRewrite[];
},): readonly PathRewrite[] {
  /**
   Each nested folder's pair, written once per folder in the order the placements name it.
   */
  const written: PathRewrite[] = [];
  /**
   Every folder inside the moved folder, named whole: a `use` item that names a nested folder's several re-exports in one
   brace group writes the folder's path and no module of it, so the per-module rewrite above reaches no such line, and the
   folder's own path is rewritten to the path of the folder its files land in.
   */
  for (const placement of placements) {
    /**
     The nested folder's own path under the moved folder, and empty for a file standing beside the moved folder's index.
     */
    const nested: string = relative(
      sourceFolder,
      dirname(placement.source,),
    );
    if ((nested === '') || nested.startsWith('..',)) continue;
    /**
     The segments a user's path names the nested folder by, before and after the move.
     */
    const stood: string = modulePathOfFolder({
      path: dirname(placement.source,),
      sourceRoot,
    },)
      .split('/',)
      .join('::',);
    /**
     The module path the nested folder's target is named by after the move.
     */
    const goes: string = modulePathOfFolder({
      path: dirname(placement.target,),
      sourceRoot,
    },)
      .split('/',)
      .join('::',);
    /**
     The whole path of the nested folder, once for the folder rather than once for each of its files, and written only
     where no second target folder stands for it: a folder whose files land in several of them is named by a page's
     sentence, and a program's own path for it stands as it is.
     */
    if (standing.some(function namesTheFolder(one): boolean {
      return one.from === `src/${dirname(placement.source,)}/`;
    },) || written.some(function namesTheFolder(one): boolean {
      return one.from === `src/${dirname(placement.source,)}/`;
    },)) continue;
    /**
     Every target folder the nested folder's files land in, once each.
     */
    const targetsOfTheNestedFolder: readonly string[] = [...new Set(placements.filter(function standsInside(one): boolean {
      return dirname(one.source,) === dirname(placement.source,);
    },)
      .map(function folderOf(one): string {
        return dirname(one.target,);
      },),),];
    written.push(
      {
        from: `${stood}::`,
        to: `${goes}::`,
      },
      {
        from: `src/${dirname(placement.source,)}/`,
        to: `src/${dirname(placement.target,)}/`,
        ...(targetsOfTheNestedFolder.length > 1 ? { aListOfEveryTargetFolder: true, } : {}),
      },
    );
  }
  return written;
}
