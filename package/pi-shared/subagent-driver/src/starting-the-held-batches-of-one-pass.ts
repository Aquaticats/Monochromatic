/**
 The held batches one pass of the starter starts: the claim it takes on each held file, the start, the count of failed starts, and the
 set-aside once that count reaches the bound.

 A pass reads the queue and asks the gate before this module is reached, so the work here is one held file at a time: claim it, read
 the batch it names, start that batch through the launcher the caller hands in, and then either move the file to the folder of started
 batches, count the failed start, or set the entry aside. A file another pass has claimed is no batch of this pass, so it takes none
 of the pace the caller allows, and the files behind it are reached by this same pass.

 Every line the pass prints comes from the module that owns it: the claim's lines and the set-aside's from their own modules, and the
 start's and the failed start's from `a-pass-of-held-batches.ts`, which the starter prints its other lines from too.

 @module
 */

import {
  type ClaimHolder,
  aProcessIsThere,
  claimAHeldFile,
  claimHolderUnreadableLineOf,
  claimStillHeldLineOf,
  claimTakenOverLineOf,
  claimUnreadableLineOf,
} from './a-claim-on-a-held-file.ts';
import {
  type FailedStarts,
  batchInASetAsideRecord,
  failedStartsOf,
  failedStartsUnreadableLineOf,
  removedFailedStarts,
  setAsideAHeldFile,
  setAsideLineOf,
  setAsideMovedBackLineOf,
  wroteFailedStarts,
} from './a-held-file-set-aside.ts';
import {
  notStartedLineOf,
  reasonInAFailedLauncher,
  startedHeldBatchLineOf,
  startingHeldBatchLineOf,
  withdrewEmptyHeldFileLineOf,
} from './a-pass-of-held-batches.ts';
import {
  type HeldBatch,
  batchNameOfHeldFile,
  heldFileLeftLineOf,
  markBatchStarted,
} from './held-batches.ts';
import type { CommandOutput, } from './run-command.ts';

/**
 Everything one pass of the starter works with: the held files it read, the pace it allows, the folders of the queue, the process it
 claims as, the gate's reason, the bound, and how it starts a batch and prints a line.
 */
export type HeldBatchesOfOnePass = {
  /**
   The held files as the waiting folder held them when this pass listed it, in the order a pass starts them.
   */
  readonly held: readonly HeldBatch[];

  /**
   How many batches this pass may take.
   */
  readonly most: number;

  /**
   The folder of held batches.
   */
  readonly waitingFolder: string;

  /**
   The folder a started batch's file moves to.
   */
  readonly startedFolder: string;

  /**
   The folder a set-aside batch's file is written in.
   */
  readonly setAsideFolder: string;

  /**
   This pass as a claim's holder.
   */
  readonly holder: ClaimHolder;

  /**
   The line the gate answered with, which a pass prints beside the batch it starts.
   */
  readonly why: string;

  /**
   How many failed starts of one held file make this pass set it aside.
   */
  readonly failedStartsBeforeSetAside: number;

  /**
   How one batch is started, which the starter hands in already naming the launcher, the runs folder and the environment.
   */
  readonly startOneBatch: (batch: string) => Promise<CommandOutput>;

  /**
   How this pass writes one line.
   */
  readonly say: (line: string) => void;
};

/**
 Starts the held batches one pass may take.

 @param held - the held files as this pass listed them

 @param most - how many batches this pass may take

 @param waitingFolder - the folder of held batches

 @param startedFolder - the folder a started batch's file moves to

 @param setAsideFolder - the folder a set-aside batch's file is written in

 @param holder - this pass as a claim's holder

 @param why - the line the gate answered with

 @param failedStartsBeforeSetAside - how many failed starts of one held file make this pass set it aside

 @param startOneBatch - how one batch is started

 @param say - how this pass writes one line

 @returns how many batches this pass took, which is how many held files it claimed and started

 @example
 ```ts
 const taken = await startedTheHeldBatchesOfOnePass({ held, most: 4, waitingFolder: '/w', startedFolder: '/s', setAsideFolder: '/a', holder, why: 'the pool cut 0 run(s)', failedStartsBeforeSetAside: 7, startOneBatch, say },);
 ```
 */
export async function startedTheHeldBatchesOfOnePass({
  held,
  most,
  waitingFolder,
  startedFolder,
  setAsideFolder,
  holder,
  why,
  failedStartsBeforeSetAside,
  startOneBatch,
  say,
}: HeldBatchesOfOnePass,): Promise<number> {
  /**
   How many batches this pass has taken so far.
   */
  let taken = 0;
  /* oxlint-disable eslint/no-await-in-loop -- one held file follows another, which is what a pass is. See
     doc/lint/sequential-awaits.md. */
  for (const heldFile of held) {
    if (taken >= most) {
      break;
    }
    if (await startedAFileOfTheQueue({
      file: heldFile.file,
      waitingFolder,
      startedFolder,
      setAsideFolder,
      holder,
      why,
      failedStartsBeforeSetAside,
      startOneBatch,
      say,
    },)) {
      taken += 1;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return taken;
}

/**
 Starts one held file's batch, if this pass claims it.

 @param file - the held file's name in the waiting folder

 @param waitingFolder - the folder of held batches

 @param startedFolder - the folder a started batch's file moves to

 @param setAsideFolder - the folder a set-aside batch's file is written in

 @param holder - this pass as a claim's holder

 @param why - the line the gate answered with

 @param failedStartsBeforeSetAside - how many failed starts of one held file make this pass set it aside

 @param startOneBatch - how one batch is started

 @param say - how this pass writes one line

 @returns whether this entry took one of the batches the pass's pace allows: a start it spent a launcher run on did, and an entry
 set aside did not, because it has left the queue and the entry behind it is started by this same pass

 @example
 ```ts
 const started = await startedAFileOfTheQueue({ file: '98-a', waitingFolder: '/w', startedFolder: '/s', setAsideFolder: '/a', holder, why: 'the pool cut 0 run(s)', failedStartsBeforeSetAside: 7, startOneBatch, say },);
 ```
 */
async function startedAFileOfTheQueue({
  file,
  waitingFolder,
  startedFolder,
  setAsideFolder,
  holder,
  why,
  failedStartsBeforeSetAside,
  startOneBatch,
  say,
}: {
  readonly file: string;
  readonly waitingFolder: string;
  readonly startedFolder: string;
  readonly setAsideFolder: string;
  readonly holder: ClaimHolder;
  readonly why: string;
  readonly failedStartsBeforeSetAside: number;
  readonly startOneBatch: (batch: string) => Promise<CommandOutput>;
  readonly say: (line: string) => void;
},): Promise<boolean> {
  /**
   This pass's attempt to claim the held file, which is what keeps two passes given one waiting folder from starting one batch.
   */
  const attempt = await claimAHeldFile({
    folder: waitingFolder,
    file,
    holder,
    theProcessIsThere: aProcessIsThere,
  },);
  // An entry another pass is starting, or one whose claim this pass cannot read, starts nothing here: two passes starting one batch is
  // the harm, and an entry waiting one pass longer is not.
  if (attempt.kind === 'unreadable') {
    say(claimUnreadableLineOf({
      file,
      path: attempt.path,
      why: attempt.why,
    },),);
    return false;
  }
  if (attempt.kind === 'held') {
    say(((attempt.why === undefined)
      ? claimStillHeldLineOf({
        file,
        holder: attempt.holder,
      },)
      : claimHolderUnreadableLineOf({
        file,
        holder: attempt.holder,
        why: attempt.why,
      },)),);
    return false;
  }
  if (attempt.tookOverFrom !== undefined) {
    say(claimTakenOverLineOf({
      file,
      holder: attempt.tookOverFrom,
    },),);
  }
  // The claim is given back however this start ended, so a pass that answers an error leaves the entry startable by the next one.
  /**
   The claim on this held file, given back when this function ends however the start ended.
   */
  await using claim = attempt.claim;
  /**
   The batch this file names now, which names none when the file left the folder after the listing.
   */
  const named = await batchNameOfHeldFile({
    folder: waitingFolder,
    file,
  },);
  if (named.batch === undefined) {
    say(heldFileLeftLineOf({ file, },),);
    return false;
  }
  /**
   The batch's name, and whether a person put a set-aside record back into the waiting folder.
   */
  const readBack = batchInASetAsideRecord({ text: named.batch, },);
  if (readBack.movedBack === true) {
    say(setAsideMovedBackLineOf({
      file,
      batch: readBack.batch,
    },),);
  }
  if (readBack.batch === '') {
    say(withdrewEmptyHeldFileLineOf({ heldFile: file, },),);
    await markBatchStarted({
      waitingFolder,
      startedFolder,
      file,
    },);
    return false;
  }
  say(startingHeldBatchLineOf({
    batch: readBack.batch,
    why,
  },),);
  /**
   What the launcher ended with, having started this batch.
   */
  const started = await startOneBatch(readBack.batch,);
  if (started.status === 0) {
    // A batch whose launcher answered nothing went ahead: the launcher's own lines say which of its rounds started, and its status
    // says the start itself did not fail. Its file moves, which is what tells the next pass not to start it again.
    for (const line of started.stdout
      .split('\n',)) {
      if (line.trim() !== '') {
        say(line.trim(),);
      }
    }
    await markBatchStarted({
      waitingFolder,
      startedFolder,
      file,
    },);
    await removedFailedStarts({
      folder: waitingFolder,
      file,
    },);
    say(startedHeldBatchLineOf({
      batch: readBack.batch,
      heldFile: file,
    },),);
    return true;
  }
  /**
   Why the launcher's start failed, in its own words.
   */
  const reason = reasonInAFailedLauncher({
    status: started.status,
    stdout: started.stdout,
    stderr: started.stderr,
  },);
  /**
   What the count beside the held file said before this failed start.
   */
  const counted = await failedStartsOf({
    folder: waitingFolder,
    file,
  },);
  if (counted.kind === 'unreadable') {
    say(failedStartsUnreadableLineOf({
      file,
      why: counted.why,
    },),);
  }
  /**
   This entry's record of failed starts, this one included.
   */
  const record: FailedStarts = {
    file,
    batch: readBack.batch,
    failedStarts: (((counted.kind === 'record') ? counted.record
      .failedStarts : 0) + 1),
    reason,
  };
  if (record.failedStarts >= failedStartsBeforeSetAside) {
    // The entry has failed the bound number of starts, so it leaves the queue with its reason and its count, and the entries behind
    // it are reached by this same pass: a set-aside entry is no batch of the pass's pace, because the queue no longer holds it.
    await setAsideAHeldFile({
      waitingFolder,
      setAsideFolder,
      record,
    },);
    say(setAsideLineOf({
      record,
      setAsideFolder,
    },),);
    return false;
  }
  await wroteFailedStarts({
    folder: waitingFolder,
    record,
  },);
  // A start that failed says so, once, and the file stays: the next pass takes the same batch again, which is what the queue is for,
  // until the count of its failed starts reaches the bound and it is set aside. On 2026-12-02 eleven batches left the queue with
  // nothing said (`gh issue view 6893`).
  say(notStartedLineOf({
    batch: readBack.batch,
    heldFile: file,
    reason,
    failedStarts: record.failedStarts,
    bound: failedStartsBeforeSetAside,
  },),);
  return true;
}
