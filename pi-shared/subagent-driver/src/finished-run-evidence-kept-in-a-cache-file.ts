/**
 Keeps what the evidence takes from every finished run in a file beside the runs folder, one record per run folder stamped by its
 summary, so a start reads only the feeds of runs that are new or changed since the file was written.

 The file's format and lines live in `./the-file-of-remembered-finished-runs.ts`. A file of another format, a line it cannot parse
 or validate, or a file it cannot read counts as nothing remembered, and the evidence is read from every finished run as before.

 @module
 */

import {
  rename,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import { finishedRunOfFolder, } from './finished-pi-runs.ts';
import { direntsOrNothingIn, } from './newest-finished-run-of-a-name.ts';
import {
  type FinishedRunEvidence,
  type FinishedRunNumbers,
  closedCallTimesIn,
  evidenceOfFinishedRunNumbers,
} from './overdue-limits.ts';
import {
  type ReadMemory,
  type RememberedRun,
  emptyMemory,
  evidenceCacheFileOf,
  rememberedRunsOfText,
  textOfFileOrNothing,
  textOfRememberedRuns,
} from './the-file-of-remembered-finished-runs.ts';

//region Constants

/**
 The name a finished run writes whole and last, whose metadata is part of its record's stamp.
 */
const SUMMARY_FILE_NAME = 'summary.json';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The stamp a finished run with no summary gives, as its own symbol so no text can be mistaken for it.
 */
const NO_SUMMARY_STAMP: unique symbol = Symbol('finished run holds no summary, so it has no stamp',);

//endregion Constants

//region Types

/**
 What one run folder answered: its name, and its remembered numbers when its summary is usable evidence.
 */
type AnswerOfAName = {
  /**
   The run folder's name.
   */
  readonly name: string;

  /**
   The run's remembered numbers, absent when its summary is missing or not usable evidence.
   */
  readonly run?: RememberedRun;
};

//endregion Types

//region Reading one run's stamp and numbers

/**
 The stamp of one finished run's summary that says whether its remembered numbers may have changed.

 @param runsFolder - folder the driver writes one run folder per run into

 @param entry - the finished run's folder name

 @returns the summary's stamp, or {@link NO_SUMMARY_STAMP} when the run has no summary

 @throws whatever the look gave other than a missing summary

 @example
 ```ts
 const stamp = await summaryStampIn({ runsFolder: '/runs', entry: 'a-1', });
 ```
 */
async function summaryStampIn({
  runsFolder,
  entry,
}: {
  readonly runsFolder: string;
  readonly entry: string;
}): Promise<string | typeof NO_SUMMARY_STAMP> {
  try {
    /**
     The summary's metadata, which needs no opening of the file.
     */
    const found = await stat(
      join(
        runsFolder,
        entry,
        SUMMARY_FILE_NAME,
      ),
      { bigint: true, },
    );
    if (!found.isFile()) {
      return NO_SUMMARY_STAMP;
    }
    return `${String(found.size,)}:${String(found.mtimeNs,)}:${String(found.ino,)}`;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return NO_SUMMARY_STAMP;
    }
    throw error;
  }
}

/**
 Reads the numbers the evidence takes from one changed run, through its summary and its feed.

 @param runsFolder - folder the driver writes one run folder per run into

 @param name - the run folder's name

 @param closedCallTimes - how the feed's ended call durations are read

 @returns the run's numbers, absent when its summary is not usable evidence

 @throws whatever reading the summary or feed gave other than a missing one

 @example
 ```ts
 const read = await numbersOfOneRunIn({ runsFolder: '/runs', name: 'a-1', closedCallTimes: closedCallTimesIn });
 ```
 */
async function numbersOfOneRunIn({
  runsFolder,
  name,
  closedCallTimes,
}: {
  readonly runsFolder: string;
  readonly name: string;
  readonly closedCallTimes: (folder: string) => Promise<readonly number[]>;
},): Promise<{ readonly numbers?: FinishedRunNumbers }> {
  /**
   The folder of the run whose numbers are read.
   */
  const folder = join(
    runsFolder,
    name,
  );
  /**
   The finished run the folder's summary names, absent when its summary is missing or says nothing usable.
   */
  const { run: finished, } = await finishedRunOfFolder({ folder, },);
  if (finished === undefined) {
    return {};
  }
  return {
    numbers: {
      totalMilliseconds: finished.totalMilliseconds,
      lengthCountsAsWork: finished.lengthCountsAsWork,
      closedMilliseconds: await closedCallTimes(folder,),
    },
  };
}

/**
 Says whether the memory file has to be written for a reading of the runs folder.

 @param previousText - what the file held, absent when it could not be read

 @param memoryValid - whether that text was the format this code writes and every line was valid

 @param newText - the text the runs folder gives now

 @returns whether the file must be written

 @example
 ```ts
 const write = memoryFileNeedsWriting({ memoryValid: true, newText: 'same', });
 ```
 */
function memoryFileNeedsWriting({
  previousText,
  memoryValid,
  newText,
}: {
  readonly previousText?: string;
  readonly memoryValid: boolean;
  readonly newText: string;
},): boolean {
  if (previousText === undefined) {
    return true;
  }
  if (!memoryValid) {
    return true;
  }
  return newText !== previousText;
}

//endregion Reading one run's stamp and numbers

//region Reading the evidence

/**
 Computes the finished runs' evidence from the memory file and the runs that are new or changed, rewriting the file only when
 something changed.

 @param runsFolder - folder the driver writes one run folder per run into

 @param closedCallTimes - how one run's ended call durations are read, which a test replaces to count the feeds read

 @returns what the finished runs in the folder say

 @throws whatever reading a summary or a changed feed gave other than a missing one

 @example
 ```ts
 const evidence = await evidenceFromFinishedRunsKept({ runsFolder: '/runs', });
 ```
 */
export async function evidenceFromFinishedRunsKept({
  runsFolder,
  closedCallTimes = closedCallTimesIn,
}: {
  readonly runsFolder: string;
  readonly closedCallTimes?: (folder: string) => Promise<readonly number[]>;
},): Promise<FinishedRunEvidence> {
  /**
   The memory file this runs folder keeps its per-run numbers in.
   */
  const cacheFile = evidenceCacheFileOf({ runsFolder, },);
  /**
   What the memory file held, absent when it could not be read.
   */
  const previous = await textOfFileOrNothing({ path: cacheFile, },);
  /**
   The runs the memory file remembered, none when its format or a line was wrong.
   */
  const memory: ReadMemory = (previous.text === undefined)
    ? emptyMemory()
    : rememberedRunsOfText({ text: previous.text, },);
  /**
   The run folders the runs folder holds now, in name order.
   */
  const names = (await direntsOrNothingIn(runsFolder,))
    .filter(function isAFolder(entry,) {
      return entry.isDirectory();
    },)
    .map(function nameOf(entry,) {
      return entry.name;
    },)
    .toSorted();
  /**
   The remembered runs the memory file holds now.
   */
  const rememberedRuns = memory.runs;
  /**
   What the runs folder holds now, one answer per run folder name.
   */
  const answers: readonly AnswerOfAName[] = await Promise.all(names.map(async function rememberedOfName(name,): Promise<AnswerOfAName> {
    /**
     The summary's stamp now.
     */
    const stamp = await summaryStampIn({
      runsFolder,
      entry: name,
    },);
    if ((typeof stamp) === 'symbol') {
      return { name, };
    }
    /**
     What the memory file remembered for that folder, when it remembered it.
     */
    const held = rememberedRuns.get(name,);
    if ((held !== undefined) && (held.stamp === stamp)) {
      return {
        name,
        run: held,
      };
    }
    /**
     The numbers the changed or new run gives.
     */
    const read = await numbersOfOneRunIn({
      runsFolder,
      name,
      closedCallTimes,
    },);
    if (read.numbers === undefined) {
      return { name, };
    }
    return {
      name,
      run: {
        stamp,
        numbers: read.numbers,
      },
    };
  },));
  /**
   The runs the folder holds now, with the runs that are gone left out.
   */
  const runs = new Map<string, RememberedRun>();
  for (const answer of answers) {
    if (answer.run !== undefined) {
      runs.set(
        answer.name,
        answer.run,
      );
    }
  }
  /**
   The memory file's text for the runs held now.
   */
  const text = textOfRememberedRuns({ runs, },);
  /**
   Whether the memory file needs writing for this reading.
   */
  const write = memoryFileNeedsWriting({
    ...(previous.text === undefined ? {} : { previousText: previous.text, }),
    memoryValid: memory.valid,
    newText: text,
  },);
  if (write) {
    /**
     A name of this write's own, so two drivers writing the memory never share one.
     */
    const temporary = `${cacheFile}.${String(process.pid,)}.${String(Date.now(),)}.tmp`;
    try {
      await writeFile(
        temporary,
        text,
        'utf8',
      );
      await rename(
        temporary,
        cacheFile,
      );
    }
    catch (error) {
      // A memory that cannot be written costs a later start the same read, and never fails this one.
      void caughtValueText(error,);
    }
  }
  /**
   The numbers every remembered run gives the evidence.
   */
  const numbers = [...runs.values(),].map(function numbersOf(run,) {
    return run.numbers;
  },);
  return evidenceOfFinishedRunNumbers({ runs: numbers, },);
}

/**
 The evidence of a runs folder, read from the per-run memory file and the runs that changed.

 @param runsFolder - folder the driver writes one run folder per run into

 @returns what the finished runs in the folder say

 @throws whatever reading the finished runs or the memory file gave

 @example
 ```ts
 const evidence = await evidenceKeptOfFinishedRuns({ runsFolder: '/runs', });
 ```
 */
export async function evidenceKeptOfFinishedRuns({
  runsFolder,
}: {
  readonly runsFolder: string;
},): Promise<FinishedRunEvidence> {
  return await evidenceFromFinishedRunsKept({ runsFolder, },);
}

//endregion Reading the evidence
