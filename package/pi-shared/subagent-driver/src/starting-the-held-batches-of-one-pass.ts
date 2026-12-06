/**
 The held batches one pass of the starter starts: the claim it takes on each held file, the start, and the count of an entry's failed
 starts.

 A pass reads the queue and asks the gate before this module is reached, so the work here is one held file at a time: claim it, read
 the batch it names, start that batch through the launcher the caller hands in, and then either move the file to the folder of started
 batches or count the failed start. A file another pass has claimed is no batch of this pass, so it takes none of the pace the caller
 allows, and the files behind it are reached by this same pass. A start that failed takes none of the pace either: the entry keeps its
 file, its place and its count, and the entries behind it are tried by this same pass
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The session's determination of 2026-12-04T10:10:34-05:00: a failed start never makes the entries behind it wait").

 Every line the pass prints comes from the module that owns it: the claim's lines and the count's from their own modules, and the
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
  failedStartsOf,
  failedStartsUnreadableLineOf,
  removedFailedStarts,
  wroteFailedStarts,
} from './a-held-files-failed-starts.ts';
import {
  type DriverBuildRequest,
  bringTheDriversBuiltFilesUpToDate,
} from './bringing-the-drivers-built-files-up-to-date.ts';
import {
  launcherEndedByItsOwnBoundLineOf,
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
 claims as, the gate's reason, and how it starts a batch and prints a line.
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
   This pass as a claim's holder.
   */
  readonly holder: ClaimHolder;

  /**
   The line the gate answered with, which a pass prints beside the batch it starts.
   */
  readonly why: string;

  /**
   How long this pass lets the launcher it started run, in seconds, which is the bound a launcher that was still running is named
   with.
   */
  readonly launcherSeconds: number;

  /**
   How one batch is started, which the starter hands in already naming the launcher, the runs folder and the environment.
   */
  readonly startOneBatch: (batch: string) => Promise<CommandOutput>;

  /**
   The checkout whose driver this pass's batches run, and how a command is run there: the driver's own built files are brought up to
   the checkout's commit before each batch starts from them, so a change that merged since the last batch is what this one runs.
   */
  readonly driverBuild: DriverBuildRequest;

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

 @param holder - this pass as a claim's holder

 @param why - the line the gate answered with

 @param launcherSeconds - how long this pass lets a launcher run

 @param startOneBatch - how one batch is started

 @param driverBuild - the checkout whose driver a batch runs, and how a command is run there

 @param say - how this pass writes one line

 @returns how many batches this pass took, which is how many of its starts succeeded

 @example
 ```ts
 const taken = await startedTheHeldBatchesOfOnePass({ held, most: 4, waitingFolder: '/w', startedFolder: '/s', holder, why: 'the pool cut 0 run(s)', launcherSeconds: 3_000, startOneBatch, driverBuild: { checkoutFolder: '/repo', run }, say },);
 ```
 */
export async function startedTheHeldBatchesOfOnePass({
  held,
  most,
  waitingFolder,
  startedFolder,
  holder,
  why,
  launcherSeconds,
  startOneBatch,
  driverBuild,
  say,
}: HeldBatchesOfOnePass,): Promise<number> {
  /**
   How many batches this pass has taken so far.
   */
  let taken = 0;
  /* oxlint-disable eslint/no-await-in-loop -- one held file follows another, which is what a pass is. See
     doc/lint/sequential-awaits.md. */
  for (const heldFile of held) {
    // A pass ends once it has started as many batches as its pace allows, or when it has tried every entry once: an entry whose start
    // failed is no batch taken, so a queue of failing entries ends this pass rather than its pace.
    if (taken >= most) {
      break;
    }
    // The driver's own built files are what this batch's launcher and its rounds run, and a merge rebuilds nothing
    // (`./bringing-the-drivers-built-files-up-to-date.ts`). The build is asked here, before the launcher starts, and the claim it takes
    // is held until this batch's start has returned, so no rebuild of those files lands while a launcher of that build is starting.
    /**
     The driver's built files, brought up to the checkout's commit and held until this batch has started.
     */
    await using built = await bringTheDriversBuiltFilesUpToDate(driverBuild,);
    for (const line of built.lines) {
      say(line,);
    }
    if (built.stop !== undefined) {
      // A build that ran and failed stops this pass: the batch is not started on files built before the change, and its held file
      // waits for the pass after this one, which tries the build again.
      say(built.stop,);
      break;
    }
    if (await startedAFileOfTheQueue({
      file: heldFile.file,
      waitingFolder,
      startedFolder,
      holder,
      why,
      launcherSeconds,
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

 @param holder - this pass as a claim's holder

 @param why - the line the gate answered with

 @param launcherSeconds - how long this pass lets a launcher run

 @param startOneBatch - how one batch is started

 @param say - how this pass writes one line

 @returns whether this entry took one of the batches the pass's pace allows: a start that succeeded did, and one whose start failed
 did not, because its file stays in the queue and the entry behind it is tried by this same pass

 @example
 ```ts
 const started = await startedAFileOfTheQueue({ file: '98-a', waitingFolder: '/w', startedFolder: '/s', holder, why: 'the pool cut 0 run(s)', launcherSeconds: 3_000, startOneBatch, say },);
 ```
 */
async function startedAFileOfTheQueue({
  file,
  waitingFolder,
  startedFolder,
  holder,
  why,
  launcherSeconds,
  startOneBatch,
  say,
}: {
  readonly file: string;
  readonly waitingFolder: string;
  readonly startedFolder: string;
  readonly holder: ClaimHolder;
  readonly why: string;
  readonly launcherSeconds: number;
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
  if (named.batch === '') {
    say(withdrewEmptyHeldFileLineOf({ heldFile: file, },),);
    await markBatchStarted({
      waitingFolder,
      startedFolder,
      file,
    },);
    return false;
  }
  say(startingHeldBatchLineOf({
    batch: named.batch,
    why,
  },),);
  /**
   What the launcher ended with, having started this batch.
   */
  const started = await startOneBatch(named.batch,);
  // A launcher this pass's own bound ended says nothing about the batch: it may have started it and be waiting for its rounds, as the
  // launcher of 2026-12-04 had, or be waiting for room. Such an entry keeps its file and gains no count of a failed start, because a
  // failed start is what the launcher itself says, and the pass after this one reads the batch's unit and moves the file if it stands.
  if (started.killedByItsOwnBound === true) {
    say(launcherEndedByItsOwnBoundLineOf({
      batch: named.batch,
      heldFile: file,
      seconds: launcherSeconds,
    },),);
    return false;
  }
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
      batch: named.batch,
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
    batch: named.batch,
    failedStarts: (((counted.kind === 'record') ? counted.record
      .failedStarts : 0) + 1),
    reason,
  };
  await wroteFailedStarts({
    folder: waitingFolder,
    record,
  },);
  // A start that failed says so, once, and the file stays: the next pass takes the same batch again, which is what the queue is for,
  // and the entries behind it are tried by this same pass, because a start that failed took none of its pace. On 2026-12-02 eleven
  // batches left the queue with nothing said (`gh issue view 6893`).
  say(notStartedLineOf({
    batch: named.batch,
    heldFile: file,
    reason,
    failedStarts: record.failedStarts,
  },),);
  return false;
}
