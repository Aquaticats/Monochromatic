/**
 Reads which of the wrapper's four queue states the relink record of one worktree is in.

 The wrapper's `git worktree add` hands the relinking of a new worktree's copied package state to the commit service as a record in
 the repository's work directory, and that record's own `repository` field names the worktree it was handed over for
 (`package/git-policy/cli/src/native/landing/work_item_record.rs`, `WorkItem`). The four state folders the record moves through
 answer whether the relinking has finished (`package/git-policy/cli/README.md`, "What the hand-over costs you").

 Nothing here waits for the relink: the queue is read once, under the Git runner's own bound, and the answer is whatever it is, which
 is what the session determined on 2026-12-07 and what issue 6339 is owed. A queue this reader cannot read is said as that, never as
 `done`. The line that says it is `the-line-a-launcher-prints-about-a-relinks-queue-state.ts`.

 @module
 */

import {
  join,
  resolve,
} from 'node:path';
import {
  QUEUE_STATES,
  QUEUE_WORK_DIRECTORY,
  RELINK_KIND,
  type QueueEntry,
  type QueueState,
  listingOf,
  newestRelinkNaming,
  spellingsOf,
} from './reading-the-relink-queue.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

export {
  PATH_BYTES_FIELD_SUFFIX,
  QUEUE_STATES,
  QUEUE_WORK_DIRECTORY,
  RELINK_KIND,
  type QueueState,
} from './reading-the-relink-queue.ts';

//region What the queue says about a worktree

/**
 Which of the queue's states the relink of one worktree is in, or why this reader could not say it.
 */
export type RelinkQueueReading =
  | {
  /**
   A record naming this worktree was found, and this is the state of the newest one.
   */
    readonly answer: 'state';
    readonly state: QueueState;
    readonly workFolder: string;

    /**
     How many records of the queue this reader could not read, which this answer does not rest on.
     */
    readonly recordsItCouldNotRead?: number;
  }
    | {
  /**
   No record this reader could read names this worktree.
   */
      readonly answer: 'no-record';
      readonly workFolder: string;
    }
    | {
  /**
   The queue could not be read, or held no readable record naming this worktree beside records it could not read.
   */
      readonly answer: 'could-not-read';
      readonly reason: string;
    };

//endregion What the queue says about a worktree

/**
 Reads which of the queue's four states the relink handed over for one worktree is in.

 The work folder is asked of git in the worktree itself, because the queue of a linked worktree is the repository's own and only the
 Git directory git names knows where that is.

 @param git - how one git question is run

 @param worktree - the new worktree whose relink is read

 @returns the state of the newest record naming this worktree, or why this reader could not say it

 @example
 ```ts
 const reading = await relinkQueueStateOf({ git, worktree: '/repo/.claude/worktrees/pi-a', });
 ```
 */
export async function relinkQueueStateOf({
  git,
  worktree,
}: {
  readonly git: GitRunner;
  readonly worktree: string;
},): Promise<RelinkQueueReading> {
  /**
   What git answered about the Git directory every worktree of this repository shares.
   */
  const common = await git({
    folder: worktree,
    words: [
      'rev-parse',
      '--git-common-dir',
    ],
  },);
  /**
   The directory git named, which it prints relative to the folder it was asked in.
   */
  const named = common.stdout
    .trim();
  if ((common.status !== 0) || (named === '')) {
    /**
     What git complained about, which is the whole of what a reader can act on.
     */
    const complaint = common.stderr
      .trim();
    return {
      answer: 'could-not-read',
      reason: `git could not say where the common Git directory of ${worktree} is (${complaint === '' ? 'git said nothing' : complaint})`,
    };
  }
  /**
   The queue's own folder under that directory.
   */
  const workFolder = join(
    resolve(
      worktree,
      named,
    ),
    QUEUE_WORK_DIRECTORY,
  );
  /**
   What each of the four state folders holds.
   */
  const listings = await Promise.all(QUEUE_STATES.map(function listsOne(state: QueueState,) {
    return listingOf({
      workFolder,
      state,
    },);
  },),);
  /**
   The relink records of every state, in the order the folders hold them.
   */
  const entries: QueueEntry[] = [];
  for (const listing of listings) {
    if (listing.answer === 'failed') {
      return {
        answer: 'could-not-read',
        reason: listing.reason,
      };
    }
    for (const name of listing.names) {
      // Every relink record's name starts with the kind's own name, so the records of other kinds are never opened.
      if (name.startsWith(`${RELINK_KIND}-`,)) {
        entries.push({
          state: listing.state,
          file: join(
            workFolder,
            listing.state,
            name,
          ),
        },);
      }
    }
  }
  /**
   What those records say about this worktree.
   */
  const said = await newestRelinkNaming({
    entries,
    spellings: await spellingsOf(worktree,),
  },);
  /**
   The records this reader could not read, and how many they are.
   */
  const { unreadable, } = said;
  /**
   How many records this reader could not read.
   */
  const unreadableCount = unreadable.length;
  if (said.answer === 'none') {
    if (unreadableCount > 0) {
      /**
       The first reason a record could not be read, which names the record and what was wrong with it.
       */
      const firstReason = unreadable[0] ?? '';
      return {
        answer: 'could-not-read',
        reason: `${workFolder} holds no record this reader could read that names this worktree, and ${String(unreadableCount,)} it could not read (${firstReason})`,
      };
    }
    return {
      answer: 'no-record',
      workFolder,
    };
  }
  /**
   The state the newest record naming this worktree is in.
   */
  const { state, } = said.record;
  return {
    answer: 'state',
    state,
    workFolder,
    ...(unreadableCount === 0 ? {} : { recordsItCouldNotRead: unreadableCount, }),
  };
}

//endregion Reading the queue
