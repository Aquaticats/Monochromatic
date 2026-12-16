/**
 The record of a held file's failed starts: the count a pass keeps beside the held file, the reason the launcher gave last, and what a
 pass reads back of it.

 A start that fails leaves its held file where it was, which is what the queue is for, and the pass that follows tries the same batch
 again. The count is what tells a person which entry has been failing and for how long, and it is the whole of what a pass decides
 anything by: no count sets an entry aside, so nothing here compares the count with a bound.

 The count is kept in a dotted file beside the held file, which a pass reading the queue skips, so the queue's own listing is what it
 was and a batch that starts leaves no count behind.

 @module
 */

import {
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  parsedJSON,
  textOfAFile,
} from './text-of-a-file.ts';

//region Constants

/**
 The character a count's name begins with, which no pass reads as a held file.
 */
const DOTTED = '.';

/**
 What a count's name ends with, after the held file's own name.
 */
const FAILED_STARTS_SUFFIX = '.failed-starts';

/**
 What a file is named while it is being written, before it is renamed into place: a name no pass reads, so no reader sees half a
 record.
 */
const WRITING_SUFFIX = '.writing';

/**
 How a record is laid out for the person who reads it.
 */
const RECORD_INDENT = 2;

//endregion Constants

//region The record of failed starts

/**
 What a pass counts of one held file's failed starts.
 */
export type FailedStarts = {
  /**
   The held file's name in the waiting folder.
   */
  readonly file: string;

  /**
   The batch list's name the held file held, so a person who reads the dotted file alone knows which batch has been failing.
   */
  readonly batch: string;

  /**
   How many starts of this entry have failed, this one included.
   */
  readonly failedStarts: number;

  /**
   Why the last of them failed, in the launcher's own words.
   */
  readonly reason: string;
};

/**
 What reading one held file's count said.
 */
export type ReadFailedStarts =
  | {
    /**
     The record of that file's failed starts.
     */
    readonly kind: 'record';

    /**
     The record.
     */
    readonly record: FailedStarts;
  }
    | {
    /**
     No record: this entry's starts have not failed since it was last started.
     */
      readonly kind: 'none';
    }
    | {
    /**
     A record this pass could not read, whose count therefore starts again.
     */
      readonly kind: 'unreadable';

    /**
     What the reading answered.
     */
      readonly why: string;
    };

/**
 The file one held file's failed starts are counted in: a dotted name in the waiting folder, which a pass reading the queue skips.

 @param folder - the waiting folder

 @param file - the held file's name in it

 @returns the count's path

 @example
 ```ts
 const path = failedStartsFileOf({ folder: '/w', file: '98-a-round' },);
 ```
 */
export function failedStartsFileOf({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
}): string {
  return join(
    folder,
    `${DOTTED}${file}${FAILED_STARTS_SUFFIX}`,
  );
}

/**
 Reads a record of failed starts out of a file's content.

 @param content - the file's content

 @returns the record, or why the content is none

 @example
 ```ts
 const read = readsAsFailedStarts({ content: '{"file":"98-a","batch":"a","failedStarts":1,"reason":"Error: no"}' },);
 ```
 */
export function readsAsFailedStarts({ content, }: { readonly content: string },): ReadFailedStarts {
  /**
   What the content holds.
   */
  const parsed = parsedJSON({ text: content, },);
  if ('why' in parsed) {
    return {
      kind: 'unreadable',
      why: parsed.why,
    };
  }
  if (((typeof parsed.value) !== 'object') || (parsed.value === null)) {
    return {
      kind: 'unreadable',
      why: 'its content is no JSON object',
    };
  }
  /**
   The four fields a record of failed starts is read by.
   */
  const written = parsed.value as {
    readonly file?: unknown;
    readonly batch?: unknown;
    readonly failedStarts?: unknown;
    readonly reason?: unknown;
  };
  if (
    ((typeof written.file) !== 'string')
      || ((typeof written.batch) !== 'string')
      || ((typeof written.failedStarts) !== 'number')
      || (!Number.isSafeInteger(written.failedStarts,))
      || (written.failedStarts < 0)
      || ((typeof written.reason) !== 'string')
  ) {
    return {
      kind: 'unreadable',
      why: 'its content names no held file, batch, count and reason',
    };
  }
  return {
    kind: 'record',
    record: {
      file: written.file,
      batch: written.batch,
      failedStarts: written.failedStarts,
      reason: written.reason,
    },
  };
}

/**
 Reads one held file's count of failed starts.

 @param folder - the waiting folder

 @param file - the held file's name in it

 @returns the record, nothing when there is none, or why the file could not be read as one

 @example
 ```ts
 const read = await failedStartsOf({ folder: '/w', file: '98-a-round' },);
 ```
 */
export async function failedStartsOf({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
}): Promise<ReadFailedStarts> {
  /**
   The count's content.
   */
  const shown = await textOfAFile({ path: failedStartsFileOf({
    folder,
    file,
  },), },);
  if (shown.missing === true) {
    return { kind: 'none', };
  }
  if (shown.text === undefined) {
    return {
      kind: 'unreadable',
      why: shown.problem ?? 'its file could not be read',
    };
  }
  return readsAsFailedStarts({ content: shown.text, },);
}

/**
 Writes one held file's count of failed starts, under a name no pass reads and renamed into place, so no reader sees half a record.

 @param folder - the waiting folder

 @param record - what the count and the reason are

 @example
 ```ts
 await wroteFailedStarts({ folder: '/w', record: { file: '98-a', batch: 'a', failedStarts: 1, reason: 'Error: no' } },);
 ```
 */
export async function wroteFailedStarts({
  folder,
  record,
}: {
  readonly folder: string;
  readonly record: FailedStarts;
}): Promise<void> {
  /**
   The count's file.
   */
  const path = failedStartsFileOf({
    folder,
    file: record.file,
  },);
  /**
   The name it is written under, which no pass reads.
   */
  const writing = `${path}${WRITING_SUFFIX}`;
  await writeFile(
    writing,
    `${JSON.stringify(
      record,
      undefined,
      RECORD_INDENT,
    )}\n`,
    'utf8',
  );
  await rename(
    writing,
    path,
  );
}

/**
 Removes one held file's count, which a batch that starts leaves behind it.

 @param folder - the waiting folder

 @param file - the held file's name in it

 @example
 ```ts
 await removedFailedStarts({ folder: '/w', file: '98-a-round' },);
 ```
 */
export async function removedFailedStarts({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
}): Promise<void> {
  await rm(
    failedStartsFileOf({
      folder,
      file,
    },),
    { force: true, },
  );
}

//endregion The record of failed starts

//region The lines a pass prints

/**
 Reads the line a pass prints when it could not read the count of one held file's failed starts.

 @param file - the held file's name

 @param why - what the reading answered

 @returns the line

 @example
 ```ts
 const line = failedStartsUnreadableLineOf({ file: '98-a', why: 'its content is no JSON object' },);
 ```
 */
export function failedStartsUnreadableLineOf({
  file,
  why,
}: {
  readonly file: string;
  readonly why: string;
},): string {
  return `the count of failed starts of the held file ${file} could not be read (${why}), so its count starts again from this pass`;
}

//endregion The lines a pass prints
