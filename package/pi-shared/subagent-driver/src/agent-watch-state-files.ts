/**
 The files a session's agent watch reads and writes in its state folder: the keys of the runs the session started, the keys it
 handled or left for a merge, and what the watch has already told about silence, spinning programs and turn-cap send-backs.

 The names are `wait-leaving-out-the-ended.py`'s own, so a session switching over reads the files it already holds.

 @module
 */

import {
  mkdir,
  rename,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { pid, } from 'node:process';
import { errorCodeOf, } from './error-code-of.ts';
import {
  NotAnOrdinaryFileError,
  readOrdinaryFile,
} from './read-ordinary-file.ts';
import { isRecord, } from './read-pi-fields.ts';
import { wordsInProse, } from './words-of-a-text.ts';

/**
 The code the operating system gives a missing path.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 No word file is there yet, as a symbol so no file's words can be mistaken for one.
 */
const NO_WORD_FILE: unique symbol = Symbol('word file that is not there yet');

/**
 No JSON state is there yet, as a symbol so no state can be mistaken for one.
 */
const NO_JSON_STATE: unique symbol = Symbol('state file that is not there yet');

/**
 The file holding one key a line for each run the session started.
 */
export const KEYS_FILE_NAME = 'keys.txt';

/**
 The file holding the keys the session has handled, each naming the run folder it handled when it names one.
 */
export const HANDLED_FILE_NAME = 'handled.txt';

/**
 The separator between a handled entry's key and the run folder the entry names, on one line of `handled.txt`.
 */
export const HANDLED_RUN_SEPARATOR = '\t';

/**
 One entry of `handled.txt`: the key or run name it holds, and the run folder whose end it handled when it names one.
 */
export type HandledEntry = {
  /**
   The key or run name the entry leaves out of the watch's ended lines.
   */
  readonly key: string;

  /**
   The run folder the entry handled, or absent for a legacy entry that names only the key.
   */
  readonly runFolder?: string;
};

/**
 The file holding the keys of rounds that ended and whose branches are not merged yet.
 */
export const ENDED_NOT_MERGED_FILE_NAME = 'ended-and-not-merged-yet.txt';

/**
 The file holding when each silent agent was last named.
 */
export const SILENT_TOLD_FILE_NAME = 'silent-told.json';

/**
 The file holding the programs the watch has already named as spinning.
 */
export const SPINNING_TOLD_FILE_NAME = 'spinning-told.json';

/**
 The file holding, for each run name, the attempt a turn-cap send-back was sent from.
 */
export const SENT_BACK_ON_TURN_CAP_FILE_NAME = 'sent-back-on-turn-cap.json';

/**
 Reads one state file's path in a state folder.

 @param folder - the folder holding the session's state files

 @param name - the file's name

 @returns the file's path

 @example
 ```ts
 const file = stateFileIn({ folder: '/state', name: KEYS_FILE_NAME },);
 ```
 */
export function stateFileIn({
  folder,
  name,
}: {
  readonly folder: string;
  readonly name: string;
},): string {
  return join(
    folder,
    name,
  );
}

/**
 How one of the watch's state files is read, which a test replaces with a slow or failing read.

 @param file - the state file's path

 @returns the file's text

 @example
 ```ts
 const text = await readStateFile('/state/keys.txt');
 ```
 */
export type ReadStateFile = (file: string) => Promise<string>;

/**
 Reads a word file's text, or {@link NO_WORD_FILE} when it is not there yet.

 @param file - the word file's path

 @param read - how the file is read, which a test replaces

 @returns its text, or the symbol

 @example
 ```ts
 const text = await wordFileTextOf('/state/keys.txt',);
 ```
 */
async function wordFileTextOf(file: string, read: ReadStateFile = readOrdinaryFile,): Promise<string | typeof NO_WORD_FILE> {
  try {
    return await read(file,);
  }
  catch (error) {
    // A keys or handled file the session has not written yet holds no key.
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (error instanceof NotAnOrdinaryFileError)) {
      return NO_WORD_FILE;
    }
    throw error;
  }
}

/**
 Reads the words of one state file, one line at a time and with any run of whitespace between them.

 @param file - the word file's path

 @returns its words, or none for a file that is not there yet

 @example
 ```ts
 const keys = await wordsOfStateFile('/state/keys.txt',);
 ```
 */
export async function wordsOfStateFile(file: string, read: ReadStateFile = readOrdinaryFile,): Promise<readonly string[]> {
  /**
   The file's text, or nothing for a file not written yet.
   */
  const text = await wordFileTextOf(file, read,);
  if (text === NO_WORD_FILE) {
    return [];
  }
  return wordsInProse(text,);
}

/**
 Reads one state line's key, taking the key before the handled entry's separator when the line names a run folder.

 @param line - one line of a state file

 @returns the key or run name the line starts with

 @example
 ```ts
 const key = keyInStateLine('copy-route\tcopy-route-1',);
 ```
 */
export function keyInStateLine(line: string,): string {
  /**
   The line without the whitespace around it.
   */
  const trimmed = line.trim();
  /**
   Where the handled entry's run folder starts.
   */
  const separator = trimmed.indexOf(HANDLED_RUN_SEPARATOR,);
  return (separator === (-1)) ? trimmed : trimmed.slice(
    0,
    separator,
  )
    .trim();
}

/**
 Makes one handled entry's line: the key alone for a legacy entry, or the key and the run folder it handled.

 @param key - the key or run name the entry leaves out

 @param runFolder - the run folder the entry handled, when it names one

 @returns the line without its newline

 @example
 ```ts
 const line = handledEntryLineOf({ key: 'copy-route', runFolder: 'copy-route-1', },);
 ```
 */
export function handledEntryLineOf({
  key,
  runFolder,
}: {
  readonly key: string;
  readonly runFolder?: string;
},): string {
  return (runFolder === undefined) ? key : `${key}${HANDLED_RUN_SEPARATOR}${runFolder}`;
}

/**
 Reads the entries of `handled.txt`, each naming a key and, for an entry written since runs were named, the run folder it
 handled. Legacy lines that hold several keys separated by whitespace are kept word by word.

 @param file - the handled file's path

 @returns the entries, or none for a file that is not there yet

 @example
 ```ts
 const entries = await handledEntriesOf('/state/handled.txt',);
 ```
 */
export async function handledEntriesOf(file: string, read: ReadStateFile = readOrdinaryFile,): Promise<readonly HandledEntry[]> {
  /**
   The file's text, or nothing for a file not written yet.
   */
  const text = await wordFileTextOf(file, read,);
  if (text === NO_WORD_FILE) {
    return [];
  }
  /**
   The entries found so far.
   */
  const entries: HandledEntry[] = [];
  for (const line of text.split('\n',)) {
    /**
     The line without the whitespace around it.
     */
    const trimmed = line.trim();
    if (trimmed === '') {
      continue;
    }
    /**
     Where the handled entry's run folder starts.
     */
    const separator = trimmed.indexOf(HANDLED_RUN_SEPARATOR,);
    if (separator !== (-1)) {
      /**
       The key before the separator.
       */
      const key = trimmed.slice(
        0,
        separator,
      )
        .trim();
      /**
       The run folder after the separator.
       */
      const runFolder = trimmed.slice(separator + 1,)
        .trim();
      if (key === '') {
        continue;
      }
      if (runFolder === '') {
        entries.push({ key, },);
      }
      else {
        entries.push({
          key,
          runFolder,
        },);
      }
      continue;
    }
    for (const key of wordsInProse(trimmed,)) {
      entries.push({ key, },);
    }
  }
  return entries;
}

/**
 Reads a JSON state file's text, or {@link NO_JSON_STATE} when it is not there yet.

 @param file - the state file's path

 @returns the text, or the symbol

 @example
 ```ts
 const text = await jsonStateTextOf('/state/silent-told.json',);
 ```
 */
async function jsonStateTextOf(file: string, read: ReadStateFile = readOrdinaryFile,): Promise<string | typeof NO_JSON_STATE> {
  try {
    return await read(file,);
  }
  catch (error) {
    // A state file the watch has not written yet holds no state.
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (error instanceof NotAnOrdinaryFileError)) {
      return NO_JSON_STATE;
    }
    throw error;
  }
}

/**
 Reads one JSON state file's text, or answers the caller's empty state text for a file that is not there yet.

 @param file - the state file's path

 @param empty - the empty state a missing file answers with

 @returns the state's text

 @example
 ```ts
 const shown = await jsonStateOf({ file: '/state/silent-told.json', empty: '{}' },);
 ```
 */
export async function jsonStateOf({
  file,
  empty,
  read = readOrdinaryFile,
}: {
  readonly file: string;
  readonly empty: string;
  readonly read?: ReadStateFile;
},): Promise<string> {
  /**
   The file's text, or nothing for a file not written yet.
   */
  const text = await jsonStateTextOf(file, read,);
  return (text === NO_JSON_STATE) ? empty : text;
}

/**
 Reads the times each silent agent was last named at.

 @param file - the silent-told file's path

 @returns the epoch seconds by run name, with anything else the file held left out

 @example
 ```ts
 const told = await silentToldOf('/state/silent-told.json',);
 ```
 */
export async function silentToldOf(file: string, read: ReadStateFile = readOrdinaryFile,): Promise<Readonly<Record<string, number>>> {
  /**
   The file's JSON text.
   */
  const shown = await jsonStateOf({
    file,
    empty: '{}',
    read,
  },);
  return parsedNumberRecordOf({
    shown,
    integers: false,
  },);
}

/**
 Reads the programs the watch has already named as spinning.

 @param file - the spinning-told file's path

 @returns the program entries, each `pid comm`

 @example
 ```ts
 const told = await spinningToldOf('/state/spinning-told.json',);
 ```
 */
export async function spinningToldOf(file: string, read: ReadStateFile = readOrdinaryFile,): Promise<readonly string[]> {
  /**
   The file's JSON text.
   */
  const shown = await jsonStateOf({
    file,
    empty: '[]',
    read,
  },);
  return parsedStringListOf(shown,);
}

/**
 Reads, for each run name, the attempt a turn-cap send-back was sent from.

 @param file - the sent-back-on-turn-cap file's path

 @returns the attempt number by run name, with anything else the file held left out

 @example
 ```ts
 const sent = await sentBackOnTurnCapOf('/state/sent-back-on-turn-cap.json',);
 ```
 */
export async function sentBackOnTurnCapOf(file: string, read: ReadStateFile = readOrdinaryFile,): Promise<Readonly<Record<string, number>>> {
  /**
   The file's JSON text.
   */
  const shown = await jsonStateOf({
    file,
    empty: '{}',
    read,
  },);
  return parsedNumberRecordOf({
    shown,
    integers: true,
  },);
}

/**
 Reads a JSON object of numbers, with anything else left out, or an empty object for text that is not one.

 @param shown - the JSON text

 @param integers - whether only whole numbers are kept

 @returns the numbers by key

 @example
 ```ts
 const told = parsedNumberRecordOf('{"a":1}', { integers: false },);
 ```
 */
function parsedNumberRecordOf({
  shown,
  integers,
}: {
  readonly shown: string;
  readonly integers: boolean;
},): Record<string, number> {
  try {
    /**
     What the text holds.
     */
    const parsed: unknown = JSON.parse(shown,);
    if (!isRecord(parsed,)) {
      return {};
    }
    /**
     The numbers found so far.
     */
    const numbers: Record<string, number> = {};
    for (const [name, value,] of Object.entries(parsed,)) {
      if (((typeof value) === 'number') && Number.isFinite(value,)
        && ((!integers) || Number.isInteger(value,))) {
        numbers[name] = value;
      }
    }
    return numbers;
  }
  catch (_error: unknown) {
    // A state file cut halfway holds no state this watch wrote.
    return {};
  }
}

/**
 Reads a JSON list of strings, with anything else left out, or an empty list for text that is not one.

 @param shown - the JSON text

 @returns the strings

 @example
 ```ts
 const told = parsedStringListOf('["12 node"]',);
 ```
 */
function parsedStringListOf(shown: string,): readonly string[] {
  try {
    /**
     What the text holds.
     */
    const parsed: unknown = JSON.parse(shown,);
    if (!Array.isArray(parsed,)) {
      return [];
    }
    return parsed.filter(function isAString(entry,): entry is string {
      return (typeof entry) === 'string';
    },);
  }
  catch (_error: unknown) {
    // A state file cut halfway holds no state this watch wrote.
    return [];
  }
}

/**
 Writes a JSON state file whole, by renaming a file beside it into place.

 @param file - the state file's path

 @param value - the JSON value to write

 @example
 ```ts
 await writeJsonStateWhole({ file: '/state/silent-told.json', value: { a: 1 }, },);
 ```
 */
export async function writeJsonStateWhole({
  file,
  value,
}: {
  readonly file: string;
  readonly value: unknown;
},): Promise<void> {
  await mkdir(
    dirname(file,),
    { recursive: true, },
  );
  /**
   The file written beside the state file, so no reader sees half of it.
   */
  const candidate = `${file}.${String(pid,)}`;
  await writeFile(
    candidate,
    JSON.stringify(value,),
    { encoding: 'utf8', },
  );
  await rename(
    candidate,
    file,
  );
}
