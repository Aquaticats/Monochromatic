/**
 The file beside a runs folder that remembers what the evidence takes from each finished run, one line per run after a format line.

 Its first line is `{"format":1}`. Each line after holds one run folder's name, the stamp of its `summary.json`, its total length,
 whether that length counts as work and its ended call durations. A file of another format, a damaged line or an unreadable file
 counts as nothing remembered.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  resolve,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { FinishedRunNumbers, } from './overdue-limits.ts';
import { isRecord, } from './read-pi-fields.ts';

//region Constants

/**
 The number the file's format line carries, which another format is no memory at all.
 */
const FORMAT_NUMBER = 1;

/**
 What a value that does not hold a remembered run answers, as its own symbol so no record can be mistaken for it.
 */
const NOT_REMEMBERED: unique symbol = Symbol('value does not hold a remembered finished run',);

//endregion Constants

//region Types

/**
 One finished run as the memory file remembers it: the summary stamp its numbers were read at, and the numbers themselves.
 */
export type RememberedRun = {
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
 What reading the memory file answered: the runs it holds, and whether the file was the format this code writes.
 */
export type ReadMemory = {
  /**
   The remembered runs, keyed by folder name, empty when the file was not valid.
   */
  readonly runs: Map<string, RememberedRun>;

  /**
   Whether the file held this format and every line was valid.
   */
  readonly valid: boolean;
};

/**
 What one memory line's value answered: the run folder's name and remembered run, or the symbol of a line that holds none.
 */
type RememberedAnswer = {
  /**
   The run folder's name.
   */
  readonly name: string;

  /**
   The remembered run.
   */
  readonly run: RememberedRun;
} | typeof NOT_REMEMBERED;

/**
 What one parsed line answered: its value, or that it is no JSON.
 */
type ParsedLine =
  | {
    readonly ok: true;
    readonly value: unknown;
  }
    | { readonly ok: false };

//endregion Types

//region Reading the memory file

/**
 The answer for a file that holds no valid memory of this format.

 @returns the memory answer with no runs and the invalid-file flag

 @example
 ```ts
 const memory = emptyMemory();
 ```
 */
export function emptyMemory(): ReadMemory {
  return {
    runs: new Map(),
    valid: false,
  };
}

/**
 Parses one line of JSON, or says it is no JSON.

 @param line - one line of the memory file

 @returns the parsed value, or that the line is no JSON

 @example
 ```ts
 const parsed = parsedJsonLine({ line: '{"format":1}', });
 ```
 */
function parsedJsonLine({ line, }: { readonly line: string },): ParsedLine {
  try {
    return {
      ok: true,
      value: JSON.parse(line,) as unknown,
    };
  }
  catch (error) {
    void caughtValueText(error,);
    return { ok: false, };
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
function rememberedRunOfValue({ value, }: { readonly value: unknown },): RememberedAnswer {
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
  if ((typeof folder) !== 'string') {
    return NOT_REMEMBERED;
  }
  if (folder === '') {
    return NOT_REMEMBERED;
  }
  if ((typeof stamp) !== 'string') {
    return NOT_REMEMBERED;
  }
  if ((typeof totalMilliseconds) !== 'number') {
    return NOT_REMEMBERED;
  }
  if (!Number.isFinite(totalMilliseconds,)) {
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
  for (const call of entries) {
    if ((typeof call) !== 'number') {
      return NOT_REMEMBERED;
    }
    if (!Number.isFinite(call,)) {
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
 const memory = rememberedRunsOfText({ text: '{"format":1}\n', });
 ```
 */
export function rememberedRunsOfText({ text, }: { readonly text: string },): ReadMemory {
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
  if (!first.ok) {
    return emptyMemory();
  }
  if (!isRecord(first.value,)) {
    return emptyMemory();
  }
  /**
   The format number the first line names.
   */
  const { format, } = first.value;
  if ((typeof format) !== 'number') {
    return emptyMemory();
  }
  if (format !== FORMAT_NUMBER) {
    return emptyMemory();
  }
  /**
   The runs read from the lines so far.
   */
  const runs = new Map<string, RememberedRun>();
  for (const line of lines) {
    if (line === '') {
      return emptyMemory();
    }
    /**
     The line's value.
     */
    const value = parsedJsonLine({ line, },);
    if (!value.ok) {
      return emptyMemory();
    }
    /**
     The remembered run the line holds.
     */
    const remembered = rememberedRunOfValue({ value: value.value, },);
    if ((typeof remembered) === 'symbol') {
      return emptyMemory();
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
export function textOfRememberedRuns({ runs, }: { readonly runs: ReadonlyMap<string, RememberedRun> },): string {
  /**
   The file's lines, starting with the format line.
   */
  const lines: string[] = [JSON.stringify({ format: FORMAT_NUMBER, },),];
  /**
   The run folder names, in sorted order.
   */
  const names = [...runs.keys(),].toSorted();
  for (const name of names) {
    /**
     The remembered run of that folder name.
     */
    const remembered = runs.get(name,);
    if (remembered === undefined) {
      continue;
    }
    /**
     The numbers the evidence takes from that run.
     */
    const { numbers } = remembered;
    /**
     The run's length, whether it is work, and its call durations.
     */
    const {
      totalMilliseconds,
      lengthCountsAsWork,
      closedMilliseconds,
    } = numbers;
    lines.push(JSON.stringify({
      folder: name,
      stamp: remembered.stamp,
      totalMilliseconds,
      lengthCountsAsWork,
      closedMilliseconds,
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
export async function textOfFileOrNothing({ path, }: { readonly path: string },): Promise<{ readonly text?: string }> {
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
export function evidenceCacheFileOf({ runsFolder, }: { readonly runsFolder: string },): string {
  /**
   The runs folder as an absolute path, so its parent is a folder a writer can name.
   */
  const absolute = resolve(runsFolder,);
  return join(
    dirname(absolute,),
    `.${basename(absolute,)}-finished-evidence.json`,
  );
}

//endregion Reading the memory file
