/**
 The step a start takes as soon as Pi's own state names the session file it keeps: it writes the record of that path into the run
 folder, so a start after a kill can continue the conversation.

 It stands in a file of its own because the steps of taking a first prompt had outgrown the lines a file is allowed, and because it
 is the one step of a start that writes into the run folder before the run does any work. The writing itself, and the one line a
 record that cannot be written leaves, are `./the-record-of-a-runs-session-file.ts`'s.

 @module
 */

import { writeTheRecordOrNoteTheProblem, } from './the-record-of-a-runs-session-file.ts';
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
   The run folder this run writes into.
   */
  const { runFolder, } = watch.options;
  /**
   Where the run's own feed takes the line this answers.
   */
  const { note, } = watch.record;
  await writeTheRecordOrNoteTheProblem({
    runFolder,
    sessionFile,
    note,
  },);
}
