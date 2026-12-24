/**
 What one pass of the resume reads out of the runs folder: how each round's newest run ended, which of the round's ends were no pool
 cut, and the batch entry each round's own start was written with.

 A round's newest run is the highest numbered folder of its name, so a folder a start left behind is no run: on 2026-11-30
 thirty-two starts left a folder holding only the launcher's note, and one of them hid the round it belonged to, because the folder
 looked newer than the run that had ended. A folder holding neither a summary nor a byte of feed is therefore read as no run at all.

 A summary that is not there, is not JSON, or is no record of an end reason is no ending either, and the counting of a round's ends
 reads such a summary as one end: that is the reading the session's own helper made of it.

 @module
 */

import { stat, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  type BatchEntry,
  batchEntriesIn,
  BatchListError
} from './batch-list.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { RUN_FEED_FILE_NAME, } from './names-in-a-run-folder.ts';
import {
  direntsOrNothingIn,
  entriesOrNothingIn,
  isThere,
  SUMMARY_FILE_NAME,
} from './newest-finished-run-of-a-name.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 The character between a round's name and the number of one attempt.
 */
const ATTEMPT_SEPARATOR = '-';

/**
 What a batch list's name begins with.
 */
const LIST_START = 'batch-of-';

/**
 The extension a batch list's name ends with.
 */
const LIST_EXTENSION = '.json';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 How one run of a round ended, as the summary it left says.
 */
export type SummaryEnding = {
  /**
   When the driver last wrote the summary, in milliseconds.
   */
  readonly writtenAtMilliseconds: number;

  /**
   Why the run ended.
   */
  readonly endReason: string;

  /**
   The error the run ended on, or an empty string for a summary that names none.
   */
  readonly modelError: string;
};

/**
 The newest run of one round, which is the folder that round's last attempt wrote.
 */
export type NewestRun = {
  /**
   The round's name.
   */
  readonly name: string;

  /**
   The number of its newest run.
   */
  readonly number: number;
};

/**
 Says whether an error is one a read of a summary may answer, which is a file that is not there, is not JSON, or is no ordinary file.

 A summary that cannot be read for another reason is a runs folder in trouble, and that stops the pass rather than reading as no
 ending: the two are told apart by the error itself, never by a message.

 @param error - what the read threw

 @returns whether it is a summary that is no record of an ending

 @example
 ```ts
 const silent = isASummaryThatIsNotThere({ error });
 ```
 */
function isASummaryThatIsNoRecord({ error, }: { readonly error: unknown },): boolean {
  return (errorCodeOf(error,) === MISSING_PATH_CODE)
    || (error instanceof SyntaxError);
}

/**
 Reads how one run ended, from the summary it left.

 A summary that is not there, is not JSON, or is no record of an end reason is no ending at all: a round's newest run is then not
 read, and in the count of a round's ends such a summary is one end.

 @param summaryPath - the summary's path

 @returns the ending, or nothing when the file is no record of one

 @throws the error a read gave, other than a summary that is not there or is not JSON

 @example
 ```ts
 const { read } = await summaryEndingIn({ summaryPath: '/runs/a-1/summary.json' },);
 ```
 */
export async function summaryEndingIn({ summaryPath, }: { readonly summaryPath: string },): Promise<{
  readonly read?: SummaryEnding
}> {
  try {
    /**
     When the driver last wrote the summary, which is when its run ended.
     */
    const written = await stat(summaryPath,);
    /**
     The summary as the driver wrote it, of any shape.
     */
    const summary: unknown = JSON.parse(await readOrdinaryFile(summaryPath,),);
    if (((typeof summary) !== 'object') || (summary === null)) {
      return {};
    }
    if (!('endReason' in summary)) {
      return {};
    }
    if ((typeof summary.endReason) !== 'string') {
      return {};
    }
    return {
      read: {
        writtenAtMilliseconds: written.mtimeMs,
        endReason: summary.endReason,
        modelError: (('modelError' in summary) && ((typeof summary.modelError) === 'string'))
          ? summary.modelError
          : '',
      },
    };
  }
  catch (error) {
    if (!isASummaryThatIsNoRecord({ error, },)) {
      throw error;
    }
    return {};
  }
}

/**
 Reads the round and the run number one entry of the runs folder names, or nothing when the entry is no run folder of a round.

 @param entry - the runs folder's entry

 @returns the round's name and the run's number

 @example
 ```ts
 const { name, number } = runOf({ entry: 'a-round-2' },);
 ```
 */
export function runOf({ entry, }: { readonly entry: string },): {
  readonly name?: string;
  readonly number?: number
} {
  /**
   Where the digits of the number begin, which is after the last separator of the entry's name.
   */
  const separator = entry.lastIndexOf(ATTEMPT_SEPARATOR,);
  if (separator <= 0) {
    return {};
  }
  /**
   The digits the entry's name ends with.
   */
  const digits = entry.slice(separator + ATTEMPT_SEPARATOR.length,);
  if ((digits === '') || (!isDigitsOnly(digits,))) {
    return {};
  }
  return {
    name: entry.slice(
      0,
      separator,
    ),
    number: Number(digits,),
  };
}

/**
 Says whether a folder holds a run: a summary, or a feed with a byte in it.

 @param folder - the run folder

 @returns whether a run wrote anything there

 @throws the error a read of the feed gave, other than a feed that is not there

 @example
 ```ts
 const ran = await heldARun({ folder: '/runs/a-1' },);
 ```
 */
async function heldARun({ folder, }: { readonly folder: string },): Promise<boolean> {
  if (await isThere(join(
    folder,
    SUMMARY_FILE_NAME,
  ),)) {
    return true;
  }
  try {
    return (await stat(join(
      folder,
      RUN_FEED_FILE_NAME,
    ),)).size > 0;
  }
  catch (error) {
    // A feed that is not there is a start that wrote none, which is the folder this reads as no run at all.
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw error;
    }
    return false;
  }
}

/**
 Reads the highest numbered run folder of each round in the runs folder, of the folders that hold a run at all.

 @param runsFolder - the folder the driver writes one run folder per run into

 @returns the newest run of each round, in the order the rounds are named

 @throws the error a read of the runs folder gave

 @example
 ```ts
 const newest = await newestRunsIn({ runsFolder: '/runs' },);
 ```
 */
export async function newestRunsIn({ runsFolder, }: { readonly runsFolder: string },): Promise<
  readonly NewestRun[]
  > {
  /**
   The runs folder's entries, in the order their names stand.
   */
  const entries = (await direntsOrNothingIn(runsFolder,)).toSorted(function inOrder(
    left,
    right,
  ) {
    return (left.name < right.name) ? (-1) : ((left.name > right.name) ? 1 : 0);
  },);
  /**
   Whether each entry holds a run.
   */
  const ran = await Promise.all(entries.map(function holdsARun(entry,) {
    return entry.isDirectory()
      ? heldARun({ folder: join(
        runsFolder,
        entry.name,
      ), },)
      : Promise.resolve(false,);
  },));
  /**
   The newest run of each round, by the round's name.
   */
  const newest = new Map<string, number>();
  entries.forEach(function takeNewest(
    entry,
    index,
  ) {
    if (ran[index] !== true) {
      return;
    }
    /**
     The round and the run number the entry's name carries.
     */
    const run = runOf({ entry: entry.name, },);
    if ((run.name === undefined) || (run.number === undefined)) {
      return;
    }
    /**
     The newest run of that name read before this entry.
     */
    const held = newest.get(run.name,);
    if ((held === undefined) || (run.number > held)) {
      newest.set(
        run.name,
        run.number,
      );
    }
  },);
  /**
   The rounds that hold a run, in the order the folder named them.
   */
  const rounds: NewestRun[] = [];
  for (const [name, number,] of newest) {
    rounds.push({
      name,
      number,
    });
  }
  return rounds;
}

/**
 Reads the batch entry of every round a list names as its own, which is every entry no list names as a resume.

 @param runsFolder - the folder the runs folder's batch lists lie in

 @returns one entry per round, the last list that names a round's own entry winning

 @throws the error a read of a list gave, other than a list that is not there or is not a list

 @example
 ```ts
 const entries = await ownEntriesIn({ runsFolder: '/runs' },);
 ```
 */
export async function ownEntriesIn({ runsFolder, }: { readonly runsFolder: string },): Promise<
  ReadonlyMap<string, BatchEntry>
  > {
  /**
   The batch lists of the runs folder, in the order their names stand.
   */
  const lists = (await entriesOrNothingIn(runsFolder,))
    .filter(function isABatchList(entry,) {
      return entry.startsWith(LIST_START,) && entry.endsWith(LIST_EXTENSION,);
    },)
    .toSorted(function inOrder(
      left,
      right,
    ) {
      return (left < right) ? (-1) : ((left > right) ? 1 : 0);
    },);
  /**
   The entries of each list, of which a list this reading cannot read holds none: the session's own helper skipped such a list rather
   than end a pass over it.
   */
  const listed = await Promise.all(lists.map(async function entriesIn(list,) {
    try {
      return batchEntriesIn({
        shown: await readOrdinaryFile(join(
          runsFolder,
          list,
        ),),
        listFile: list,
      },);
    }
    catch (error) {
      if ((errorCodeOf(error,) !== MISSING_PATH_CODE) && (!(error instanceof SyntaxError))
        && (!(error instanceof BatchListError))) {
        throw error;
      }
      return [];
    }
  },));
  /**
   The entry each round's own start was written with.
   */
  const own = new Map<string, BatchEntry>();
  for (const entry of listed.flat()) {
    if (((typeof entry.name) === 'string') && (entry.name !== '')
      && (entry.sessionOf === undefined)) {
      own.set(
        entry.name,
        entry,
      );
    }
  }
  return own;
}
