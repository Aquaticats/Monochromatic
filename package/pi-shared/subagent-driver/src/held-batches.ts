/**
 The queue of held batches: one file per batch in a waiting folder, whose content is the batch list's name, and the folder the
 file moves to once its batch has started.

 The shape is the session's own, in use since 2026-12-01: a file named `<order>-<batch name>` whose content is the batch's name,
 written under a dotted name and renamed into place so a pass never reads half a name. A file that leaves the folder between a
 pass's listing and its start is skipped with a line, because the session may take one out at any time.

 The order is read as a number, not as text: a pass that sorted the names as text took `100-…` before `98-…` and `99-…`, which
 is what the queue held on 2026-12-02.

 @module
 */

import {
  mkdir,
  readdir,
  readFile,
  rename,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 The character between a held file's order and the batch's name.
 */
const ORDER_SEPARATOR = '-';

/**
 The character a name is dotted with while it is being written, which a pass skips.
 */
const DOTTED = '.';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 One held batch, as the waiting folder holds it.
 */
export type HeldBatch = {
  /**
   The file's name in the waiting folder.
   */
  readonly file: string;

  /**
   The batch list's name, which the file's content gives.
   */
  readonly batch: string;

  /**
   The order the file is started in, or nothing when its name carries none.
   */
  readonly order?: number;

  /**
   How long the file has waited, in seconds.
   */
  readonly waitedSeconds: number;
};

/**
 Reads the order a held file's name begins with.

 @param file - the file's name in the waiting folder

 @returns the order in the `order` field, or an object naming none when the name does not begin with a number and the separator

 @example
 ```ts
 const { order } = orderOfHeldFile({ file: '98-a-round', },);
 ```
 */
export function orderOfHeldFile({ file, }: { readonly file: string },): { readonly order?: number } {
  /**
   Where the separator stands in the name.
   */
  const separator = file.indexOf(ORDER_SEPARATOR,);
  if (separator <= 0) {
    return {};
  }
  /**
   The text before it, which every name in this folder writes as a number.
   */
  const written = file.slice(
    0,
    separator,
  );
  return isDigitsOnly(written,)
    ? { order: Number(written,), }
    : {};
}

/**
 Says whether a named entry of the waiting folder is one a pass reads: a dotted name is a file being written, and a name that is
 not a file at all is no held batch.

 @param name - the entry's name

 @returns whether it is a held file

 @example
 ```ts
 const read = isHeldFileName({ name: '98-a-round', },);
 ```
 */
export function isHeldFileName({ name, }: { readonly name: string },): boolean {
  return !name.startsWith(DOTTED,);
}

/**
 Reads the held files of a waiting folder, in the order they are started.

 @param names - the folder's entries


 @param batchNames - the content of each file, by the file's name, which the caller read or a test hands over

 @param waitedSeconds - how long each file has waited, by the file's name

 @returns the held batches, by their order and then their name

 @example
 ```ts
 const held = heldBatchesOf({ names: ['98-a', '7-b'], batchNames: { '98-a': 'a', '7-b': 'b' }, waitedSeconds: {} },);
 ```
 */
export function heldBatchesOf({
  names,
  batchNames,
  waitedSeconds,
}: {
  readonly names: readonly string[];
  readonly batchNames: Readonly<Record<string, string>>;
  readonly waitedSeconds: Readonly<Record<string, number>>;
},): readonly HeldBatch[] {
  return names
    .filter(function isRead(name,) {
      return isHeldFileName({ name, },);
    },)
    .map(function asHeldBatch(file,) {
      /**
       The order the file's name gives.
       */
      const { order, } = orderOfHeldFile({ file, },);
      return {
        file,
        batch: (batchNames[file] ?? '').trim(),
        ...((order === undefined) ? {} : { order, }),
        waitedSeconds: waitedSeconds[file] ?? 0,
      };
    },)
    .toSorted(function byOrderThenName(
      one: Readonly<HeldBatch>,
      other: Readonly<HeldBatch>,
    ) {
      // A file whose name carries no order is started after every file that has one, because a pass cannot tell where it goes
      // and starting it last is the only order that never jumps a held batch.
      if ((one.order ?? Number.POSITIVE_INFINITY) !== (other.order ?? Number.POSITIVE_INFINITY)) {
        return (one.order ?? Number.POSITIVE_INFINITY) - (other.order ?? Number.POSITIVE_INFINITY);
      }
      return one.file
        .localeCompare(other.file,);
    },);
}

/**
 Reads the queue a waiting folder holds now, and makes the folder first when the scratch cleaner removed it.

 @param folder - the waiting folder

 @param nowMilliseconds - the clock the files' age is read from

 @returns the held batches, by their order and then their name

 @throws HeldBatchesError when the folder cannot be listed

 @example
 ```ts
 const held = await heldBatchesIn({ folder: '/home/a/temp/agent/held/waiting', nowMilliseconds: Date.now(), },);
 ```
 */
export async function heldBatchesIn({
  folder,
  nowMilliseconds,
}: {
  readonly folder: string;
  readonly nowMilliseconds: number;
},): Promise<readonly HeldBatch[]> {
  // The day-old cleaner of `~/temp` removes an empty folder whole, because it ages a directory by its access and
  //  modification times only (`man 5 tmpfiles.d`, the age-by default `abcmABM`), and a pass that met no queue file
  //  for a day leaves its folder empty: making it again here keeps that from ending the pass.
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The folder's entries.
   */
  const entries = await readdir(folder,);
  /**
   The content of every held file, by the file's name.
   */
  const batchNames: Record<string, string> = {};
  /**
   How long every held file has waited, by the file's name.
   */
  const waitedSeconds: Record<string, number> = {};
  await Promise.all(entries
    .filter(function isRead(name,) {
      return isHeldFileName({ name, },);
    },)
    .map(async function readOne(name,) {
      /**
       The held file's path.
       */
      const path = join(
        folder,
        name,
      );
      try {
        batchNames[name] = await readFile(
          path,
          'utf8',
        );
        waitedSeconds[name] = Math.max(
          0,
          Math.round((nowMilliseconds - (await stat(path,)).mtimeMs) / MILLISECONDS_PER_SECOND),
        );
      }
      catch (error) {
        // A file that left between the listing and this read is exactly what the caller is told about: it is no held batch, and
        // the pass says so when it finds an empty name.
        if (errorCodeOf(error,) === MISSING_PATH_CODE) {
          return;
        }
        throw error;
      }
    },));
  return heldBatchesOf({
    names: entries,
    batchNames,
    waitedSeconds,
  },);
}

/**
 Reads the name of the batch one held file names, or nothing when the file has left the folder.

 @param folder - the waiting folder

 @param file - the file's name in it

 @returns the batch's name in the `batch` field, or an object naming none when the file is gone

 @example
 ```ts
 const { batch } = await batchNameOfHeldFile({ folder: '/w', file: '98-a', },);
 ```
 */
export async function batchNameOfHeldFile({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
}): Promise<{ readonly batch?: string }> {
  try {
    return {
      batch: (await readFile(
        join(
          folder,
          file,
        ),
        'utf8',
      )).trim(),
    };
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return {};
    }
    throw error;
  }
}

/**
 Writes one held file into the waiting folder, under a dotted name renamed into place, so a pass reads a whole name or none.

 @param folder - the waiting folder

 @param order - the order the batch is started in

 @param batch - the batch list's name, which the file's content gives

 @example
 ```ts
 await holdBatch({ folder: '/w', order: '98', batch: 'a-round', },);
 ```
 */
export async function holdBatch({
  folder,
  order,
  batch,
}: {
  readonly folder: string;
  readonly order: string;
  readonly batch: string;
}): Promise<void> {
  /**
   The file's name, which is the order and the batch's name.
   */
  const name = `${order}${ORDER_SEPARATOR}${batch}`;
  await writeFile(
    join(
      folder,
      `${DOTTED}${name}`,
    ),
    `${batch}\n`,
    'utf8',
  );
  await rename(
    join(
      folder,
      `${DOTTED}${name}`,
    ),
    join(
      folder,
      name,
    ),
  );
}

/**
 Moves one held file into the folder of started batches.

 @param waitingFolder - the folder the held file is in

 @param startedFolder - the folder a started batch's file moves to

 @param file - the file's name

 @example
 ```ts
 await markBatchStarted({ waitingFolder: '/w', startedFolder: '/s', file: '98-a', },);
 ```
 */
export async function markBatchStarted({
  waitingFolder,
  startedFolder,
  file,
}: {
  readonly waitingFolder: string;
  readonly startedFolder: string;
  readonly file: string;
}): Promise<void> {
  await rename(
    join(
      waitingFolder,
      file,
    ),
    join(
      startedFolder,
      file,
    ),
  );
}

/**
 Reads the line a pass prints for a held file that left the folder after the pass listed it.

 @param file - the file's name

 @returns the line

 @example
 ```ts
 const line = heldFileLeftLineOf({ file: '98-a', },);
 ```
 */
export function heldFileLeftLineOf({ file, }: { readonly file: string },): string {
  return `the held file ${file} left the folder after this pass listed it; nothing is started for it`;
}
