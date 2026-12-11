/**
 The whole-folder move: one source folder's files, paths, links, lists and indexes, its one commit, and the report a caller
 prints.
 */

import {
  join,
} from 'node:path';
import {
  type PlacementAnswer,
  type PlacementData,
  readPlacementData,
} from './native-source-folder-placement.ts';
import type {
  SourceLayout,
} from './native-source-layout.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  makeTheMove,
} from './native-source-folder-move-making-the-move.ts';
import {
  planMove,
} from './native-source-folder-move-planning-the-move.ts';
import {
  readGroup,
  readPlacementWith,
  readLayout,
} from './native-source-folder-move-reading-the-placement.ts';
import {
  reportedIndexes,
  readTargetBlocks,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import {
  type TheFilesLeaving,
  theFilesAFolderKeeps,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import {
  everyEntryUnder,
} from './native-source-folder-move-the-files-a-move-rewrites.ts';
import {
  wideningOfTheMove,
} from './native-source-folder-move-the-widenings-of-a-move.ts';
import {
  type MovedPath,
  type MoveReport,
  SourceFolderMoveRefusal,
  type MoveOptions,
  type TargetBlock,
  type WritePlan,
} from './native-source-folder-move-types.ts';

/**
 Moves one source folder into the target folders the data names, writes every path that names it, and commits the move.

 @param options - what the move was told to do

 @returns what the move did, for the caller to print

 @throws PlacementDataError when the planning data cannot be read
 
 @throws SourceFolderMoveRefusal when the move refuses, naming the file or the line it refused

 @example
 ```ts
 const report = await moveSourceFolder({ crateRoot, repositoryRoot, sourceFolder, dataPath, decidedPath, targetTreeFilesPath, dryRun: false, message: 'refactor(cli): ...' });
 ```
 */
export async function moveSourceFolder(options: MoveOptions,): Promise<MoveReport> {
  const {
    crateRoot,
    sourceFolder,
    dryRun,
  } = options;
  const layout: SourceLayout = await readLayout({
    crateRoot,
    dataPath: options.dataPath,
    liftsPath: options.liftsPath,
  },);
  const group: TheGroupOfEachTargetFolder = await readGroup({
    crateRoot,
    groupPath: options.groupPath,
  },);
  /**
   The planning data, whose folder table names a child folder a sweep moved before its parent: a `mod` line of the
   parent's index that names one is dropped, and the paragraph of that index is kept on the page of replaced top docs.
   */
  const data: PlacementData = await readPlacementData({ path: options.dataPath, },);
  const answer: PlacementAnswer = await readPlacementWith({
    crateRoot,
    sourceFolder,
    dataPath: options.dataPath,
    decidedPath: options.decidedPath,
    layout,
    group,
  },);
  const blocks: ReadonlyMap<string, TargetBlock> = await readTargetBlocks({
    path: options.targetTreeFilesPath,
  },);
  /**
   Whether this move takes the crate's source root's own level, and how many entries of that folder move with it.
   */
  const levelTake: { readonly entries: number; } | undefined = (layout.sourceFolder !== '')
    && answer.placements
      .some(function underAShelf(placement): boolean {
        return placement.shelf !== undefined;
      },)
    ? {
      entries: (await everyEntryUnder({
        folder: join(
          crateRoot,
          'src',
          layout.sourceFolder,
        ),
      },)).length,
    }
    : undefined;
  if (dryRun) {
    /**
     The files the folder keeps, which a dry run reads the same way the move does: a folder already standing at one of its
     own target folders keeps its own index, so the dry run reports no index removed and none a split writes.
     */
    const keepsStanding: TheFilesLeaving | undefined = theFilesAFolderKeeps({
      answer,
      sourceFolder,
    },);
    return {
      dryRun,
      levelTake,
      nothingToMove: false,
      sourceFolder,
      targetFolders: answer.targetFolders,
      placements: answer.placements,
      refused: answer.refused,
      moved: answer.placements
        .map(function movedPath(placement): MovedPath {
          return {
            from: `src/${placement.source}`,
            to: `src/${placement.target}`,
          };
        },),
      rewritten: [],
      allowList: undefined,
      itemList: undefined,
      index: [],
      reportedTargetFolders: answer.reportedTargetFolders,
      splitIndexes: keepsStanding === undefined
        ? reportedIndexes({ splitIndexes: answer.splitIndexes, },)
        : [],
      removed: keepsStanding === undefined
        ? answer.removedIndexes
          .map(function underTheCrate(path): string {
            return `src/${path}`;
          },)
        : [],
      formatted: [],
      ...(await wideningOfTheMove({
        crateRoot,
        placements: answer.placements,
      },)),
      startCommit: undefined,
      check: undefined,
      commit: undefined,
    };
  }
  if (answer.refused
    .length
    > 0) {
    throw new SourceFolderMoveRefusal(
      answer.refused
        .map(function sentence(refused): string {
          return refused.message;
        },)
        .join('\n',),
    );
  }
  /**
   Whether every file of the folder already stands where its row sends it, which is what a second run over a folder a
   move finished meets: nothing moves, no text changes, and a commit with no change would be refused by Git.
   */
  const nothingToMove: boolean = (answer.placements
    .length
    > 0)
    && answer.placements
      .every(function atTarget(placement): boolean {
        return placement.source === placement.target;
      },);
  if (nothingToMove) {
    return {
      dryRun,
      levelTake: undefined,
      nothingToMove,
      sourceFolder,
      targetFolders: answer.targetFolders,
      placements: answer.placements,
      refused: [],
      moved: answer.placements
        .map(function identity(placement): MovedPath {
          return {
            from: `src/${placement.source}`,
            to: `src/${placement.target}`,
          };
        },),
      rewritten: [],
      allowList: undefined,
      itemList: undefined,
      index: [],
      reportedTargetFolders: [],
      splitIndexes: [],
      removed: [],
      formatted: [],
      widened: [],
      widenedFields: [],
      widening: {
        lines: 0,
        outsideTests: 0,
        fields: 0,
      },
      startCommit: undefined,
      check: undefined,
      commit: undefined,
    };
  }
  if ((options.message === undefined) || (options.message
    .trim()
    === '')) {
    throw new SourceFolderMoveRefusal('A real move owes the commit message the folder\'s commit is made with, and none was given',);
  }
  const plan: WritePlan = await planMove({
    options,
    answer,
    blocks,
    layout,
    group,
    data,
    levelTake: levelTake !== undefined,
  },);
  const made: {
    readonly startCommit: string;
    readonly formatted: readonly string[];
    readonly check: {
      readonly command: string;
      readonly exitCode: number
    } | undefined;
    readonly paths: readonly string[];
    readonly hash: string;
  } = await makeTheMove({
    options,
    plan,
    edition: layout.edition,
  },);
  return {
    dryRun,
    levelTake,
    nothingToMove: false,
    sourceFolder,
    targetFolders: answer.targetFolders,
    placements: answer.placements,
    refused: answer.refused,
    moved: plan.moved,
    rewritten: plan.rewritten,
    allowList: plan.allowList
      ?.report,
    itemList: plan.itemList === undefined
      ? undefined
      : {
        path: plan.itemList
          .path,
        lines: plan.itemList
          .lines,
        renamed: plan.itemList
          .renamed,
      },
    index: plan.index,
    reportedTargetFolders: answer.reportedTargetFolders,
    splitIndexes: reportedIndexes({ splitIndexes: plan.splitIndexes, },),
    removed: plan.removed,
    formatted: made.formatted,
    widened: plan.widened,
    widenedFields: plan.widenedFields,
    widening: plan.widening,
    startCommit: made.startCommit,
    check: made.check,
    commit: {
      message: options.message,
      paths: made.paths,
      hash: made.hash,
    },
  };
}
