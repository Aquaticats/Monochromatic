/**
 The one small file a run writes as soon as it knows which session file its Pi keeps, so a run whose unit was killed can still be
 continued in its conversation.

 `summary.json` names a run's session file and a run writes it when it ends, which is exactly the record a run killed by the
 out-of-memory daemon, by `systemctl --user stop`, by its unit's `RuntimeMaxSec` or by a reboot never writes. That file is settled
 before Pi is ever asked anything, and the session is what a next run continues, so the path is kept beside it as soon as Pi's own
 `get_state` answer gives it: before the prompt, and before any work a kill could take.

 The path is not derived from the run folder. Pi names its own session `${fileTimestamp}_${sessionId}.jsonl` inside its own
 `sessions/` folder for the working folder (`@earendil-works/pi-coding-agent` 1.8.0, `dist/core/session-manager.js:1282` and
 `:291`), with an identifier it draws itself, so nothing the driver chose is in the name. Deriving it would mean copying Pi's
 naming rule, or forcing `--session` on a fresh run, which would turn "Pi makes a session" into "Pi resumes a file that is not
 there" (`dist/core/session-manager.js:1367`: a path that is not there is opened as a new, empty session).

 The record replaces, where `summary.json` refuses a second write: the run folder belongs to one run alone, which refuses a folder
 holding anything, and one run's second Pi start makes a new session file whose path must take the first one's place.

 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { isAbsolute, join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import {
  isRecord,
  textOf,
} from './read-pi-fields.ts';

//region Constants

/**
 The name the record is published under in a run folder, beside `summary.json`, `feed.jsonl` and `stderr.log`.
 */
export const SESSION_FILE_RECORD_NAME = 'session.json';

/**
 The start of the name the record is written under before it takes its own name.
 */
const UNFINISHED_NAME = '.session.json.unfinished';

/**
 How many random bytes name that file, so no other write of any folder can derive the name it opens.
 */
const UNFINISHED_NAME_BYTES = 8;

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

//endregion Constants

//region What the record says

/**
 What a run folder's record of a session file says, or that there is none this code reads.
 */
export type RecordedSessionFile =
  | { readonly file: string }
    | { readonly absent: true }
    | { readonly problem: string };

/**
 Reads the session file a run folder's record names.

 @param runFolder - the folder of the run whose session this is

 @returns the session file, that the run left no record, or why the record names none this code reads

 @example
 ```ts
 const recorded = await sessionFileRecordedIn({ runFolder: '/runs/a-1', },);
 ```
 */
export async function sessionFileRecordedIn({ runFolder, }: { readonly runFolder: string },): Promise<RecordedSessionFile> {
  /**
   Where that run's record is.
   */
  const recordFile = join(
    runFolder,
    SESSION_FILE_RECORD_NAME,
  );
  /**
   What the record holds, or why it could not be read.
   */
  let shown: string;
  try {
    shown = await readFile(
      recordFile,
      'utf8',
    );
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return { absent: true, };
    }
    return { problem: `${recordFile} could not be read: ${String(error,)}`, };
  }
  /**
   The record as data, of any shape.
   */
  let record: unknown;
  try {
    record = JSON.parse(shown,);
  }
  catch (error) {
    return { problem: `${recordFile} is not a JSON object, so it names no session file: ${String(error,)}`, };
  }
  if (!isRecord(record,)) {
    return { problem: `${recordFile} is not a JSON object, so it names no session file.`, };
  }
  /**
   The session file the record names.
   */
  const sessionFile = textOf(record.sessionFile,);
  // A path this code cannot use as one is no record: Pi names its session by an absolute path, so a relative one was written by
  // something else, and resolving it here would read it against whatever folder this command happens to run in.
  if (!isAbsolute(sessionFile,)) {
    return { problem: `${recordFile} names no absolute path to a session file, so there is nothing to continue.`, };
  }
  return { file: sessionFile, };
}

//endregion What the record says

//region Writing it

/**
 Writes the record of a run's session file, appearing whole or not at all.

 The text goes to a name no other write of any folder can derive and is created, never opened, so nothing already here is written
 through; it then takes the record's own name by a rename, which replaces the record of an earlier start of the same run. That
 replacement is the reason this is a rename and not the link `summary.json` takes: a run folder holds one run and one run may have
 started Pi more than once, each start making a session file of its own.

 @param runFolder - the folder of the run whose session this is

 @param sessionFile - the session file Pi named in its own state

 @example
 ```ts
 await writeTheRecordOfASessionFile({ runFolder: '/runs/a-1', sessionFile: '/home/a/.pi/agent/sessions/--w--/t_i.jsonl', },);
 ```
 */
export async function writeTheRecordOfASessionFile({
  runFolder,
  sessionFile,
}: {
  readonly runFolder: string;
  readonly sessionFile: string;
},): Promise<void> {
  /**
   Where the record is written first, under a name no other write of any folder can derive.
   */
  const unfinishedFile = join(
    runFolder,
    `${UNFINISHED_NAME}-${randomBytes(
      UNFINISHED_NAME_BYTES,
    )
      .toString('hex',)}`,
  );
  /**
   The file the record is written under before it takes its own name, removed however this function ends.
   */
  await using theUnfinishedFile = {
    async [Symbol.asyncDispose](): Promise<void> {
      // Forced, so a removal that finds no file cannot take the place of a failure that kept the record from being published.
      await rm(
        unfinishedFile,
        { force: true, },
      );
    },
  };
  await writeFile(
    unfinishedFile,
    `${JSON.stringify({ sessionFile, }, null, 2,)}\n`,
    // Created, never opened: a name this write did not just make is a name another write left.
    { flag: 'wx', },
  );
  await rename(
    unfinishedFile,
    join(
      runFolder,
      SESSION_FILE_RECORD_NAME,
    ),
  );
}

//endregion Writing it
