/**
 Keeps what the evidence takes from every finished run in a file beside the runs folder, one record per run folder stamped by its
 summary, so a start reads only the feeds of runs that are new or changed since the file was written.

 The file's first line names its format. A file of another format, a line it cannot parse or validate, or a file it cannot read
 counts as nothing remembered, and the evidence is read from every finished run as before.

 @module
 */

import {
  readFile,
  rename,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  resolve,
} from 'node:path';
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
import { isRecord, } from './read-pi-fields.ts';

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
 The number the first line of the memory file carries, which another format is no memory at all.
 */
const FORMAT_NUMBER = 1;

/**
 The stamp a finished run with no summary gives, as its own symbol so no text can be mistaken for it.
 */
const NO_SUMMARY_STAMP: unique symbol = Symbol('finished run holds no summary, so it has no stamp',);

/**
 What a line or a text that does not hold a remembered run answers, as its own symbol so no record can be mistaken for it.
 */
const NOT_REMEMBERED: unique symbol = Symbol('line does not hold a remembered finished run',);

//endregion Constants

//region Types

/**
 One finished run as the memory file remembers it: the summary stamp its numbers were read at, and the numbers themselves.
 */
type RememberedRun = {
  /**
   The summary's stamp when the run's numbers were read.
   */
  readonly stamp: string;

  /**
   The numbers the evidence takes from the run.
   */
  readonly numbers: FinishedRunNumbers;
};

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

/**
 What reading the memory file answered: the runs it holds, and whether the file was the format this code writes.
 */
type ReadMemory = {
  /**
   The remembered runs, keyed by folder name, empty when the file was not valid.
   */
  readonly runs: Map<string, RememberedRun>;

  /**
   Whether the file held this format and every line was valid.
   */
  readonly valid: boolean;
};

//endregion Types

//region Reading and writing the memory file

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
 Parses one line of JSON, or says it is no JSON.

 @param line - one line of the memory file

 @returns the parsed value, or {@link NOT_REMEMBERED}

 @example
 ```ts
 const value = parsedJsonLine({ line: '{"format":1}', });
 ```
 */
function parsedJsonLine({ line, }: { readonly line: string },): unknown | typeof NOT_REMEMBERED {
  try {
    return JSON.parse(line,) as unknown;
  }
  catch (error) {
    void caughtValueText(error,);
    return NOT_REMEMBERED;
  }
}

/**
 Reads one remembered run out of one line's value.

 @param value - the value the line parsed to

 @returns the remembered run, or {@link NOT_REMEMBERED} when its fields are absent or of another kind

 @example
 ```ts
 const run = rememberedRunOfValue({ value: { folder: 'a-1', stamp: '1:2:3', totalMilliseconds: 1, lengthCountsAsWork: true, closedMilliseconds: [] }, });
 ```
 */
function rememberedRunOfValue({
  value,
}: {
  readonly value: unknown;
}): { readonly name: string; readonly run: RememberedRun; } | typeof NOT_REMEMBERED {
  if (!isRecord(value,)) {
    return NOT_REMEMBERED;
  }
  /**
   The run folder's name, which keys the record.
   */
  const { folder, } = value;
  /**
   The summary's stamp.
   */
  const { stamp, } = value;
  /**
   The run's length.
   */
  const { totalMilliseconds, } = value;
  /**
   Whether the length is evidence.
   */
  const { lengthCountsAsWork, } = value;
  /**
   The run's ended call durations.
   */
  const { closedMilliseconds, } = value;
  if (((typeof folder) !== 'string') || (folder === '') || ((typeof stamp) !== 'string')) {
    return NOT_REMEMBERED;
  }
  if (((typeof totalMilliseconds) !== 'number') || (!Number.isFinite(totalMilliseconds,))) {
    return NOT_REMEMBERED;
  }
  if ((typeof lengthCountsAsWork) !== 'boolean') {
    return NOT_REMEMBERED;
  }
  if (!Array.isArray(closedMilliseconds,)) {
    return NOT_REMEMBERED;
  }
  /**
   The durations as values of no stated kind until each is checked.
   */
  const entries: readonly unknown[] = closedMilliseconds;
  /**
   The call durations, which are all finite numbers.
   */
  const calls: number[] = [];
  /**
   One entry of the durations array, of any kind until it is checked.
   */
  for (const call of entries) {
    if (((typeof call) !== 'number') || (!Number.isFinite(call,))) {
      return NOT_REMEMBERED;
    }
    calls.push(call,);
  }
  return {
    name: folder,
    run: {
      stamp,
      numbers: {
        totalMilliseconds,
        lengthCountsAsWork,
        closedMilliseconds: calls,
      },
    },
  };
}

/**
 Reads the memory file's text into the runs it remembers, or nothing remembered when its format or any line is wrong.

 @param text - what the memory file holds

 @returns the remembered runs, and whether the whole file was valid

 @example
 ```ts
 const { runs, valid } = rememberedRunsOfText({ text: await readFile(file, 'utf8'), });
 ```
 */
function rememberedRunsOfText({ text, }: { readonly text: string },): ReadMemory {
  /**
   The file's lines, without the empty piece after its final line feed.
   */
  const lines = text.split('\n',);
  if (lines.at(-1,) === '') {
    lines.pop();
  }
  /**
   The format line's value.
   */
  const first = parsedJsonLine({ line: lines.shift() ?? '', },);
  if (!isRecord(first,) || ((typeof first.format) !== 'number') || (first.format !== FORMAT_NUMBER)) {
    return {
      runs: new Map(),
      valid: false,
    };
  }
  /**
   The runs read from the lines so far.
   */
  const runs = new Map<string, RememberedRun>();
  for (const line of lines) {
    if (line === '') {
      return {
        runs: new Map(),
        valid: false,
      };
    }
    /**
     The line's value.
     */
    const value = parsedJsonLine({ line, },);
    if ((typeof value) === 'symbol') {
      return {
        runs: new Map(),
        valid: false,
      };
    }
    /**
     The remembered run the line holds.
     */
    const remembered = rememberedRunOfValue({ value, },);
    if ((typeof remembered) === 'symbol') {
      return {
        runs: new Map(),
        valid: false,
      };
    }
    runs.set(
      remembered.name,
      remembered.run,
    );
  }
  return {
    runs,
    valid: true,
  };
}

/**
 The text of the memory file for the remembered runs, with the format line first and one line per run in folder name order.

 @param runs - the remembered runs, keyed by folder name

 @returns the file's text

 @example
 ```ts
 const text = textOfRememberedRuns({ runs: new Map(), });
 ```
 */
function textOfRememberedRuns({ runs, }: { readonly runs: ReadonlyMap<string, RememberedRun> },): string {
  /**
   The file's lines, starting with the format line.
   */
  const lines: string[] = [JSON.stringify({ format: FORMAT_NUMBER, },),];
  for (const name of [...runs.keys(),].toSorted()) {
    /**
     The remembered run of that folder name.
     */
    const remembered = runs.get(name,);
    if (remembered === undefined) {
      continue;
    }
    lines.push(JSON.stringify({
      folder: name,
      stamp: remembered.stamp,
      totalMilliseconds: remembered.numbers.totalMilliseconds,
      lengthCountsAsWork: remembered.numbers.lengthCountsAsWork,
      closedMilliseconds: remembered.numbers.closedMilliseconds,
    },),);
  }
  return `${lines.join('\n',)}\n`;
}

/**
 Reads a text file, or answers no text when it is missing or cannot be read.

 @param path - the file to read

 @returns its text, absent when it could not be read

 @example
 ```ts
 const { text } = await textOfFileOrNothing({ path: '/runs/.finished-evidence.json', });
 ```
 */
async function textOfFileOrNothing({ path, }: { readonly path: string },): Promise<{ readonly text?: string }> {
  try {
    return { text: await readFile(
      path,
      'utf8',
    ), };
  }
  catch (error) {
    // A missing, unreadable or damaged memory file is nothing remembered, and the evidence is read from the runs folder.
    void caughtValueText(error,);
    return {};
  }
}

/**
 The hidden memory file that sits beside a runs folder, so the runs folder itself holds only run folders.

 @param runsFolder - folder the driver writes one run folder per run into

 @returns the memory file's path in the runs folder's parent

 @example
 ```ts
 const file = evidenceCacheFileOf({ runsFolder: '/runs', });
 ```
 */
function evidenceCacheFileOf({ runsFolder, }: { readonly runsFolder: string },): string {
  /**
   The runs folder as an absolute path, so its parent is a folder a writer can name.
   */
  const absolute = resolve(runsFolder,);
  return join(
    dirname(absolute,),
    `.${basename(absolute,)}-finished-evidence.json`,
  );
}

//endregion Reading and writing the memory file

//region Reading the evidence

/**
 Reads the numbers the evidence takes from one changed run, through its summary and its feed.

 @param runsFolder - folder the driver writes one run folder per run into

 @param name - the run folder's name

 @param closedCallTimes - how the feed's ended call durations are read

 @returns the run's numbers, absent when its summary is not usable evidence

 @throws whatever reading the summary or feed gave other than a missing one

 @example
 ```ts
 const numbers = await numbersOfOneRunIn({ runsFolder: '/runs', name: 'a-1', closedCallTimes: closedCallTimesIn });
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
   The finished run the folder's summary names, absent when its summary is missing or says nothing usable.
   */
  const { run: finished, } = await finishedRunOfFolder({ folder: join(
    runsFolder,
    name,
  ), },);
  if (finished === undefined) {
    return {};
  }
  return {
    numbers: {
      totalMilliseconds: finished.totalMilliseconds,
      lengthCountsAsWork: finished.lengthCountsAsWork,
      closedMilliseconds: await closedCallTimes(join(
        runsFolder,
        name,
      ),),
    },
  };
}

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
    ? { runs: new Map(), valid: false, }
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
    const held = memory.runs.get(name,);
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
  if ((previous.text === undefined) || (!memory.valid) || (text !== previous.text)) {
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
  return evidenceOfFinishedRunNumbers({ runs: [...runs.values(),].map(function numbersOf(run,) {
    return run.numbers;
  },), },);
}

/**
 The evidence of a runs folder, read from the per-run memory file and the runs that changed, with the direct reader as fallback.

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
