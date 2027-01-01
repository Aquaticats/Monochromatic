/**
 Rewrites a batch list, or every batch list under a folder, from the old field `cpu` to `cpuPercent`, replacing each changed file
 whole by a rename and printing one line per file changed or left with why.

 The rename of 2026-12-20 made the old field refused at the next start, so a session with lists already queued carries them over
 with this command before starting them. The reading of one list's entries is `rewriting-the-entries-of-a-batch-list.ts`'s.

 @module
 */

import {
  readFile,
  readdir,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { batchNameOfAList, } from './name-of-a-batch-list.ts';
import {
  NEW_CPU_FIELD,
  OLD_CPU_FIELD,
  rewrittenEntriesOf,
} from './rewriting-the-entries-of-a-batch-list.ts';

/**
 The extension every batch list under a folder carries.
 */
const LIST_EXTENSION = '.json';

/**
 The replacement written to the dotted name before its rename into place, with the process's own number so two writers of one
 folder do not share one temporary name.
 */
const TEMPORARY_SUFFIX = 'rewriting-cpu-percent';

/**
 What rewriting one batch list came to.
 */
export type BatchListRewrite = {
  /**
   The file that was read.
   */
  readonly file: string;

  /**
   Whether the file was rewritten.
   */
  readonly changed: boolean;

  /**
   The line to print about the file.
   */
  readonly line: string;
};

/**
 Reads one batch list's text, or says why it could not be read.

 @param file - the batch list's path

 @returns its text, or the read's refusal in words

 @example
 ```ts
 const read = shownOf({ file: '/runs/a.json', });
 ```
 */
async function shownOf({ file, }: { readonly file: string },): Promise<{
  readonly shown?: string;
  readonly reason?: string;
}> {
  try {
    return { shown: await readFile(
      file,
      'utf8',
    ), };
  }
  catch (error) {
    return { reason: `it could not be read (${String(error,)})`, };
  }
}

/**
 Rewrites one batch list from `cpu` to `cpuPercent`, whole by a rename, and answers the line about it.

 @param file - the batch list's path

 @returns whether the file changed and the line to print

 @example
 ```ts
 const rewritten = await rewriteBatchListAt({ file: '/runs/batch-of-2026-12-20-a.json', });
 ```
 */
export async function rewriteBatchListAt({ file, }: { readonly file: string },): Promise<BatchListRewrite> {
  /**
   The list as it was written, or why it could not be read.
   */
  const read = await shownOf({ file, },);
  if (read.shown === undefined) {
    return {
      file,
      changed: false,
      line: `${file}: left unchanged: ${read.reason ?? 'it could not be read'}`,
    };
  }
  /**
   The rewritten entries or why the list is left as it was.
   */
  const rewritten = rewrittenEntriesOf({ shown: read.shown, },);
  if ('reason' in rewritten) {
    return {
      file,
      changed: false,
      line: `${file}: left unchanged: ${rewritten.reason}`,
    };
  }
  /**
   The dotted name the list is written under before the rename that replaces the file whole.
   */
  const temporary = join(
    dirname(file,),
    `.${basename(file,)}.${String(process.pid,)}.${TEMPORARY_SUFFIX}`,
  );
  try {
    await writeFile(
      temporary,
      `${JSON.stringify(
        rewritten.entries,
        undefined,
        2,
      )}\n`,
      'utf8',
    );
    await rename(
      temporary,
      file,
    );
  }
  catch (error) {
    // The whole list is left as it was; the temporary name is removed so no half-written list stays beside it.
    await rm(
      temporary,
      { force: true, },
    );
    return {
      file,
      changed: false,
      line: `${file}: left unchanged: it could not be written whole (${String(error,)})`,
    };
  }
  /**
   The count in words that reads as one or more.
   */
  const fieldWords = (rewritten.moved === 1) ? 'field' : 'fields';
  return {
    file,
    changed: true,
    line: `${file}: changed ${String(rewritten.moved,)} ${fieldWords} from ${OLD_CPU_FIELD} to ${NEW_CPU_FIELD}`,
  };
}

/**
 Reads the names of a folder's entries, or none when the folder is not there.

 @param folder - the folder to list

 @returns its entries, in sorted order

 @example
 ```ts
 const entries = await folderEntriesIn({ folder: '/runs', });
 ```
 */
async function folderEntriesIn({ folder, }: { readonly folder: string },): Promise<readonly string[]> {
  try {
    return (await readdir(folder,)).toSorted();
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') {
      return [];
    }
    throw error;
  }
}

/**
 Reads every batch list under a folder, in sorted name order, and rewrites each one.

 @param folder - the folder the batch lists live in

 @returns one result per batch list, in name order

 @throws Error when the folder cannot be listed

 @example
 ```ts
 const results = await rewriteBatchListsInFolder({ folder: '/runs', });
 ```
 */
export async function rewriteBatchListsInFolder({ folder, }: { readonly folder: string },): Promise<readonly BatchListRewrite[]> {
  /**
   The folder's entries, or none when the folder is not there.
   */
  const entries = await folderEntriesIn({ folder, },);
  /**
   The entries that are batch lists, which are the ones named `batch-of-<day>-<batch>.json`.
   */
  const lists = entries.filter(function isABatchList(entry,) {
    /**
     The batch name the entry carries, or nothing when the entry is no batch list.
     */
    const named = batchNameOfAList({ entry, },);
    return (named.batch !== undefined) && entry.endsWith(LIST_EXTENSION,);
  },);
  /**
   What rewriting each list came to, in the folder's sorted order.
   */
  const results: BatchListRewrite[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one file is replaced whole before the next is read, so a failure names the one
     list it happened on. See doc/lint/sequential-awaits.md. */
  for (const entry of lists) {
    /**
     The list's path.
     */
    const file = join(
      folder,
      entry,
    );
    results.push(await rewriteBatchListAt({ file, },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return results;
}
