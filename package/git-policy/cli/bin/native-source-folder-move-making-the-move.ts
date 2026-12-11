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
import {
  SourceFolderMoveRefusal,
  type MoveOptions,
  type WritePlan,
  type UndoAnswer,
} from './native-source-folder-move-types.ts';
import {
  UndoLog,
  everyWrittenPath,
} from './native-source-folder-move-undoing-a-stopped-move.ts';

/**
 Writes one plan's whole move and makes its one commit, and puts every path it wrote back when it stops.

 @param options - the move's options, the plan and the crate's edition, which the formatter is given

 @returns the commit the move started from, the Rust files it formatted, what its check answered, every path its commit
 names and the hash the wrapper answered

 @throws SourceFolderMoveRefusal when a path the move writes holds an uncommitted change, when a step refuses, or when the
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
  readonly check: {
    readonly command: string;
    readonly exitCode: number
  } | undefined;
  readonly paths: readonly string[];
  readonly hash: string;
}> {
  const { crateRoot, } = options;
  /**
   Every path the move writes, under the crate's root, in the order the mover touches them.
   */
  const written: readonly string[] = [...everyWrittenPath({ plan, },),].filter(function first(
    path,
    position,
    all
  ): boolean {
    return all.indexOf(path,) === position;
  },);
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
  const undo: UndoLog = new UndoLog();
  try {
    await applyPlan({
      options,
      plan,
      undo,
    },);
    const formatted: readonly string[] = await formatRewrittenRust({
      options,
      edition,
      plan,
      undo,
    },);
    /**
     What the check command answered, which stops the move before the commit when it fails.
     */
    const check: {
      readonly command: string;
      readonly exitCode: number
    } | undefined = options.checkCommand === undefined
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
    const hash: string = await commitMove({
      options,
      paths,
    },);
    return {
      startCommit,
      formatted,
      check,
      paths,
      hash,
    };
  }
  catch (error) {
    /**
     What the stop put back, or the sentence saying what it could not: a stop that could not put every path back still
     reports the refusal that stopped it, and names the paths it could not restore.
     */
    let putBack: UndoAnswer;
    try {
      putBack = await undo.undoAll({
        crateRoot,
        options,
        startCommit,
        written,
      },);
    }
    catch (undoFailure) {
      throw new SourceFolderMoveRefusal(
        `${(error as Error).message}\nthe move stopped before its commit, and putting its paths back failed: ${(undoFailure as Error).message}`,
      );
    }
    /**
     Each path the stop put back, once, in the order it put them back: the formatter's record of a file the move wrote
     stands beside the move's own.
     */
    const putBackOnce: readonly string[] = [...new Set(putBack.paths,),];
    throw new SourceFolderMoveRefusal(
      `${(error as Error).message}\nthe move stopped before its commit and put back ${String(putBackOnce.length,)} paths to ${startCommit}${putBackOnce.length === 0 ? ', and had written none' : `: ${putBackOnce.join(', ')}`}${putBack.index === undefined ? '' : `; Git answered for the index: ${putBack.index}`}`,
    );
  }
}
