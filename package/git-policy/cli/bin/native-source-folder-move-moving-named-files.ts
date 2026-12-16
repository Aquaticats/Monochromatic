/**
 The move of some of a folder's files, which leaves the folder standing with its own index and its own links.
 */

import {
  type PlacementAnswer,
  type PlacementData,
  readEveryDecidedRow,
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
  readLayout,
} from './native-source-folder-move-reading-the-placement.ts';
import {
  readTargetBlocks,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import type {
  TheFilesLeaving,
  FilesLeavingAnswer,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import {
  filesLeavingWith,
} from './native-source-folder-move-the-files-a-folder-leaves.ts';
import {
  wideningOfTheMove,
} from './native-source-folder-move-the-widenings-of-a-move.ts';
import {
  type MovedPath,
  type MoveReport,
  SourceFolderMoveRefusalError,
  type MoveOptions,
  type TargetBlock,
  type WritePlan,
} from './native-source-folder-move-types.ts';

/**
 Moves the files one folder leaves into the folders their rows name now, and makes the move's one commit.

 A row of the placement data changes after a folder's move, and a folder-keyed move cannot carry it: the folder the file
 stood in is gone, or the target folder the row names is one no move has made. This move is keyed by the file: it reads the
 file's row where the file stands, moves it and the sidecars that follow it to the row's folder, rewrites every path that
 names the module, writes the index of the folder it leaves and the index of the folder it lands in, and makes the
 folder's links, the two allow lists and the item rows follow. A file that already stands where its row names moves
 nothing, and the move says so.

 @param options - the move's options, with the files to take out of its source folder, or nothing to take every file whose
 row sends it elsewhere

 @returns what the move did, in the shape a folder's move reports

 @throws PlacementDataError when the planning data or the folder cannot be read
 
 @throws SourceFolderMoveRefusalError when a file that leaves is placed nowhere, when a target folder no record gives a sentence
 for is made, or when the move stops before its commit

 @example
 ```ts
 const report = await moveSourceFiles({ ...options, files: ['native/lock/index_lock.rs'] });
 ```
 */
export async function moveSourceFiles(options: MoveOptions,): Promise<MoveReport> {
  /**
   The move's own words, which every step below reads.
   */
  const {
    crateRoot,
    sourceFolder,
    dryRun,
  } = options;
  /**
   The crate's own source layout, read from its manifest and the libraries file.
   */
  const layout: SourceLayout = await readLayout({
    crateRoot,
    dataPath: options.dataPath,
    ...(options.liftsPath === undefined ? {} : { liftsPath: options.liftsPath, }),
  },);
  /**
   The shelf each target folder stands under, read from the group record.
   */
  const group: TheGroupOfEachTargetFolder = await readGroup({
    crateRoot,
    ...(options.groupPath === undefined ? {} : { groupPath: options.groupPath, }),
  },);
  /**
   The planning data, which places the files this move leaves and whose folder table names a child folder that already
   stands at its own target.
   */
  const data: PlacementData = await readPlacementData({ path: options.dataPath, },);
  /**
   What placing the files that leave answered, and the files the folder keeps beside them.
   */
  const read: FilesLeavingAnswer = await filesLeavingWith({
    crateRoot,
    folder: sourceFolder,
    ...(options.files === undefined ? {} : { files: options.files, }),
    layout,
    group,
    data,
    decided: await readEveryDecidedRow({ path: options.decidedPath, },),
  },);
  /**
   What the placement data says the files that leave become.
   */
  const answer: PlacementAnswer = read.answer;
  /**
   The files the folder keeps, which a move of some of its files leaves standing.
   */
  const leaving: TheFilesLeaving = read.leaving;
  /**
   Whether no file leaves the folder, which is a move that writes nothing.
   */
  const nothingToMove: boolean = answer.placements
    .length
    === 0;
  if (dryRun) {
    return {
      dryRun,
      nothingToMove,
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
      index: [],
      reportedTargetFolders: answer.reportedTargetFolders,
      splitIndexes: [],
      removed: [],
      formatted: [],
      ...(await wideningOfTheMove({
        crateRoot,
        placements: leaving.everyPlacement,
        movedSources: new Set(leaving.sources,),
      },)),
    };
  }
  if (answer.refused
    .length
    > 0) {
    throw new SourceFolderMoveRefusalError(
      answer.refused
        .map(function sentence(refused): string {
          return refused.message;
        },)
        .join('\n',),
    );
  }
  if (nothingToMove) {
    return {
      dryRun,
      nothingToMove,
      sourceFolder,
      targetFolders: answer.targetFolders,
      placements: [],
      refused: [],
      moved: [],
      rewritten: [],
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
    };
  }
  if ((options.message === undefined) || (options.message
    .trim()
    === '')) {
    throw new SourceFolderMoveRefusalError('A real move owes the commit message the move is made with, and none was given',);
  }
  /**
   Every target folder's block, keyed by the folder's path under `src/`.
   */
  const blocks: ReadonlyMap<string, TargetBlock> = await readTargetBlocks({
    path: options.targetTreeFilesPath,
  },);
  /**
   Everything this move writes, worked out before anything on disk changes.
   */
  const plan: WritePlan = await planMove({
    options,
    answer,
    blocks,
    layout,
    group,
    data,
    levelTake: false,
    leaving,
  },);
  /**
   What writing the plan and making its commit answered.
   */
  const made: {
    readonly startCommit: string;
    readonly formatted: readonly string[];
    readonly check?: {
      readonly command: string;
      readonly exitCode: number
    };
    readonly paths: readonly string[];
    readonly hash: string;
  } = await makeTheMove({
    options,
    plan,
    edition: layout.edition,
  },);
  return {
    dryRun,
    nothingToMove: false,
    sourceFolder,
    targetFolders: answer.targetFolders,
    placements: answer.placements,
    refused: answer.refused,
    moved: plan.moved,
    rewritten: plan.rewritten,
    ...(plan.allowList === undefined
      ? {}
      : {
        allowList: plan.allowList
          .report,
      }),
    ...(plan.itemList === undefined
      ? {}
      : {
        itemList: {
          path: plan.itemList
            .path,
          lines: plan.itemList
            .lines,
          renamed: plan.itemList
            .renamed,
        },
      }),
    index: plan.index,
    reportedTargetFolders: answer.reportedTargetFolders,
    splitIndexes: [],
    removed: plan.removed,
    formatted: made.formatted,
    widened: plan.widened,
    widenedFields: plan.widenedFields,
    widening: plan.widening,
    startCommit: made.startCommit,
    ...(made.check === undefined ? {} : { check: made.check, }),
    commit: {
      message: options.message,
      paths: made.paths,
      hash: made.hash,
    },
  };
}
