/**
 The walk over the folders of one every-folder run: one folder at a time, in the order the plan gives, each move whole or
 undone, ending at the first refusal or failed check.

 One folder's move is whole or undone (`bin/native-source-folder-move.ts`): it refuses before its first write when a path
 it will write holds an uncommitted change, it puts every path it wrote back to the commit it started from when it stops,
 and it makes the folder's one commit. So the walk ends at the first folder that refuses, having moved and committed
 nothing after it, and leaves every folder it had finished committed and every folder it had not started untouched.

 Before each folder it reads the tree through `refuseDirtyTree`, which refuses a source root or allow list that holds a
 path differing from `HEAD` or standing untracked and prints the commands that put the tree back: a kill between a
 move's renames and its commit leaves a folder a later run would read as finished.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { join, } from 'node:path';

import {
  type MoveOptions,
  type MoveReport,
  type SourceLayout,
  moveSourceFolder,
  readPlacement,
  refuseDirtyTree,
} from './native-source-folder-move.ts';
import type { PlacementAnswer, } from './native-source-folder-placement.ts';
import type { TheWordsThisCommandReads, } from './native-move-every-source-folder-the-words-a-run-reads.ts';
import { alreadyAtItsTarget, } from './native-move-every-source-folder-the-folders-the-data-places.ts';
import { standsAt, } from './native-move-every-source-folder-what-stands-at-one-path.ts';
import { refusalOf, } from './native-move-every-source-folder-a-refusal-this-walk-records.ts';
import type {
  AFolderAtItsTarget,
  AttemptedFolder,
  TheStop,
} from './native-move-every-source-folder-printing-the-sweep.ts';

/**
 What one folder's attempt answered.
 */
type TheAttemptOfOneFolder =
  | {
    /**
     No folder of the order stands at this path, so this crate does not hold the folder the data names.
     */
    readonly kind: 'absent';
  }
    | {
    /**
     Every file the data places for the folder already stands at its target.
     */
      readonly kind: 'already';
      readonly files: number;
    }
    | {
    /**
     The data or the move refused the folder, and nothing after it was moved or committed.
     */
      readonly kind: 'refused';
      readonly message: string;
    }
    | {
    /**
     The move placed the folder's files and made its one commit.
     */
      readonly kind: 'moved';
      readonly report: MoveReport;
    };

/**
 What the walk over the folders of one every-folder run left.
 */
export type TheWalkOfOneRun = {
  /**
   Every folder this run moved, with what its move answered.
   */
  readonly attempted: readonly AttemptedFolder[];
  /**
   Every folder a second sweep meets already at its target.
   */
  readonly already: readonly AFolderAtItsTarget[];
  /**
   The folders no move of this run reached.
   */
  readonly left: readonly string[];
  /**
   The folders the data names that this crate does not hold.
   */
  readonly missing: readonly string[];
  /**
   The folders the walk stopped at, which a real run holds one of.
   */
  readonly stops: readonly TheStop[];
  /**
   The folders a dry run read and refused.
   */
  readonly refusedFolders: readonly TheStop[];
};

/**
 Walks the folders in the order the plan gives, one move at a time.

 @param options - the words this run was given, which every folder's move reads

 @param layout - the crate's own layout, which names the source root and the program crate

 @param ordered - the folders to visit, in the order the plan gives

 @returns every folder the walk moved, refused, left, found absent or left at its target

 @example
 ```ts
 const walk = await walkTheFolders({ options, layout, ordered });
 ```
 */
export async function walkTheFolders({
  options,
  layout,
  ordered,
}: {
  readonly options: TheWordsThisCommandReads;
  readonly layout: SourceLayout;
  readonly ordered: readonly string[];
},): Promise<TheWalkOfOneRun> {
  /**
   The folders the data names that this crate does not hold, which no move can act on.
   */
  const missing: string[] = [];
  /**
   The folders a dry run read and refused, with the sentence each refusal gave.
   */
  const refusedFolders: TheStop[] = [];
  /**
   The folder that ended the run, if one did: the first whose placement or move refused, or whose check failed.
   */
  const stops: TheStop[] = [];
  /**
   Every folder this run moved.
   */
  const attempted: AttemptedFolder[] = [];
  /**
   Every folder this run found already at its target.
   */
  const already: AFolderAtItsTarget[] = [];
  /**
   The folders no move of this run has reached, which starts as the whole order.
   */
  const left: string[] = [...ordered,];
  /**
   The move each folder of this run is given, which is the one folder command's own.
   */
  const moveOptions: Omit<MoveOptions, 'sourceFolder'> = {
    crateRoot: options['crate-root'],
    repositoryRoot: options['repository-root'],
    dataPath: options.data,
    decidedPath: options.decided,
    targetTreeFilesPath: options['target-tree-files'],
    ...(options.lifts === undefined ? {} : { liftsPath: options.lifts, }),
    ...(options.group === undefined ? {} : { groupPath: options.group, }),
    besideTheCrate: options['beside-the-crate'],
    dryRun: options['dry-run'],
    ...(options['check-command'] === undefined
      ? {}
      : { checkCommand: options['check-command'], }),
  };
  /**
   Whether this run writes nothing, which lists every folder and its refusal instead of stopping at the first.
   */
  const dryRun: boolean = options['dry-run'];
  for (const folder of ordered) {
    /**
     What this folder's attempt answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- a folder's move reads the tree the folder before it committed
    const attempt = await attemptOneFolder({
      folder,
      options,
      layout,
      moveOptions,
    },);
    if ((attempt.kind === 'refused') && (!dryRun)) {
      stops.push({
        folder,
        message: attempt.message,
      },);
      break;
    }
    if (attempt.kind === 'absent') missing.push(folder,);
    else if (attempt.kind === 'refused') refusedFolders.push({
      folder,
      message: attempt.message,
    },);
    else if (attempt.kind === 'already') already.push({
      folder,
      files: attempt.files,
    },);
    else attempted.push({
      folder,
      report: attempt.report,
    },);
    left.splice(
      left.indexOf(folder,),
      1,
    );
  }
  return {
    attempted,
    already,
    left,
    missing,
    stops,
    refusedFolders,
  };
}

/**
 Attempts one folder: reads the tree it stands in, reads what the data places for it, and moves it when it has something
 left to move.

 @param folder - the folder's path under `src/`

 @param options - the words this run was given, which the folder's move reads

 @param layout - the crate's own layout, which names the source root and the program crate

 @param moveOptions - everything a move is told to do, but the folder itself

 @returns whether the folder moved, stood at its target, refused, or stands nowhere in this crate

 @example
 ```ts
 const attempt = await attemptOneFolder({ folder: 'lock', options, layout, moveOptions });
 ```
 */
async function attemptOneFolder({
  folder,
  options,
  layout,
  moveOptions,
}: {
  readonly folder: string;
  readonly options: TheWordsThisCommandReads;
  readonly layout: SourceLayout;
  readonly moveOptions: Omit<MoveOptions, 'sourceFolder'>;
},): Promise<TheAttemptOfOneFolder> {
  /**
   Whether the folder the data names stands in this crate at all.
   */
  const stands: boolean = await standsAt({ path: join(
    options['crate-root'],
    'src',
    folder,
  ) },);
  if (!stands) return { kind: 'absent', };
  try {
    /**
     The tree, which no move reads while a path of it differs from HEAD or stands untracked: a kill between a move's
     renames and its commit leaves a folder that reads as moved, and no move may pass over one.
     */
    await refuseDirtyTree({
      options: {
        ...moveOptions,
        sourceFolder: folder,
      },
      sourceRoot: layout.sourceFolder,
    },);
    /**
     What the data places for this folder, which says whether a second sweep meets a move it already made.
     */
    const answer: PlacementAnswer = await readPlacement({
      crateRoot: options['crate-root'],
      sourceFolder: folder,
      dataPath: options.data,
      decidedPath: options.decided,
      ...(options.lifts === undefined ? {} : { liftsPath: options.lifts, }),
      ...(options.group === undefined ? {} : { groupPath: options.group, }),
    },);
    /**
     The files the data places for this folder.
     */
    const placed = answer.placements;
    if (await alreadyAtItsTarget({
      crateRoot: options['crate-root'],
      answer,
    },)) {
      return {
        kind: 'already',
        files: placed.length,
      };
    }
    return {
      kind: 'moved',
      report: await moveSourceFolder({
        ...moveOptions,
        sourceFolder: folder,
        message: `${options['message-prefix']}(${layout.programCrate}): the source folder '${folder}' moves into the folders the placement data names`,
      },),
    };
  }
  catch (error) {
    /**
     The refusal this walk records, or the news that another caller owes this thrown value.
     */
    const refusal = refusalOf({ error, },);
    if (refusal.kind === 'not-a-refusal') throw error;
    return {
      kind: 'refused',
      message: refusal.message,
    };
  }
}
