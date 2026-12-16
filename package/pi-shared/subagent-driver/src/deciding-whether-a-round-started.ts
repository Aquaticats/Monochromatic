/**
 What one run folder says about whether the start after a merge to this package's source put Pi to work: the verdict a check reads out
 of it, and the sentence it refuses with when the folder holds a start that never took a turn.

 Two states a real merge left behind are refused here, and each refusal names the file that was read and what it held: the folder a
 launcher wrote its note into and the driver then refused to start in, which holds a note and no feed, and the summary a start leaves
 when Pi exits before it takes the prompt. A folder whose summary counts a turn, or whose feed holds one, passes, because a round Pi
 took a turn in is a round that started.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { RUN_FEED_FILE_NAME, } from './names-in-a-run-folder.ts';
import { SUMMARY_FILE_NAME, } from './newest-finished-run-of-a-name.ts';
import {
  isRecord,
  textOf,
} from './read-pi-fields.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  launcherOutputClause,
  startEndedWithoutARunClause,
  TURN_START_KIND,
  whatAFeedWithoutATurnHolds,
  whatAFolderWithoutARunHolds,
  whatASummaryOfAFailedStartHolds,
} from './what-a-run-folder-without-a-turn-holds.ts';

//region Constants

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

//endregion Constants

//region Types

/**
 What a run folder says about whether a round started.
 */
export type RoundStartVerdict =
  /**
   Pi took a turn, so this round started.
   */
  | {
    readonly started: true;

    /**
     How many turns of Pi's the folder counts, which is what makes this a round that started.
     */
    readonly turns: number;

    /**
     The sentence naming the file this verdict was read from and what it held.
     */
    readonly evidence: string;
  }
    /**
     No turn of Pi's is in the folder, so no round started.
     */
    | {
      readonly started: false;

    /**
     The sentence naming the file this verdict was read from and what it held.
     */
      readonly refusal: string;
    };

//endregion Types

//region Reading a folder's entries

/**
 Reads a run folder's entries, which is no entry at all for a folder that is not there.

 @param runFolder - the folder the launcher made for the run

 @returns the names it holds, sorted, and whether the folder itself is there

 @example
 ```ts
 const { entries } = await entriesOfARunFolder({ runFolder: '/runs/a-1', },);
 ```
 */
async function entriesOfARunFolder({ runFolder, }: {
  readonly runFolder: string;
},): Promise<{
  readonly entries: readonly string[];
  readonly there: boolean
}> {
  try {
    return {
      entries: (await readdir(runFolder,)).toSorted(),
      there: true,
    };
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return {
        entries: [],
        there: false,
      };
    }
    throw error;
  }
}

//endregion Reading a folder's entries

//region The verdict

/**
 Says whether one run folder holds a round that started: what its summary or its feed says, and the sentence a refused check prints.

 The summary is read first because it is the run's last word and names the reason the run ended. A folder without one is read through
 its feed, which the driver writes from the moment it starts. A folder without either is the state the launcher's note alone leaves,
 and the refusal names the note and what it held.

 @param runFolder - the folder the launcher made for the run

 @param launcherOutputFile - the file the launcher's own output went to, when the caller kept one

 @returns the verdict, whose sentence names the file it was read from and what that file held

 @throws Error when a file of the folder is there and could not be read, which would hide what the start left

 @example
 ```ts
 const verdict = await verdictOfARunFolder({ runFolder: '/runs/a-1', },);
 ```
 */
export async function verdictOfARunFolder({
  runFolder,
  launcherOutputFile,
}: {
  readonly runFolder: string;

  /**
   The file the launcher's own output went to, which a refusal of a folder that is not there quotes.
   */
  readonly launcherOutputFile?: string;
},): Promise<RoundStartVerdict> {
  /**
   The names the run folder holds, and whether it is there at all.
   */
  const {
    entries,
    there,
  } = await entriesOfARunFolder({ runFolder, },);
  /**
   The summary's path.
   */
  const summaryFile = join(
    runFolder,
    SUMMARY_FILE_NAME,
  );
  if (entries.includes(SUMMARY_FILE_NAME,)) {
    /**
     The summary as parsed, whose shape the check reads field by field.
     */
    const summary: unknown = JSON.parse(await readOrdinaryFile(summaryFile,),);
    /**
     What the summary says about a start that never took a turn, when it says that.
     */
    const answered = whatASummaryOfAFailedStartHolds({
      summaryFile,
      summary,
    },);
    if ('refusal' in answered) {
      return {
        started: false,
        refusal: `${answered.refusal}${await startEndedWithoutARunClause({
          runFolder,
          entries,
        },)}`,
      };
    }
    /**
     The reason the summary names, which the evidence line carries.
     */
    const endReason = isRecord(summary,) ? textOf(summary.endReason,) : '';
    /**
     The turns it counts.
     */
    const turns = (isRecord(summary,) && ((typeof summary.turns) === 'number')) ? summary.turns : 0;
    return {
      started: true,
      turns,
      evidence: `${summaryFile} holds endReason "${endReason}" over ${String(turns,)} turn(s), so Pi took a turn and this round started`,
    };
  }
  /**
   The feed's path.
   */
  const feedFile = join(
    runFolder,
    RUN_FEED_FILE_NAME,
  );
  if (entries.includes(RUN_FEED_FILE_NAME,)) {
    /**
     The feed's whole text.
     */
    const text = await readOrdinaryFile(feedFile,);
    /**
     How many of its records begin a turn of Pi's, named by the kind a record's line carries.
     */
    const turnStarts = text.split('\n',)
      .filter(function holdsATurn(line,) {
        return line.includes(`"${TURN_START_KIND}"`,);
      },)
      .length;
    if (turnStarts > 0) {
      return {
        started: true,
        turns: turnStarts,
        evidence: `${feedFile} holds ${String(turnStarts,)} ${TURN_START_KIND} record(s), so Pi took a turn and this round started`,
      };
    }
    return {
      started: false,
      refusal: whatAFeedWithoutATurnHolds({
        feedFile,
        text,
      },),
    };
  }
  return {
    started: false,
    refusal: `${await whatAFolderWithoutARunHolds({
      runFolder,
      there,
      entries,
    },)}${await launcherOutputClause((launcherOutputFile === undefined ? {} : { launcherOutputFile }),)}`,
  };
}

//endregion The verdict
