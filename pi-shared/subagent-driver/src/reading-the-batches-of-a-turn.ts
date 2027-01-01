/**
 Reads the batch lists and run folders of one turn that starts batches in order: the files a batch name names, the rounds a list
 holds, and how many run folders a round has now.

 `start-batches-in-turn-and-say-which-rounds-did-not-start.ts` uses these beside its option handling and its turn loop.

 @module
 */

import {
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import {
  batchListPatternOf,
  batchListsCarrying,
} from './name-of-a-batch-list.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 A command line this command cannot use.
 */
export class BatchTurnOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'BatchTurnOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw batchTurnOptionsErrorOf('--most-rounds-at-once must be a number above zero;',);
 ```
 */
export function batchTurnOptionsErrorOf(message: string,): Error {
  return new BatchTurnOptionsError(message,);
}

/**
 Reads a file's text, and refuses in one line when it cannot be read.

 @param file - the file's path

 @returns its text

 @throws BatchTurnOptionsError when the file cannot be read

 @example
 ```ts
 const text = await textOfFile({ file: '/runs/batch-of-2026-12-07-a.json' },);
 ```
 */
export async function textOfFile({ file, }: { readonly file: string },): Promise<string> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  }
  catch (error) {
    throw new BatchTurnOptionsError(
      `${file} cannot be read (${String(error,)}), so nothing could be started from it.`,
    );
  }
}

/**
 Reads the entries of a folder, of which there are none when the folder is not there.

 @param folder - the folder

 @returns its entries' names

 @example
 ```ts
 const names = await entriesOf({ folder: '/runs' },);
 ```
 */
export async function entriesOf({ folder, }: { readonly folder: string },): Promise<readonly string[]> {
  try {
    return await readdir(folder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') {
      return [];
    }
    throw error;
  }
}

/**
 Reads the batch list one batch name names, among the runs folder's entries.

 The day a list was written on is no part of what names its batch, so one list is found by the batch name alone. A name that no list
 carries, or that more than one list carries, refuses the whole call before anything starts: a round started from the wrong list is
 worse than one not started, and a name two days carry is a question only a person can answer.

 @param batch - the batch's name

 @param entries - the runs folder's entries

 @param runsFolder - the folder the runs live in

 @returns the list's path

 @throws BatchTurnOptionsError when no list carries the name, or more than one does

 @example
 ```ts
 const file = batchFileOf({ batch: 'a', entries: ['batch-of-2026-12-07-a.json'], runsFolder: '/runs' },);
 ```
 */
export function batchFileOf({
  batch,
  entries,
  runsFolder,
}: {
  readonly batch: string;
  readonly entries: readonly string[];
  readonly runsFolder: string;
},): string {
  /**
   The lists that carry this batch name, whatever day each was written on.
   */
  const named = batchListsCarrying({
    entries,
    batch,
  },);
  /**
   The one list, when exactly one carries the name.
   */
  const [only] = named;
  if ((named.length === 1) && (only !== undefined)) {
    return join(
      runsFolder,
      only,
    );
  }
  if (named.length === 0) {
    // The sentence is the one this command answered a list that is not there with before it searched by name: what changed is what it
    // names, which is now the shape of every name that carries the batch rather than one day's path.
    throw new BatchTurnOptionsError(
      `${join(
        runsFolder,
        batchListPatternOf({ batch, },),
      )} cannot be read (no file of that name is in ${runsFolder}), so nothing could be started from it.`,
    );
  }
  throw new BatchTurnOptionsError(
    `${String(named.length,)} batch lists carry the batch name ${batch}: ${named.map(function pathOf(name,) {
      return join(
        runsFolder,
        name,
      );
    },)
      .join(', ',)}. One batch name names one list, so nothing was started.`,
  );
}

/**
 Reads the rounds one batch list names.

 @param batchFile - the list's path

 @returns the rounds' names, in the list's order

 @throws BatchTurnOptionsError when the list cannot be read as a list of rounds

 @example
 ```ts
 const rounds = await roundsOf({ batchFile: '/runs/batch-of-2026-12-07-a.json' },);
 ```
 */
export async function roundsOf({ batchFile, }: { readonly batchFile: string },): Promise<readonly string[]> {
  /**
   The list as it was written.
   */
  const shown = await textOfFile({ file: batchFile, },);
  /**
   What the list holds.
   */
  const listed: unknown = JSON.parse(shown,);
  if (!Array.isArray(listed,)) {
    throw new BatchTurnOptionsError(`${batchFile} holds no JSON array of rounds, so nothing could be started from it.`,);
  }
  return listed.map(function nameOf(entry: unknown,) {
    /**
     The round's name, which every list names.
     */
    const name = ((typeof entry) === 'object') && (entry !== null)
      && ('name' in entry) ? entry.name : undefined;
    if ((typeof name) !== 'string') {
      throw new BatchTurnOptionsError(`${batchFile} holds a round that names no name, so nothing could be started from it.`,);
    }
    return name;
  },);
}

/**
 Reads how many run folders one round has now.

 @param name - the round's name

 @param runsFolder - the folder the runs live in

 @returns how many folders in the runs folder are that round's

 @example
 ```ts
 const count = await foldersOf({ name: 'a-round', runsFolder: '/runs' },);
 ```
 */
export async function foldersOf({
  name,
  runsFolder,
}: {
  readonly name: string;
  readonly runsFolder: string;
},): Promise<number> {
  /**
   The runs folder's entries.
   */
  const entries = await entriesOf({ folder: runsFolder, },);
  return entries.filter(function isOfThisRound(entry,) {
    if (!entry.startsWith(`${name}-`,)) {
      return false;
    }
    return isDigitsOnly(entry.slice(name.length + 1,),);
  },)
    .length;
}

/**
 Reads when one round's start-failure log was written, in milliseconds, or zero when it holds none.

 @param name - the round's name

 @param runsFolder - the folder the runs live in

 @returns when the log was written

 @example
 ```ts
 const at = await failedAtOf({ name: 'a-round', runsFolder: '/runs' },);
 ```
 */
export async function failedAtOf({
  name,
  runsFolder,
}: {
  readonly name: string;
  readonly runsFolder: string;
},): Promise<number> {
  /**
   The path of the round's failure log.
   */
  const file = join(
    runsFolder,
    `${name}-start-failure.log`,
  );
  try {
    return (await stat(file,)).mtimeMs;
  }
  catch (error) {
    // A round that left no failure log left none that this start can read as its own.
    if (errorCodeOf(error,) === 'ENOENT') {
      return 0;
    }
    throw error;
  }
}
