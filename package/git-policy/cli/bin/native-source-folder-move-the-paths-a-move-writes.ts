/**
 The paths a move writes: the placement each file takes, the path pairs every line naming the moved folder is rewritten by,
 the folders the move carries away, the folder each target folder has afterwards, and the pair of paths each file stands at
 before and after.

 Every value here is worked out from the placement data and the tree as it stands, and none of it changes the tree.

 @module
 */

import {
  dirname,
  join,
  relative,
} from 'node:path';
import type {
  FilePlacement,
  PlacementAnswer,
  PlacementData,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import type {
  SourceLayout,
} from './native-source-layout.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  NO_FILES_KEPT,
  type TheFilesLeaving,
  theFilesAFolderKeeps,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import {
  declaredPairsOfThePlacedFiles,
} from './native-source-folder-move-the-path-attributes-a-file-declares.ts';
import {
  lastSegment,
  targetFolderPaths,
  withoutLevel,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  carriedFoldersOf,
  rewritePaths,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import {
  nestedFolderRewritesOf,
  theFolderMapsOf,
} from './native-source-folder-move-the-folder-paths-of-a-move.ts';
import {
  modulePathOfFolder,
  sourceFoldersInside,
} from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  reexportsForTheMovedIndexes,
} from './native-source-folder-move-the-reexports-of-the-old-indexes.ts';
import type {
  CarriedFolder,
  MovedPath,
  MoveOptions,
  PathRewrite,
  TargetBlock,
} from './native-source-folder-move-types.ts';

/**
 What a move was handed: its options, the placement answer, each target folder's block, the layout, the group record, the
 planning data, whether the source root's level goes, and the files a move of some files leaves standing.
 */
export type PlanMoveOptions = {
  /**
   The crate's root, the folder's path under `src/`, the data's files and whether the move is a dry run.
   */
  readonly options: MoveOptions;
  /**
   Every file with the rule that placed it, every file nothing places, and each index a split answered.
   */
  readonly answer: PlacementAnswer;
  /**
   Each target folder's block of the target tree's file-by-file page, keyed by the folder.
   */
  readonly blocks: ReadonlyMap<string, TargetBlock>;
  /**
   The crate's source root and its program crate, read from the planning data and the manifest.
   */
  readonly layout: SourceLayout;
  /**
   The group record: the shelf each target folder stands under.
   */
  readonly group: TheGroupOfEachTargetFolder;
  /**
   The planning data and the rows a round decided.
   */
  readonly data: PlacementData;
  /**
   Whether this move also takes the source root's own level.
   */
  readonly levelTake: boolean;
  /**
   The files a move of some files leaves in the folder, or nothing for a whole-folder move.
   */
  readonly leaving?: TheFilesLeaving;
};

/**
 Every path a move writes, worked out before the move reads or writes one file.
 */
export type TheMovePaths = {
  /**
   The crate's source root under `src/`, which every path here stands under.
   */
  readonly sourceRoot: string;
  /**
   Whether this move also takes the source root's own level.
   */
  readonly levelTake: boolean;
  /**
   The group record, whose shelves the crate root's declarations are given to.
   */
  readonly group: TheGroupOfEachTargetFolder;
  /**
   The old folder's name, which is the last segment of its path under `src/`.
   */
  readonly oldFolder: string;
  /**
   The files this move leaves in the folder, or nothing when the whole folder goes.
   */
  readonly leavingFiles?: TheFilesLeaving;
  /**
   Whether this move carries the whole folder away.
   */
  readonly theFolderGoes: boolean;
  /**
   Every placed file, with the target folder's level taken off its path when the level goes.
   */
  readonly placements: readonly FilePlacement[];
  /**
   The paths this move renames, one for each placed file it carries.
   */
  readonly placementMoved: readonly MovedPath[];
  /**
   The path pairs every line naming a moved file or the moved folder is rewritten by, longest old path first.
   */
  readonly paths: readonly PathRewrite[];
  /**
   The rewrites a line naming an item through the old index's re-exports needs.
   */
  readonly reexports: readonly PathRewrite[];
  /**
   Each index the folder's own index was split into, with the target path this move writes it at.
   */
  readonly splitIndexes: readonly SplitIndexPlacement[];
  /**
   Every path this move removes, which is the old index each split replaced.
   */
  readonly removed: readonly string[];
  /**
   Every folder this move carries away, which every file it writes is asked about before the write.
   */
  readonly carried: readonly CarriedFolder[];
  /**
   The source folders standing inside the moved one, which a `crate::` path names instead of the folder itself.
   */
  readonly childFolders: ReadonlySet<string>;
  /**
   The folder-and-module pairs of every name a moved file's `#[path]` line declares.
   */
  readonly declaredPairs: readonly PathRewrite[];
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
 Works out every path a move writes, from the placement data and the tree as it stands.

 @param options - the move's own words

 @param answer - what placing the folder's files answered

 @param layout - the crate's own source layout, read from its manifest

 @param group - the shelf each target folder stands under

 @param levelTake - whether this move also takes the source root's own level

 @param leaving - the files the folder keeps, which a move of some of its files leaves standing

 @returns every path the move renames, rewrites, carries away and removes

 @example
 ```ts
 const paths = await thePathsOfAMove({ options, answer, blocks, layout, group, data, levelTake });
 ```
 */
export async function thePathsOfAMove({
  options,
  answer,
  layout,
  group,
  levelTake,
  leaving,
}: PlanMoveOptions,): Promise<TheMovePaths> {
  /**
   The move's own words, which name the crate's root and the source folder.
   */
  const {
    crateRoot,
    sourceFolder,
  } = options;
  /**
   The crate's source root under `src/`, which every path the move writes stands under.
   */
  const sourceRoot: string = layout.sourceFolder;
  /**
   The old folder's name, which is the last segment of its path under `src/`.
   */
  const oldFolder: string = lastSegment({ path: sourceFolder, },);
  /**
   The files this move leaves in the folder, which is what a move keyed by the file answers and what a whole-folder move
   reads for itself: a folder already standing at one of its own target folders keeps the files whose rows name it there.
   */
  const kept = leaving ?? theFilesAFolderKeeps({
    answer,
    sourceFolder,
  },);
  /**
   The files this move leaves in the folder, and nothing when the whole folder goes.
   */
  const leavingFiles = kept === NO_FILES_KEPT ? undefined : kept;
  /**
   Whether this move carries the whole folder away: the folder a whole-folder move places goes, and the folder a move of
   some of its files leaves keeps standing, its index and its links with it.
   */
  const theFolderGoes: boolean = (leavingFiles === undefined) || leavingFiles.theFolderGoes;
  /**
   Whether this move also takes the source root's own level.

   A file placed under a shelf is no longer a folder of the source root, and the target tree has no folder between
   `src/` and the program's folders, so this move takes the level once: every other entry of the source root's folder
   moves up with it, or the modules the crate root declares would name folders that are not there.
   */
  /**
   The placements as this move writes them, with the source root's level taken off every path when this move takes it.

   A move of some files also holds the files that stay where they stand, each placed at its own path, because a `super::`
   path and a `#[path]` attribute name a sibling whichever of the two the rewrite is written for.
   */
  const everyPlacement: readonly FilePlacement[] = leavingFiles === undefined ? answer.placements : leavingFiles.everyPlacement;
  /**
   The placements as this move writes them, with the source root's level taken off every path when this move takes it.
   */
  const placements: readonly FilePlacement[] = levelTake
    ? everyPlacement.map(function withoutTheLevel(placement): FilePlacement {
      return {
        ...placement,
        target: withoutLevel({
          path: placement.target,
          sourceRoot,
        },),
      };
    },)
    : everyPlacement;
  /**
   The paths this move renames: each placed file a move carries, and, when the level goes, every other entry of the
   source root's folder.
   */
  const placementMoved: readonly MovedPath[] = placements
    .filter(function thisMoveCarries(placement): boolean {
      if (leavingFiles === undefined) return true;
      return leavingFiles.sources
        .includes(placement.source,);
    },)
    .map(function movedPath(placement): MovedPath {
      return {
        from: `src/${placement.source}`,
        to: `src/${placement.target}`,
      };
    },);
  /**
   The path rewrites a line naming a moved file or the moved folder needs, longest old path first.
   */
  const paths: PathRewrite[] = [...rewritePaths({
    placements,
    oldFolder,
    sourceFolder,
    sourceRoot,
    levelTake,
    theFolderGoes,
  },),];
  /**
   The rewrites a line naming an item through the old index's re-exports needs, longest old path first.
   */
  const reexports: readonly PathRewrite[] = await reexportsForTheMovedIndexes({
    crateRoot,
    answer,
    placements,
    ...(leavingFiles === undefined ? {} : { leavingFiles, }),
    oldFolder,
    sourceRoot,
  },);
  /**
   Each index the folder's own index was split into, with the target path this move writes it at.

   A folder this move leaves standing writes no index a split answered: its own index stands where it is, losing the lines
   of the files that leave, and each target folder a leaving file lands in gets its index from the leaving reading.
   */
  const splitIndexes: readonly SplitIndexPlacement[] = !theFolderGoes
    ? []
    : levelTake
      ? answer.splitIndexes
        .map(function withoutTheLevel(split): SplitIndexPlacement {
          return {
            ...split,
            target: withoutLevel({
              path: split.target,
              sourceRoot,
            },),
          };
        },)
      : answer.splitIndexes;
  /**
   Every path this move removes, which is the old index each split replaced.

   A folder this move leaves standing removes none: its own index is rewritten where it stands, never unlinked, so no path
   a split answered is both written and removed.
   */
  const removed: readonly string[] = !theFolderGoes
    ? []
    : answer.removedIndexes
      .map(function underTheCrate(path): string {
        return `src/${path}`;
      },);
  /**
   Every folder this move carries away, which every file it writes is asked about before the write.
   */
  const carried: readonly CarriedFolder[] = carriedFoldersOf({ paths, },);
  /**
   The source folders standing inside the moved one, which a `crate::` path names instead of the folder this move carries:
   a child folder is a folder of its own in the plan's move order, and this move rewrites no part of its path.
   */
  const childFolders: ReadonlySet<string> = await sourceFoldersInside({
    crateRoot,
    folder: sourceFolder,
  },);
  /**
   The folder-and-module pairs of every name a moved file's `#[path]` line declares.
   */
  const declaredPairs: readonly PathRewrite[] = await declaredPairsOfThePlacedFiles({
    crateRoot,
    answer,
    placements,
    sourceRoot,
  },);
  /**
   The path each target folder has after the move, and the folder and module path of each placed file.
   */
  const {
    folderPaths,
    modulePaths,
    folderOf,
    newPathOf,
  } = theFolderMapsOf({
    placements,
    placementMoved,
  },);
  /**
   Every nested folder of the moved folder, named whole, so a brace group that writes the folder's path is rewritten.
   */
  paths.push(...nestedFolderRewritesOf({
    placements,
    sourceFolder,
    sourceRoot,
    standing: paths,
  },));
  /**
   The rewrites above, appended after the folder's own, longest old path first again.
   */
  paths.sort(function longestFirst(
    left,
    right
  ): number {
    return right.from
      .length
      - left.from
        .length;
  },);
  return {
    sourceRoot,
    levelTake,
    group,
    oldFolder,
    ...(leavingFiles === undefined ? {} : { leavingFiles, }),
    theFolderGoes,
    placements,
    placementMoved,
    paths,
    reexports,
    splitIndexes,
    removed,
    carried,
    childFolders,
    declaredPairs,
    folderPaths,
    modulePaths,
    folderOf,
    newPathOf,
  };
}
