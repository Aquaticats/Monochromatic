/**
 The record of a held file's failed starts, the file a held batch is set aside in once that count reaches the bound, and what a pass
 reads when a person has put one back.

 A start that fails leaves its held file where it was, which is what the queue is for, and a start that fails at every pass leaves the
 entry at the head of the queue for ever: on 2026-11-14 the filling unit started nothing from 04:00:14 to 08:40:02 while fifty-seven
 entries stood behind one entry whose start failed every time
 (`doc/handover/agents-at-once-on-this-machine.md`). So a pass counts the failed starts of each held file, and once the count reaches
 the bound it moves the entry out of the queue into a folder of set-aside batches, in a file holding the held file's name, the
 batch's name, the reason the launcher gave last, and how many failed starts it took.

 A set-aside batch is not in the queue, so no pass starts it and none holds anything behind it. A person puts one back by moving its
 file into the waiting folder, and a pass that finds a held file whose content is a set-aside record starts that record's batch and
 counts its failed starts from nothing, which is why the record carries the batch's name.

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
 What a pass counts of one held file's failed starts, and what it needs beside the count to set the entry aside or to read it back.
 */
export type FailedStarts = {
  /**
   The held file's name in the waiting folder.
   */
  readonly file: string;

  /**
   The batch list's name the held file held.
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
     No record: this entry's starts have not failed since it was last started or set aside.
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
  await wroteARecord({
    path,
    record,
  },);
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

/**
 Writes one record under a name no pass reads and renames it into place, so a reader never sees half of it.

 @param path - the record's file

 @param record - the record

 @example
 ```ts
 await wroteARecord({ path: '/w/.98-a.failed-starts', record },);
 ```
 */
async function wroteARecord({
  path,
  record,
}: {
  readonly path: string;
  readonly record: FailedStarts;
},): Promise<void> {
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

//endregion The record of failed starts

//region Setting one held file aside

/**
 Sets one held file aside: a file of its own in the folder of set-aside batches, holding its name, the batch's name, the count of
 failed starts and the reason, and then the held file and its count are taken out of the queue.

 The set-aside file is written under a name no reader takes for the set-aside itself and renamed into place, so a pass killed while it
 sets an entry aside leaves either the entry in the queue or the set-aside file whole, never half of either. The held file leaves the
 queue only after the reason is written, so no failure loses the reason a person needs.

 @param waitingFolder - the folder of held batches

 @param setAsideFolder - the folder a set-aside batch's file is written in

 @param record - the held file, the batch, the count and the reason

 @example
 ```ts
 await setAsideAHeldFile({ waitingFolder: '/w', setAsideFolder: '/s', record: { file: '98-a', batch: 'a', failedStarts: 7, reason: 'Error: no' } },);
 ```
 */
export async function setAsideAHeldFile({
  waitingFolder,
  setAsideFolder,
  record,
}: {
  readonly waitingFolder: string;
  readonly setAsideFolder: string;
  readonly record: FailedStarts;
}): Promise<void> {
  await wroteARecord({
    path: setAsideFileOf({
      folder: setAsideFolder,
      file: record.file,
    },),
    record,
  },);
  await rm(
    join(
      waitingFolder,
      record.file,
    ),
    { force: true, },
  );
  await removedFailedStarts({
    folder: waitingFolder,
    file: record.file,
  },);
}

/**
 The file one held batch is set aside in.

 @param folder - the folder of set-aside batches

 @param file - the held file's name the entry had in the waiting folder

 @returns the set-aside file's path

 @example
 ```ts
 const path = setAsideFileOf({ folder: '/s', file: '98-a-round' },);
 ```
 */
export function setAsideFileOf({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
}): string {
  return join(
    folder,
    file,
  );
}

/**
 Reads the batch a held file's content names, which is a set-aside record when a person has put one back into the waiting folder.

 A set-aside file is a record of four fields rather than a batch's name, so a person who moves one back by hand would otherwise hand
 the launcher a JSON object as a batch's name. Its own `batch` field is the name to start, and the count of failed starts it took is
 the record's, not the queue's: an entry put back is one a person chose to try again.

 @param text - the held file's content, as a pass read it

 @returns the batch's name, and whether the content was a set-aside record

 @example
 ```ts
 const { batch } = batchInASetAsideRecord({ text: '{"file":"98-a","batch":"a","failedStarts":7,"reason":"Error: no"}' },);
 ```
 */
export function batchInASetAsideRecord({ text, }: { readonly text: string },): {
  readonly batch: string;
  readonly movedBack?: true;
} {
  /**
   The record the content is, when it is one.
   */
  const read = readsAsFailedStarts({ content: text, },);
  if (read.kind !== 'record') {
    return { batch: text.trim(), };
  }
  return {
    batch: read.record
      .batch,
    movedBack: true,
  };
}

//endregion Setting one held file aside

//region The lines a pass prints

/**
 Reads the line a pass prints when it sets a held file aside.

 @param record - the held file, the batch, the count and the reason

 @param setAsideFolder - the folder the set-aside file was written in

 @returns the line

 @example
 ```ts
 const line = setAsideLineOf({ record: { file: '98-a', batch: 'a', failedStarts: 7, reason: 'Error: no' }, setAsideFolder: '/s' },);
 ```
 */
export function setAsideLineOf({
  record,
  setAsideFolder,
}: {
  readonly record: FailedStarts;
  readonly setAsideFolder: string;
},): string {
  return `SET ASIDE: ${record.batch} (${record.reason}); ${String(record.failedStarts,)} failed start(s) of its file ${record.file}, which is now ${setAsideFileOf({
    folder: setAsideFolder,
    file: record.file,
  },)} with that reason and that count, and nothing starts for it until a person moves it back`;
}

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

/**
 Reads the line a pass prints when a held file holds a set-aside record a person put back into the waiting folder.

 @param file - the held file's name

 @param batch - the batch the record names

 @returns the line

 @example
 ```ts
 const line = setAsideMovedBackLineOf({ file: '98-a', batch: 'a' },);
 ```
 */
export function setAsideMovedBackLineOf({
  file,
  batch,
}: {
  readonly file: string;
  readonly batch: string;
},): string {
  return `the held file ${file} holds a set-aside record, so this pass starts its batch ${batch} again and counts its failed starts from nothing`;
}

//endregion The lines a pass prints
