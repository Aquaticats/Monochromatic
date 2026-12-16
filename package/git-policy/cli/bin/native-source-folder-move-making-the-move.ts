/**
 The move itself: the placement read again on the day of the move, the plan, its writes, its one commit and the report both
 commands print.
 */

import {
  applyPlan,
} from './native-source-folder-move-applying-a-move.ts';
import {
  refuseUncommittedPaths,
  stageEveryPath,
  repositoryPath,
  git,
  runCheck,
  commitMove,
} from './native-source-folder-move-committing-a-move.ts';
import {
  formatRewrittenRust,
} from './native-source-folder-move-formatting-the-rust-files-a-move-wrote.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  NO_GIT_ANSWER,
  SourceFolderMoveRefusalError,
  type MoveOptions,
  type WritePlan,
  type UndoAnswer,
} from './native-source-folder-move-types.ts';
import {
  type UndoLog,
  everyWrittenPath,
  undoLog,
} from './native-source-folder-move-undoing-a-stopped-move.ts';

/**
 Writes one plan's whole move and makes its one commit, and puts every path it wrote back when it stops.

 @param options - the move's own words

 @param plan - everything the move writes, worked out before anything on disk changes

 @param edition - the Rust edition the formatting step knows

 @returns the commit the move started from, the Rust files it formatted, what its check answered, every path its commit
 names and the hash the wrapper answered

 @throws SourceFolderMoveRefusalError when a path the move writes holds an uncommitted change, when a step refuses, or when the
 check command fails, naming what it put back

 @example
 ```ts
 const made = await makeTheMove({ options, plan, edition: layout.edition });
 ```
 */
export async function makeTheMove({
  options,
  plan,
  edition,
}: {
  readonly options: MoveOptions;
  readonly plan: WritePlan;
  readonly edition: string;
},): Promise<{
  readonly startCommit: string;
  readonly formatted: readonly string[];
  readonly check?: {
    readonly command: string;
    readonly exitCode: number
  };
  readonly paths: readonly string[];
  readonly hash: string;
}> {
  /**
   The crate's root, which every path the move writes stands under.
   */
  const { crateRoot, } = options;
  /**
   Every path the move writes, under the crate's root, in the order the mover touches them.
   */
  const written: readonly string[] = [...new Set(everyWrittenPath({ plan, },),),];
  /**
   The commit the move starts from, which every path it writes is put back to when it stops.
   */
  const startCommit: string = (await git({
    options,
    args: [
      'rev-parse',
      'HEAD',
    ],
  },)).split('\n',)[0] ?? '';
  await refuseUncommittedPaths({
    options,
    paths: written,
    startCommit,
  },);
  /**
   What each write of the move must undo, recorded as the write is made.
   */
  const undo: UndoLog = undoLog();
  try {
    await applyPlan({
      options,
      plan,
      undo,
    },);
    /**
     The Rust files the move formatted after rewriting them, in code unit order.
     */
    const formatted: readonly string[] = await formatRewrittenRust({
      options,
      edition,
      plan,
      undo,
    },);
    /**
     What the check command answered, which stops the move before the commit when it fails.
     */
    const check = options.checkCommand === undefined
      ? undefined
      : await runCheck({
        crateRoot,
        command: options.checkCommand,
      },);
    await stageEveryPath({
      options,
      plan,
    },);
    /**
     The paths the commit names, each as the repository's own path.
     */
    const paths: readonly string[] = written.map(function asRepositoryPath(path): string {
      return repositoryPath({
        crateRoot,
        repositoryRoot: options.repositoryRoot,
        path,
      },);
    },);
    /**
     The hash Git answered for the commit the move made.
     */
    const hash: string = await commitMove({
      options,
      paths,
    },);
    return {
      startCommit,
      formatted,
      ...(check === undefined ? {} : { check, }),
      paths,
      hash,
    };
  }
  catch (error) {
    /**
     What the stop put back, or the sentence saying what it could not: a stop that could not put every path back still
     reports the refusal that stopped it, and names the paths it could not restore.
     */
    const putBack: UndoAnswer = await pathsPutBack({
      undo,
      crateRoot,
      options,
      startCommit,
      written,
      stoppedBy: error,
    },);
    /**
     Each path the stop put back, once, in the order it put them back: the formatter's record of a file the move wrote
     stands beside the move's own.
     */
    const putBackOnce: readonly string[] = [...new Set(putBack.paths,),];
    throw new SourceFolderMoveRefusalError(
      `${caughtValueText(error,)}\nthe move stopped before its commit and put back ${String(putBackOnce.length,)} paths to ${startCommit}${putBackOnce.length === 0 ? ', and had written none' : `: ${putBackOnce.join(', ')}`}${putBack.index === NO_GIT_ANSWER ? '' : `; Git answered for the index: ${putBack.index}`}`,
    );
  }
}

/**
 Puts every path the plan wrote back, and names both failures when a path cannot be put back.

 @param undo - the record of what the stop must put back

 @param crateRoot - the crate's root, which every path the stop touches stands under

 @param options - the move's own words, which every `git` command of the stop runs with

 @param startCommit - the commit the move started from, which every path is put back to

 @param written - the paths the move wrote, each under the crate's root

 @param stoppedBy - the failure that stopped the move, which the refusal names beside the stop's own

 @returns what the stop put back

 @throws SourceFolderMoveRefusalError when putting a path back failed, naming the failure that stopped the move too

 @example
 ```ts
 await pathsPutBack({ undo, crateRoot, options, startCommit, written, stoppedBy: error });
 ```
 */
async function pathsPutBack({
  undo,
  crateRoot,
  options,
  startCommit,
  written,
  stoppedBy,
}: {
  readonly undo: UndoLog;
  readonly crateRoot: string;
  readonly options: MoveOptions;
  readonly startCommit: string;
  readonly written: readonly string[];
  readonly stoppedBy: unknown;
},): Promise<UndoAnswer> {
  try {
    return await undo.undoAll({
      crateRoot,
      options,
      startCommit,
      written,
    },);
  }
  catch (undoFailure) {
    throw new SourceFolderMoveRefusalError(
      `${caughtValueText(stoppedBy,)}\nthe move stopped before its commit, and putting its paths back failed: ${caughtValueText(undoFailure,)}`,
    );
  }
}
