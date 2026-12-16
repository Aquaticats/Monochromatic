// The watcher's own files: an append-only log for findings, a JSON file carrying the boot's baselines,
// and the heartbeat the next start reads.
//
// Every write goes to a temporary name in the same folder and is renamed over the target, so a power cut
// leaves either the old file or the new one and never half of either.

import { randomUUID, } from 'node:crypto';
import {
  appendFile,
  mkdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';
import { STATE_DIR_MODE, } from './constants.ts';
import {
  found,
  isMissingFile,
  NOT_FOUND,
  type Found,
} from './found.ts';

/**
 Reports a file that is there and could not be read, which is a different fact from one that is absent.
 */
export type Unreadable = (error: unknown) => void;

/**
 Writes a JSON file, replacing it in one rename.
 
 @param path - the file to write
 
 @param value - the value to serialize
 
 @example
 ```ts
 await writeJsonAtomic({ path: stateFile, value: state, },);
 ```
 */
export async function writeJsonAtomic({
  path,
  value,
}: Readonly<{
  path: string;
  value: unknown;
}>): Promise<void> {
  /**
   The file beside the target that is renamed over it, so a reader never sees half a write.
   The name is this write's own.
   The watcher's heartbeat loop and its counter loop both write the heartbeat,
   and while every write shared one name the first rename took away the file the second was about to rename,
   which ended the watcher on `ENOENT` five times on 2026-11-30.
   */
  const temporary = `${path}.${randomUUID()}.new`;
  try {
    await writeFile(
      temporary,
      `${JSON.stringify(
        value,
        undefined,
        2,
      )}\n`,
      'utf8',
    );
    await rename(
      temporary,
      path,
    );
  } catch (error) {
    // A write that failed leaves no file of its own behind; one the process is ended inside still does.
    await rm(
      temporary,
      { force: true, },
    );
    throw error;
  }
}

/**
 Reads a JSON file, treating an absent one as nothing to carry over.
 
 @param path - the file to read
 
 @param onUnreadable - told about a file that is there and could not be read or parsed
 
 @returns the parsed value, or the absence when there is none to read

 @example
 ```ts
 const state = await readJson({ path: stateFile, onUnreadable: (error) => { l.warn(String(error)); }, },);
 ```
 */
export async function readJson<T,>({
  path,
  onUnreadable,
}: Readonly<{
  path: string;
  onUnreadable: Unreadable;
}>): Promise<Found<T>> {
  try {
    /**
     The file's text, before it is parsed.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- JSON.parse returns `any`; the caller names the type it wrote with writeJsonAtomic, and a value of another shape is answered by the `Found` fields the caller checks.
    return found(JSON.parse(text,) as T,);
  } catch (error) {
    if (isMissingFile(error,)) return NOT_FOUND;
    onUnreadable(error,);
    return NOT_FOUND;
  }
}

/**
 Appends one JSON object as a line, creating the file when it is the first.
 
 @param path - the log to append to
 
 @param value - the object to serialize
 
 @example
 ```ts
 await appendJsonLine({ path: matchesLog, value: finding, },);
 ```
 */
export async function appendJsonLine({
  path,
  value,
}: Readonly<{
  path: string;
  value: unknown;
}>): Promise<void> {
  await appendFile(
    path,
    `${JSON.stringify(value,)}\n`,
    'utf8',
  );
}

/**
 Reads an append-only JSON-lines log, skipping lines that do not parse.
 
 @param path - the log to read
 
 @param onUnreadable - told about a log that is there and could not be read
 
 @param onTornLine - told about a line that did not parse, which a power cut leaves
 
 @returns the objects that parsed, in the order they were written

 @example
 ```ts
 const findings = await readJsonLines({ path: matchesLog, onUnreadable, onTornLine, },);
 ```
 */
export async function readJsonLines<T,>({
  path,
  onUnreadable,
  onTornLine,
}: Readonly<{
  path: string;
  onUnreadable: Unreadable;
  onTornLine: Unreadable;
}>): Promise<readonly T[]> {
  try {
    /**
     The whole log, one object per line.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    /**
     The objects that parsed.
     */
    const values: T[] = [];
    for (const line of text.split('\n',)) {
      if (line.trim() === '') continue;
      try {
        // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- JSON.parse returns `any`; every line was written by appendJsonLine with the caller's own type.
        values.push(JSON.parse(line,) as T,);
      } catch (error) {
        // A line torn by a power cut is dropped and reported; the finding it held is still in the journal
        // it came from, and the next start reads that again.
        onTornLine(error,);
      }
    }
    return values;
  } catch (error) {
    if (isMissingFile(error,)) return [];
    onUnreadable(error,);
    return [];
  }
}

/**
 Creates a file's folder, private to the account, before anything is written into it.
 
 @param path - a file path whose folder must exist
 
 @example
 ```ts
 await ensureParentFolder(matchesLog,);
 ```
 */
export async function ensureParentFolder(path: string,): Promise<void> {
  await mkdir(
    dirname(path,),
    {
      recursive: true,
      mode: STATE_DIR_MODE,
    },
  );
}
