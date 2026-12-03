/**
 The record of when a pass first saw a worktree at a run's name that no run folder claims: where the records of such a first
 sighting live, how one is read, written and dropped, and which of them a pass forgets.

 One record per worktree name lives below the checkout the worktrees belong to, so it outlives every pass and every restart of the
 machine, and it leaves with the worktree: the pass drops it once a run folder of that name claims the worktree, or once the
 worktree is gone. A record is written whole under a name of the pass's own and renamed into place, so a pass ended at any instant
 leaves either the record that stood or the one it meant to write, and never half of either. A record a pass cannot read keeps its
 worktree, which `a-worktree-no-run-folder-claims.ts` decides: a bound counted from a time nobody can read is no bound.

 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  mkdir,
  rename,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import { isRecord, } from './read-pi-fields.ts';

//region Constants

/**
 The folder below a checkout's own state folder that holds one record per worktree first sighting. It sits beside the folder the
 launcher makes run worktrees in, so a reader of either finds the other.
 */
const SIGHTINGS_FOLDER_NAME = 'unclaimed-worktree-sightings';

/**
 The name of the folder a checkout keeps its own state in, which Git ignores.
 */
const CHECKOUT_STATE_FOLDER_NAME = '.claude';

/**
 The end of a record's file name, which is the whole of what marks a file in that folder as a record.
 */
const RECORD_FILE_NAME_END = '.json';

/**
 The field a record holds the instant of the first sighting in.
 */
const SIGHTING_FIELD = 'firstSeenAtMilliseconds';

/**
 The start of the name a record is written under before it is renamed: a name of the pass's own, so two passes never write one
 file, and short, so the record's own name is the only name near the file system's limit.
 */
const TEMPORARY_NAME_START = '.sighting-';

/**
 The end of that name, which no record's own name has.
 */
const TEMPORARY_NAME_END = '.tmp';

/**
 How many random bytes name a record being written, which keeps two passes apart.
 */
const TEMPORARY_NAME_BYTES = 8;

/**
 The mode a record is written with, which no other account needs to read.
 */
const PRIVATE_FILE_MODE = 0o600;

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

//endregion Constants

//region Where the records live

/**
 Reads the folder the records of first sightings live in: below the checkout's own state folder, beside the folder the launcher
 makes run worktrees in.

 @param checkoutFolder - the checkout whose run worktrees are being read

 @returns the folder the records live in

 @example
 ```ts
 const folder = sightingsFolderOf({ checkoutFolder: '/repo', },);
 ```
 */
export function sightingsFolderOf({
  checkoutFolder,
}: {
  readonly checkoutFolder: string;
},): string {
  return join(
    checkoutFolder,
    CHECKOUT_STATE_FOLDER_NAME,
    SIGHTINGS_FOLDER_NAME,
  );
}

/**
 Reads the path of the record of one run name's worktree.

 @param sightingsFolder - the folder the records live in

 @param runName - the run name the worktree and its record are named for

 @returns the record's path

 @example
 ```ts
 const file = sightingRecordPathOf({ sightingsFolder: '/repo/.claude/unclaimed-worktree-sightings', runName: 'a-run', },);
 ```
 */
export function sightingRecordPathOf({
  sightingsFolder,
  runName,
}: {
  readonly sightingsFolder: string;
  readonly runName: string;
},): string {
  return join(
    sightingsFolder,
    `${runName}${RECORD_FILE_NAME_END}`,
  );
}

/**
 Reads the run names a folder of records holds, leaving out every file that is no record: a name being written by a pass that was
 ended, and anything else someone put there.

 @param entries - the folder's entries, as the file system listed them

 @returns the run names that have a record, in the order they were listed

 @example
 ```ts
 const names = sightingNamesIn({ entries: ['a-run.json', '.sighting-0123456789abcdef.tmp'], },);
 ```
 */
export function sightingNamesIn({
  entries,
}: {
  readonly entries: readonly string[];
},): readonly string[] {
  return entries
    .filter(function isARecord(entry,) {
      return entry.endsWith(RECORD_FILE_NAME_END,);
    },)
    .map(function nameOf(entry,) {
      return entry.slice(
        0,
        -RECORD_FILE_NAME_END.length,
      );
    },);
}

//endregion Where the records live

//region Reading and writing a record

/**
 What one name's record said: the instant of the first sighting, that a pass never wrote one, or what a pass could not read.
 */
export type SightingRecord =
  | {
    /**
     The instant a pass first saw the worktree.
     */
    readonly firstSeenAtMilliseconds: number;
  }
    | {
    /**
     No record of that name is there, so no pass has seen this worktree yet.
     */
      readonly absent: true;
    }
    | {
    /**
     Why the record could not be read as the instant of a first sighting.
     */
      readonly problem: string;
    };

/**
 The text of a record, as a pass read it: the text, that no record is there, or what could not be read.
 */
type RecordText =
  | {
    /**
     The record's text.
     */
    readonly shown: string;
  }
    | {
    /**
     No record of that name is there.
     */
      readonly absent: true;
    }
    | {
    /**
     Why the record could not be read as an ordinary file.
     */
      readonly problem: string;
    };

/**
 Reads the text of a record, telling a record that is not there from one that cannot be read.

 @param file - the record's path

 @returns the text, that there is no record, or what could not be read

 @example
 ```ts
 const text = await recordTextIn({ file: '/repo/.claude/unclaimed-worktree-sightings/a-run.json', },);
 ```
 */
async function recordTextIn({
  file,
}: {
  readonly file: string;
},): Promise<RecordText> {
  try {
    return { shown: await readOrdinaryFile(file,), };
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return { absent: true, };
    }
    return { problem: messageOf(error,), };
  }
}

/**
 Reads an error as the sentence a person can act on.

 @param error - what was thrown or refused

 @returns the error's own message, or the value as text when it carries none

 @example
 ```ts
 const said = messageOf(new Error('the folder is not there',),);
 ```
 */
function messageOf(error: unknown,): string {
  return caughtValueText(error,);
}

/**
 The text of a record as JSON, or what about that text is no record.
 */
type ParsedRecord =
  | {
    /**
     The text as JSON held it, of whatever shape someone wrote.
     */
    readonly held: unknown;
  }
    | {
    /**
     Why the text is not the JSON a record holds.
     */
      readonly problem: string;
    };

/**
 Reads a record's text as JSON.

 @param file - the record's path

 @param shown - the record's text

 @returns the JSON the text holds, or what about the text is no JSON

 @example
 ```ts
 const parsed = parsedRecordIn({ file: '/repo/.claude/unclaimed-worktree-sightings/a-run.json', shown: '{}', },);
 ```
 */
function parsedRecordIn({
  file,
  shown,
}: {
  readonly file: string;
  readonly shown: string;
},): ParsedRecord {
  try {
    return { held: JSON.parse(shown,) as unknown, };
  }
  catch (error) {
    return { problem: `${file} does not hold the JSON a record holds (${caughtValueText(error,)})` };
  }
}

/**
 Reads the text of a record as the instant of a first sighting.

 @param file - the record's path

 @param shown - the record's text

 @returns the instant it holds, or what about it is not the instant of a first sighting

 @example
 ```ts
 const record = sightingIn({ file: '/repo/.claude/unclaimed-worktree-sightings/a-run.json', shown: '{"firstSeenAtMilliseconds":1}', },);
 ```
 */
function sightingIn({
  file,
  shown,
}: {
  readonly file: string;
  readonly shown: string;
},): SightingRecord {
  /**
   The record as it was written, when it holds JSON at all.
   */
  const parsed = parsedRecordIn({
    file,
    shown,
  },);
  if ('problem' in parsed) {
    return parsed;
  }
  /**
   What the record's JSON holds.
   */
  const { held, } = parsed;
  if (!isRecord(held,)) {
    return { problem: `${file} holds no ${SIGHTING_FIELD} that is a number of milliseconds` };
  }
  /**
   The instant the record holds.
   */
  const firstSeenAtMilliseconds = held[SIGHTING_FIELD];
  // A record whose instant is no instant of the clock is no bound: a pass reads it as a record it cannot read, and keeps the
  // worktree rather than removing it for an instant nobody wrote.
  if (((typeof firstSeenAtMilliseconds) !== 'number') || (!Number.isFinite(firstSeenAtMilliseconds,))
    || (firstSeenAtMilliseconds <= 0)) {
    return { problem: `${file} holds no ${SIGHTING_FIELD} that is a number of milliseconds` };
  }
  return { firstSeenAtMilliseconds, };
}

/**
 Reads the record of one run name's worktree.

 @param file - the record's path

 @returns the instant of the first sighting, that no record is there, or what could not be read

 @example
 ```ts
 const record = await readSighting({ file: '/repo/.claude/unclaimed-worktree-sightings/a-run.json', },);
 ```
 */
export async function readSighting({
  file,
}: {
  readonly file: string;
},): Promise<SightingRecord> {
  /**
   The record's text, as the path answered.
   */
  const text = await recordTextIn({ file, },);
  if ('absent' in text) {
    return { absent: true, };
  }
  if ('problem' in text) {
    return { problem: text.problem, };
  }
  return sightingIn({
    file,
    shown: text.shown,
  },);
}

/**
 Writes the record of a first sighting, whole, and answers where it lies.

 The text goes to a name of this write's own inside the same folder and is renamed onto the record's name: a rename within one
 folder is atomic, so a pass ended between the write and the rename leaves no record at all and the next pass sees the worktree
 for the first time again, and a pass ended while a record already stood leaves either the record that stood or the new one.

 @param sightingsFolder - the folder the records live in, which is made when it is not there

 @param runName - the run name the worktree is named for

 @param firstSeenAtMilliseconds - the instant this pass first saw the worktree

 @returns the record's path

 @throws the error the folder, the write or the rename gave, which leaves the worktree with no record of its own

 @example
 ```ts
 await writeSighting({ sightingsFolder: '/repo/.claude/unclaimed-worktree-sightings', runName: 'a-run', firstSeenAtMilliseconds: Date.now(), },);
 ```
 */
export async function writeSighting({
  sightingsFolder,
  runName,
  firstSeenAtMilliseconds,
}: {
  readonly sightingsFolder: string;
  readonly runName: string;
  readonly firstSeenAtMilliseconds: number;
},): Promise<string> {
  await mkdir(
    sightingsFolder,
    { recursive: true, },
  );
  /**
   The record's path, which the rename below puts the written text at.
   */
  const record = sightingRecordPathOf({
    sightingsFolder,
    runName,
  },);
  /**
   The name this write gives its own text before it is renamed.
   */
  const temporary = join(
    sightingsFolder,
    `${TEMPORARY_NAME_START}${randomBytes(TEMPORARY_NAME_BYTES,)
      .toString('hex',)}${TEMPORARY_NAME_END}`,
  );
  await writeFile(
    temporary,
    `${JSON.stringify({ [SIGHTING_FIELD]: firstSeenAtMilliseconds, },)}\n`,
    { mode: PRIVATE_FILE_MODE, },
  );
  await rename(
    temporary,
    record,
  );
  return record;
}

/**
 Drops the record of one run name's worktree, which a pass does once a run folder claims the worktree or the worktree is gone.

 @param sightingsFolder - the folder the records live in

 @param runName - the run name the worktree was named for

 @throws the error removing the record gave, other than a record that was already gone

 @example
 ```ts
 await dropSighting({ sightingsFolder: '/repo/.claude/unclaimed-worktree-sightings', runName: 'a-run', },);
 ```
 */
export async function dropSighting({
  sightingsFolder,
  runName,
}: {
  readonly sightingsFolder: string;
  readonly runName: string;
},): Promise<void> {
  try {
    await unlink(sightingRecordPathOf({
      sightingsFolder,
      runName,
    },),);
  }
  catch (error) {
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw error;
    }
  }
}

//endregion Reading and writing a record
