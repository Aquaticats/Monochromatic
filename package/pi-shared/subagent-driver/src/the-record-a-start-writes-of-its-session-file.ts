/**
 The step a start takes as soon as Pi's own state names the session file it keeps: it writes the record of that path into the run
 folder, so a start after a kill can continue the conversation.

 It stands in a file of its own because the steps of taking a first prompt had outgrown the lines a file is allowed, and because it
 is the one step of a start that writes into the run folder before the run does any work.

 @module
 */

import { join, } from 'node:path';
import {
  SESSION_FILE_RECORD_NAME,
  writeTheRecordOfASessionFile,
} from './the-record-of-a-runs-session-file.ts';
import type { WatchRequest, } from './watch-request.ts';

/**
 Writes the run folder's record of the session file Pi named, as soon as Pi's own state names it.

 The record goes down before the prompt and before anything a kill could take, because it is what a later start reads to continue
 this conversation when the run never wrote a summary (`./the-record-of-a-runs-session-file.ts`). A record that cannot be written
 does not end the run: the work is still worth doing, and the feed says what a kill would cost.

 @param watch - what the run needs, whose options name the run folder

 @param sessionFile - the session file Pi named, when it named one

 @example
 ```ts
 await noteTheSessionFileRecorded({ watch, sessionFile: '/runs/a-1/../a-session.jsonl', },);
 ```
 */
export async function noteTheSessionFileRecorded({
  watch,
  sessionFile,
}: {
  readonly watch: WatchRequest;
  readonly sessionFile?: string;
},): Promise<void> {
  if (sessionFile === undefined) {
    return;
  }
  /**
   The folder this run writes into, which every path of this step is read from.
   */
  const { runFolder, } = watch.options;
  /**
   Where the record stands in the run folder, which the feed names when it cannot be written.
   */
  const recordFile = join(
    runFolder,
    SESSION_FILE_RECORD_NAME,
  );
  try {
    await writeTheRecordOfASessionFile({
      runFolder,
      sessionFile,
    },);
    watch.record
      .note({
        kind: 'session_recorded',
        sessionFile,
      },);
  }
  catch (error) {
    watch.record
      .note({
        kind: 'problem',
        problem: `the session file of this run could not be recorded in ${recordFile}, so a start after a kill would not find the conversation: ${String(error,)}`,
      },);
  }
}
