/**
 The turn cap a send-back gives the run it starts: a quarter above the most turns a run that finished by itself used in the last
 seven days, read from the runs folder.

 The rule is `send-back.py`'s own: a run that finished by itself (`endReason` of `idle`) is the only length that says how long the
 work takes, and a cap exists to end a run that stopped getting anywhere. When no finished run in the window says a length, the
 fallback of 400 turns is kept, so a send-back still starts a run its caller can bound.

 @module
 */

import {
  readdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  NotAnOrdinaryFileError,
  readOrdinaryFile,
} from './read-ordinary-file.ts';
import {
  fieldsOf,
  isRecord,
} from './read-pi-fields.ts';
import { TURN_CAP_MARGIN, } from './turn-cap-of-finished-runs.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The code the operating system gives a path whose parent is a plain file, as a summary beneath another command's record in the
 runs folder is.
 */
const PARENT_IS_NOT_A_FOLDER_CODE = 'ENOTDIR';

/**
 The end reason of a run that finished its work, which is the only kind whose length sizes the cap.
 */
const FINISHED_END_REASON = 'idle';

/**
 The name of the summary a finished run writes whole and last.
 */
const SUMMARY_FILE_NAME = 'summary.json';

/**
 Seconds in a minute, which the window is counted in.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Minutes in an hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Hours in a day.
 */
const HOURS_PER_DAY = 24;

/**
 Milliseconds in a day, which the seven-day window is counted in.
 */
const MILLISECONDS_PER_DAY = SECONDS_PER_MINUTE
  * MINUTES_PER_HOUR
  * HOURS_PER_DAY
  * MILLISECONDS_PER_SECOND;

/**
 The days of finished runs a send-back reads its turn cap from.
 */
export const TURN_CAP_WINDOW_DAYS = 7;

/**
 The cap a send-back gives a run when no finished run in the window names a length, as `send-back.py` did.
 */
export const SEND_BACK_TURN_CAP_FALLBACK = 400;

/**
 What one finished run says about the turns work of its length took.
 */
export type SendBackTurnCapSample = {
  /**
   The run folder's name, for a message that names what the cap rests on.
   */
  readonly run: string;

  /**
   The turns the finished run used.
   */
  readonly turns: number;
};

/**
 Reads the entries of the runs folder, or none for a folder that is not there yet.

 @param runsFolder - the folder to list

 @returns its entries, or none

 @example
 ```ts
 const entries = await entriesOrNothingIn('/runs',);
 ```
 */
async function entriesOrNothingIn(runsFolder: string,): Promise<readonly string[]> {
  try {
    return await readdir(runsFolder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 Reads one summary's text, or nothing when the folder holds no summary this can read.

 @param folder - the run's folder

 @returns the summary's text, or empty text when no readable summary is there

 @example
 ```ts
 const shown = await summaryTextOrNothingIn('/runs/a-1',);
 ```
 */
async function summaryTextOrNothingIn(folder: string,): Promise<string> {
  try {
    return await readOrdinaryFile(join(
      folder,
      SUMMARY_FILE_NAME,
    ),);
  }
  catch (error) {
    // A folder with no readable summary is no sample, as the scratch script's own OSError answer left it out.
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (error instanceof NotAnOrdinaryFileError)) {
      return '';
    }
    throw error;
  }
}

/**
 Reads the turns one finished run's summary names, or nothing when it ended another way or cannot be read.

 @param text - the summary's text

 @returns the turns, or an empty object

 @example
 ```ts
 const found = finishedTurnsOfSummary('{"endReason":"idle","turns":466}');
 ```
 */
function finishedTurnsOfSummary(text: string,): { readonly turns?: number } {
  try {
    /**
     What the summary holds.
     */
    const parsed: unknown = JSON.parse(text,);
    if (!isRecord(parsed,)) {
      return {};
    }
    /**
     The fields this reads.
     */
    const {
      endReason,
      turns,
    } = fieldsOf(parsed,);
    if ((endReason !== FINISHED_END_REASON) || ((typeof turns) !== 'number')
      || (!Number.isInteger(turns,))) {
      return {};
    }
    return { turns, };
  }
  catch (_error: unknown) {
    // A summary that is not whole is no sample the cap is sized from.
    return {};
  }
}

/**
 Reads the turns of every run that finished by itself inside the window, from the summaries of a runs folder.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param now - the clock reading the window is measured from, in milliseconds since the epoch

 @returns the finished runs' turns, each with its folder's name

 @example
 ```ts
 const sample = await finishedTurnsInTheWindow({ runsFolder: '/runs', now: Date.now(), },);
 ```
 */
export async function finishedTurnsInTheWindow({
  runsFolder,
  now,
}: {
  readonly runsFolder: string;
  readonly now: number;
},): Promise<readonly SendBackTurnCapSample[]> {
  /**
   The runs folder's entries, or none for a folder that is not there yet.
   */
  const entries = await entriesOrNothingIn(runsFolder,);
  /**
   How far back a summary's own timestamp may lie and still be in the window.
   */
  const windowStart = now - (TURN_CAP_WINDOW_DAYS * MILLISECONDS_PER_DAY);
  /**
   Each folder's summary: its text, or empty text when it has none inside the window or none it can be read from.
   */
  const summaries = await Promise.all(entries.map(async function summaryOf(entry,) {
    /**
     The folder's path.
     */
    const folder = join(
      runsFolder,
      entry,
    );
    try {
      /**
       The summary's metadata, which says when it last changed.
       */
      const metadata = await stat(join(
        folder,
        SUMMARY_FILE_NAME,
      ),);
      if (metadata.mtimeMs < windowStart) {
        return {
          folder: entry,
          text: '',
        };
      }
      return {
        folder: entry,
        text: await summaryTextOrNothingIn(folder,),
      };
    }
    catch (error) {
      // A folder with no summary is a run still going or a record not finished, and a plain file beside the run folders is
      // another command's record: neither is a sample this cap reads.
      if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (errorCodeOf(error,) === PARENT_IS_NOT_A_FOLDER_CODE)) {
        return {
          folder: entry,
          text: '',
        };
      }
      throw error;
    }
  },));
  /**
   The finished runs found so far.
   */
  const sample: SendBackTurnCapSample[] = [];
  for (const summary of summaries) {
    if (summary.text === '') {
      continue;
    }
    /**
     The turns that summary names, when it finished by itself.
     */
    const found = finishedTurnsOfSummary(summary.text,);
    if (found.turns === undefined) {
      continue;
    }
    sample.push({
      run: summary.folder,
      turns: found.turns,
    },);
  }
  return sample;
}

/**
 Sizes the turn cap of a send-back from the runs that finished by themselves in the last seven days.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param now - the clock reading the window is measured from, in milliseconds since the epoch

 @returns the cap, a quarter above the longest finished run of the window, or {@link SEND_BACK_TURN_CAP_FALLBACK}'s quarter above

 @example
 ```ts
 const cap = await turnCapOfASendBack({ runsFolder: '/runs', now: Date.now(), },);
 ```
 */
export async function turnCapOfASendBack({
  runsFolder,
  now,
}: {
  readonly runsFolder: string;
  readonly now: number;
},): Promise<number> {
  /**
   The finished runs of the window.
   */
  const sample = await finishedTurnsInTheWindow({
    runsFolder,
    now,
  },);
  /**
   The longest finished run the cap is measured from, or the fallback when the window holds none.
   */
  const longest = (sample.length === 0)
    ? SEND_BACK_TURN_CAP_FALLBACK
    : sample.reduce(
      function longestOf(
        highest,
        one,
      ) {
        return Math.max(
          highest,
          one.turns,
        );
      },
      0,
    );
  return Math.ceil(longest * TURN_CAP_MARGIN,);
}
