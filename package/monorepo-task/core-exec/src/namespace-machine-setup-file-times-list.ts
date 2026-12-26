/**
 Content to time memory of the Namespace cache volume: it records for every tracked checkout file its content id and the
 time that content was first seen, and keeps the watched system library folder as one more entry.

 Imports only `node:` modules, because the action runs right after checkout with the runner's Node and no installed
 dependencies.

 @module
 */

import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Where the list lives and what it holds

/**
 Folder below the runner's home folder, beside the Cargo build folder, whose bind mount keeps the list on the cache
 volume.
 */
export const FILE_TIMES_FOLDER = '.cargo/file-times';

/**
 File inside {@link FILE_TIMES_FOLDER} that holds the list.
 */
const FILE_TIMES_FILE = 'files.json';

/**
 One content and the time it was first seen beside the cache's builds.
 */
export type FileTimeEntry = {
  /**
   The content id: the Git blob id of a tracked file, or the hash of a system folder's entries and their sizes.
   */
  readonly id: string;
  /**
   Milliseconds since the Unix epoch at which this content was first seen beside the cache's builds.
   */
  readonly time: number;
};

/**
 What reading the list found.
 */
export type FileTimesState = {
  /**
   Whether the list was missing, broken or usable.
   */
  readonly kind: 'broken' | 'missing' | 'ok';
  /**
   Path to content id and first-seen time; empty unless the kind is `ok`.
   */
  readonly entries: ReadonlyMap<string, FileTimeEntry>;
};

/**
 Path of the list file below the runner's home folder.

 @param home - The runner's home folder

 @returns Absolute path of the list file

 @example
 ```ts
 fileTimesPathOf('/home/runner'); // '/home/runner/.cargo/file-times/files.json'
 ```
 */
export function fileTimesPathOf(home: string,): string {
  return join(
    home,
    FILE_TIMES_FOLDER,
    FILE_TIMES_FILE,
  );
}

/**
 The error code of a thrown value, such as `ENOENT`, or nothing when it holds none.

 @param error - Thrown value

 @returns Its string error code, if it has one

 @example
 ```ts
 errorCodeOf(Object.assign(new Error('missing'), { code: 'ENOENT' })); // 'ENOENT'
 ```
 */
export function errorCodeOf(error: unknown,): string | undefined {
  if (((typeof error) !== 'object')
    || (error === null)
    || !('code' in error)) {
    return undefined;
  }
  /**
   The code property read from the thrown value.
   */
  const code: unknown = error.code;
  return (typeof code) === 'string' ? code : undefined;
}

/**
 Whether a value is a parsed content-time entry.

 @param value - Parsed JSON value

 @returns Whether it holds a non-empty content id and a whole non-negative time

 @example
 ```ts
 isFileTimeEntry({ id: 'abc', time: 1 }); // true
 ```
 */
function isFileTimeEntry(value: unknown,): value is FileTimeEntry {
  if (((typeof value) !== 'object')
    || (value === null)
    || Array.isArray(value,)) {
    return false;
  }
  /**
   The parsed entry read by property name.
   */
  const record = value as Record<string, unknown>;
  if (((typeof record.id) !== 'string')
    || (record.id === '')) {
    return false;
  }
  return ((typeof record.time) === 'number')
    && Number.isSafeInteger(record.time,)
    && (record.time >= 0);
}

/**
 Parses JSON text, answering its error text as a string when it is not JSON so the caller rejects it as a list.

 @param text - JSON text

 @returns The parsed value, or an error string that is not an object

 @example
 ```ts
 parseJsonTextOf('{'); // SyntaxError text
 ```
 */
function parseJsonTextOf(text: string,): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    return String(error,);
  }
}

/**
 Reads a parsed list of entries, or nothing when its shape is not path to content id and time.

 @param text - The list file's JSON text

 @returns The entries, or nothing when the text is not a valid list

 @example
 ```ts
 parsedFileTimesOf('{}'); // Map()
 ```
 */
function parsedFileTimesOf(text: string,): ReadonlyMap<string, FileTimeEntry> | undefined {
  /**
   The parsed JSON, of any type.
   */
  const parsed: unknown = parseJsonTextOf(text,);
  if (((typeof parsed) !== 'object')
    || (parsed === null)
    || Array.isArray(parsed,)) {
    return undefined;
  }
  /**
   Every parsed entry that passed validation.
   */
  const entries = new Map<string, FileTimeEntry>();
  for (const [path, value,] of Object.entries(parsed,)) {
    if ((path === '')
      || !isFileTimeEntry(value,)) {
      return undefined;
    }
    entries.set(
      path,
      {
        id: value.id,
        time: value.time,
      },
    );
  }
  return entries;
}

/**
 Reads the list file's text, answering nothing when the file is absent.

 @param home - The runner's home folder

 @returns The text, or nothing when there is no list

 @throws When the list exists but reading it fails for a reason other than absence

 @example
 ```ts
 const text = await listTextIfPresent('/home/runner');
 ```
 */
async function listTextIfPresent(home: string,): Promise<string | undefined> {
  try {
    return await readFile(
      fileTimesPathOf(home,),
      'utf8',
    );
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') return undefined;
    throw error;
  }
}

/**
 Reads the list beside the build folder.

 @param home - The runner's home folder

 @returns Missing, broken or the parsed entries

 @throws When the list exists but reading it fails for a reason other than absence

 @example
 ```ts
 const state = await readFileTimes({ home: '/home/runner' });
 ```
 */
export async function readFileTimes({ home, }: { readonly home: string; },): Promise<FileTimesState> {
  /**
   The list file's text, absent when there is no file.
   */
  const text = await listTextIfPresent(home,);
  if (text === undefined) {
    return {
      kind: 'missing',
      entries: new Map(),
    };
  }
  /**
   The entries the text holds.
   */
  const entries = parsedFileTimesOf(text,);
  if (entries === undefined) {
    return {
      kind: 'broken',
      entries: new Map(),
    };
  }
  return {
    kind: 'ok',
    entries,
  };
}

/**
 Writes the list beside the build folder, with entries sorted by path.

 @param home - The runner's home folder

 @param entries - Path to content id and first-seen time

 @example
 ```ts
 await writeFileTimes({ home: '/home/runner', entries: new Map(), });
 ```
 */
export async function writeFileTimes({
  home,
  entries,
}: {
  readonly home: string;
  readonly entries: ReadonlyMap<string, FileTimeEntry>;
},): Promise<void> {
  /**
   Folder holding the list on the cache volume.
   */
  const folder = join(
    home,
    FILE_TIMES_FOLDER,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The entries as an object with sorted keys.
   */
  const object: Record<string, FileTimeEntry> = {};
  for (const path of [...entries.keys(),].toSorted()) {
    /**
     The entry under that path.
     */
    const entry = entries.get(path,);
    if (entry !== undefined) object[path] = entry;
  }
  await writeFile(
    fileTimesPathOf(home,),
    `${JSON.stringify(object,)}\n`,
    'utf8',
  );
}

/**
 Removes the list, as the cache does whenever it clears the build folder.

 @param home - The runner's home folder

 @example
 ```ts
 await clearFileTimes({ home: '/home/runner', });
 ```
 */
export async function clearFileTimes({ home, }: { readonly home: string; },): Promise<void> {
  await rm(
    fileTimesPathOf(home,),
    { force: true, },
  );
}

//endregion
