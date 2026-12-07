/**
 Words the queue state of one worktree's relink as the one line a launcher prints after the line that says where the worktree's
 `node_modules` comes from.

 The state comes from `the-queue-state-of-a-worktrees-relink.ts`, which reads the wrapper's four queue folders once. This file is only
 the wording, kept apart because the line a person reads and the read of a queue are two things a reader looks up separately.

 @module
 */

import {
  type RelinkQueueReading,
  relinkQueueStateOf,
} from './the-queue-state-of-a-worktrees-relink.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 One record the line says it could not read, and the plural of it.
 */
const UNREAD_RECORD = 'record';

/**
 Two or more of them.
 */
const UNREAD_RECORDS = 'records';

/**
 Reads one worktree's queue state and words it as the line a launcher prints: the state, and the folder it read.

 @param git - how one git question is run

 @param worktree - the new worktree whose relink is read

 @returns the line, which names the folder the state was read from in every answer but a queue that could not be read at all

 @example
 ```ts
 console.log(await relinkQueueLineOf({ git, worktree, },),);
 ```
 */
export async function relinkQueueLineOf({
  git,
  worktree,
}: {
  readonly git: GitRunner;
  readonly worktree: string;
},): Promise<string> {
  /**
   What the queue answered about this worktree.
   */
  const reading = await relinkQueueStateOf({
    git,
    worktree,
  },);
  return wordsOf(reading,);
}

/**
 Words one reading as the line a launcher prints.

 @param reading - what the queue answered about one worktree

 @returns the line, which names the folder the state was read from in every answer but a queue that could not be read at all

 @example
 ```ts
 const line = wordsOf({ answer: 'no-record', workFolder: '/repo/.git/monochromatic-git-policy-cli/work', });
 ```
 */
export function wordsOf(reading: RelinkQueueReading,): string {
  if (reading.answer === 'could-not-read') {
    return `relink: the state could not be read: ${reading.reason} (issue 6339)`;
  }
  if (reading.answer === 'no-record') {
    return `relink: the queue at ${reading.workFolder} holds no record naming this worktree (issue 6339)`;
  }
  /**
   The count of records the read could not cover, which is absent for a read that covered them all.
   */
  const unread = reading.recordsItCouldNotRead;
  /**
   What the line adds about those records, which is nothing when there were none: a reader is never told the queue was read whole
   when a part of it was not read.
   */
  const beside = (unread === undefined)
    ? ''
    : `, beside ${String(unread,)} ${unread === 1 ? UNREAD_RECORD : UNREAD_RECORDS} there it could not read`;
  return `relink: ${reading.state} for this worktree, in the queue at ${reading.workFolder}${beside} (issue 6339)`;
}
