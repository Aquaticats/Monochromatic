/**
 Shared file primitives for answers kept on disk for a while: how one is named
 by digest, whether it is young enough to use, how a whole file is published
 and how one is thrown away.

 The Google Cloud machine types and the AWS offers each keep their own shape
 and rules, and share these primitives so that both keep one file per project
 or profile, never write a partial file, and treat a file another build wrote
 the same way.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { writeCacheFileIntoPlace, } from '../write-cache-file-into-place.ts';

//region Constants

/**
 File mode of a kept answer: read and written by its owner alone.
 */
const OWNER_ONLY_FILE_MODE = 0o600;

//endregion Constants

//region Paths and freshness

/**
 The file one key keeps its answer in, named by the digest of the key and the
 shape of what the file holds, so no account, address or project id is written
 in clear.

 @param dir - folder holding the kept answers

 @param key - project id or profile the answer belongs to

 @param shape - shape number of the file, raised when a record gains a field
 or changes a meaning

 @param stem - fixed words before the digest, empty for none

 @returns the path

 @example
 ```ts
 keptAnswerPath({ dir: '/cache', key: 'a-project', shape: 1 }); // '/cache/<digest>.shape-1.json'
 ```
 */
export function keptAnswerPath({
  dir,
  key,
  shape,
  stem = '',
}: {
  readonly dir: string;
  readonly key: string;
  readonly shape: number;
  readonly stem?: string;
},): string {
  return join(
    dir,
    `${stem}${createHash('sha256',)
      .update(key,)
      .digest('hex',)}.shape-${String(shape,)}.json`,
  );
}

/**
 Whether a kept answer was read recently enough to use, and not after now.

 @param readAt - ISO time the answer was read

 @param now - moment of this read

 @param maxAgeMs - how long the answer may be used

 @returns whether it is younger than the limit and not from the future

 @example
 ```ts
 isKeptAnswerFresh({ maxAgeMs: 60_000, now: new Date('2026-12-25T12:00:30Z'), readAt: '2026-12-25T12:00:00Z' }); // true
 ```
 */
export function isKeptAnswerFresh({
  readAt,
  now,
  maxAgeMs,
}: {
  readonly readAt: string;
  readonly now: Date;
  readonly maxAgeMs: number;
},): boolean {
  /**
   Milliseconds since the answer was read; not a number for an unreadable time.
   */
  const age = now.getTime() - Date.parse(readAt,);
  return (age >= 0) && (age < maxAgeMs);
}

/**
 Whether a kept answer was read at or before this moment, so a time in the
 future or unreadable is not used as a fallback.

 @param readAt - ISO time the answer was read

 @param now - moment of this read

 @returns whether the time is readable and not after now

 @example
 ```ts
 isKeptAnswerFromBefore({ now: new Date('2026-12-25T12:00:00Z'), readAt: '2026-12-25T11:00:00Z' }); // true
 ```
 */
export function isKeptAnswerFromBefore({
  readAt,
  now,
}: {
  readonly readAt: string;
  readonly now: Date;
},): boolean {
  /**
   Milliseconds the time names.
   */
  const readAtMs = Date.parse(readAt,);
  return Number.isFinite(readAtMs,) && (readAtMs <= now.getTime());
}

//endregion Paths and freshness

//region Writing

/**
 Publishes one kept answer file whole or not at all, under a temporary hidden
 name renamed into place, with the file readable by its owner alone.

 @param destPath - path the complete file is published under

 @param content - whole content of the file

 @param mode - file mode, owner read and write only by default

 @throws the write's or the rename's failure, after the temporary file is removed

 @example
 ```ts
 await writeKeptAnswerFile({ content: '{}', destPath: '/data/answer.json' });
 ```
 */
export async function writeKeptAnswerFile({
  destPath,
  content,
  mode = OWNER_ONLY_FILE_MODE,
}: {
  readonly destPath: string;
  readonly content: string;
  readonly mode?: number;
},): Promise<void> {
  await writeCacheFileIntoPlace({
    destPath,
    write: async function writeWhole(temporaryPath: string,): Promise<void> {
      await writeFile(
        temporaryPath,
        content,
        'utf8',
      );
      // The umask may have taken the owner's write bit away from a mode writeFile sets, so the mode is set whole here.
      await chmod(
        temporaryPath,
        mode,
      );
    },
  },);
}

//endregion Writing
