/**
 The record store's list of the runs that can hold a record: the push runs on `main` that ended in success or failure.

 Most push runs on `main` never start. The workflow takes one run at a time, and a newer push replaces the waiting one,
 which then concludes `cancelled` with no job, so dozens lie between two finished runs. A list of every run fills its
 page, and the jobs reads the store allows, with runs that hold nothing. So the list is asked once for each conclusion a
 finished run has, since the API's `status` parameter takes one value a request.

 What these lists leave out, beside the replaced runs: a run not yet finished, which under the workflow's concurrency is
 this run and the one waiting behind it; and a run cancelled as a whole after some of its jobs had passed. A pass left
 unread that way starts its check at an older pass, so the check reads more and never less. A job GitHub cancels by
 itself leaves its run listed: run 51683396797 of `cargo-publish.yml` concluded `failure` with one job cancelled and
 none failed.

 @module
 */

import {
  readApi,
} from './ci-push-checks-api-answer.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import {
  RUN_LIST_PAGE_SIZE,
  runsOf,
  type WorkflowRun,
} from './ci-push-checks-records-runs.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

//region What the reads leave behind

/**
 What one reading of the store notes for the line the run's log carries.
 */
export type ReadNote = {
  /**
   What the last failed read of a list or of a run's jobs said, or an empty string.
   */
  failure: string;
  /**
   How many runs had their jobs read.
   */
  runsRead: number;
  /**
   How many listed runs have a head the fetched history does not reach.
   */
  missing: number;
  /**
   How many listed runs have a head this one does not descend from.
   */
  elsewhere: number;
  /**
   How many runs had their jobs read and held no record step.
   */
  withoutRecordSteps: number;
  /**
   What the deepening did, or an empty string.
   */
  deepening: string;
  /**
   How many runs the lists never held since the oldest run the reading reached.
   */
  leftOut: number;
  /**
   The moment of the oldest run the reading reached, or an empty string when it reached none.
   */
  leftOutSince: string;
  /**
   Why the runs left out could not be counted, or an empty string.
   */
  countFailure: string;
};

//endregion What the reads leave behind

//region The finished runs

/**
 The conclusions a run can have and still hold the record of a passed check.
 */
export const RECORDING_CONCLUSIONS: readonly string[] = [
  'success',
  'failure',
];

/**
 The event whose runs write a record: a push to `main` for every check, and the daily run for the checks that run at
 night.
 */
export type RecordingEvent = 'push' | 'schedule';

/**
 The query part every list of one event's runs of `main` shares.

 @param event - the event

 @returns the query

 @example
 ```ts
 runsOfMainQueryOf('push'); // '?branch=main&event=push'
 ```
 */
function runsOfMainQueryOf(event: RecordingEvent,): string {
  return `?branch=main&event=${event}`;
}

/**
 The path the workflow's runs are listed at.

 @param repository - the repository the reads are addressed to

 @param workflowFile - the workflow file whose past runs are listed

 @returns the path, without a query

 @example
 ```ts
 runListPathOf({ repository: 'owner/name', workflowFile: 'push-checks.yml' });
 ```
 */
function runListPathOf({
  repository,
  workflowFile,
}: {
  readonly repository: string;
  readonly workflowFile: string;
},): string {
  return `repos/${repository}/actions/workflows/${workflowFile}/runs`;
}

/**
 The runs of one conclusion, or none when the list could not be read.

 @param runner - the program every read goes through

 @param path - the path the workflow's runs are listed at

 @param conclusion - the conclusion asked for

 @param attempts - how many times one read may be tried

 @param note - the note a failed read is recorded in

 @param event - the event whose runs are listed

 @returns one page of the runs, newest first

 @example
 ```ts
 await runsConcluded({ runner, path, conclusion: 'failure', attempts: 3, note });
 ```
 */
async function runsConcluded({
  runner,
  path,
  conclusion,
  attempts,
  note,
  event,
}: {
  readonly runner: ProgramRunner;
  readonly path: string;
  readonly conclusion: string;
  readonly attempts: number;
  readonly note: ReadNote;
  readonly event: RecordingEvent;
},): Promise<readonly WorkflowRun[]> {
  try {
    return runsOf(await readApi({
      runner,
      path: `${path}${runsOfMainQueryOf(event,)}&status=${conclusion}&per_page=${String(RUN_LIST_PAGE_SIZE,)}`,
      attempts,
    },),);
  }
  catch (error) {
    note.failure = `the list of runs that ended in ${conclusion} could not be read: ${String(error,)}`;
    return [];
  }
}

/**
 The newest finished runs of `main` that one event started, of every conclusion that can hold a record, at most one
 page of them.

 The newest page of the merged lists is exact: a list cut off at its page end still holds a whole page of runs newer
 than its end, so no run of either list is missing among the newest page of both.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param workflowFile - the workflow file whose past runs are listed

 @param attempts - how many times one read may be tried

 @param note - the note a failed read is recorded in

 @returns the runs, newest first; only what one list answered when the other could not be read

 @example
 ```ts
 await finishedRunsOf({ runner, repository, workflowFile, attempts: 3, note });
 ```
 */
export async function finishedRunsOf({
  runner,
  repository,
  workflowFile,
  attempts,
  note,
  event = 'push',
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly workflowFile: string;
  readonly attempts: number;
  readonly note: ReadNote;
  readonly event?: RecordingEvent;
},): Promise<readonly WorkflowRun[]> {
  /**
   The path both lists are read at.
   */
  const path = runListPathOf({
    repository,
    workflowFile,
  },);
  /**
   One list for each conclusion.
   */
  const lists = await Promise.all(RECORDING_CONCLUSIONS.map(async function listOf(conclusion: string,) {
    return await runsConcluded({
      runner,
      path,
      conclusion,
      attempts,
      note,
      event,
    },);
  },),);
  /**
   Each run by its identifier: a rerun can move a run from one list to the other between the two reads.
   */
  const runOf = new Map(lists.flat()
    .map(function byId(run: WorkflowRun,): readonly [
      number,
      WorkflowRun
    ] {
      return [
        run.id,
        run,
      ] as const;
    },),);
  /**
   The runs of both lists, newest first.
   */
  const newestFirst = [...runOf.values(),].toSorted(function byCreation(
    left: WorkflowRun,
    right: WorkflowRun,
  ): number {
    return right.createdAt
      .getTime()
      - left.createdAt
        .getTime();
  },);
  return newestFirst.slice(
    0,
    RUN_LIST_PAGE_SIZE,
  );
}

/**
 How many push runs of `main` GitHub counts from one moment on, whatever they concluded.

 GitHub was seen to stop counting a filtered list at 2500 on 2026-12-24, so a window of several days can be counted
 short.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param workflowFile - the workflow file whose past runs are listed

 @param since - the moment counted from, itself included

 @param attempts - how many times one read may be tried

 @returns the count

 @throws {@link SelectionError} when the read failed or its answer holds no count

 @example
 ```ts
 await runsCountedSince({ runner, repository, workflowFile, since: new Date(0), attempts: 3 });
 ```
 */
export async function runsCountedSince({
  runner,
  repository,
  workflowFile,
  since,
  attempts,
  event = 'push',
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly workflowFile: string;
  readonly since: Date;
  readonly attempts: number;
  readonly event?: RecordingEvent;
},): Promise<number> {
  /**
   The answer of a list asked for one run, whose count covers every run it was asked about.
   */
  const answer = await readApi({
    runner,
    path: `${runListPathOf({
      repository,
      workflowFile,
    },)}${runsOfMainQueryOf(event,)}&created=${encodeURIComponent(`>=${since.toISOString()}`,)}&per_page=1`,
    attempts,
  },);
  /**
   The count the answer holds.
   */
  const count = ((typeof answer) === 'object') && (answer !== null)
    && ('total_count' in answer)
    ? answer.total_count
    : undefined;
  if ((typeof count) !== 'number') throw new SelectionError('the run list answer holds no total_count',);
  return count;
}

//endregion The finished runs

//region The runs no list held

/**
 Counts into the note the push runs of `main` since one moment that no list of finished runs held.

 A count that cannot be read changes no check's state: the note says so instead of a number.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param workflowFile - the workflow file whose past runs are listed

 @param attempts - how many times one read may be tried

 @param ownRunId - this run's own identifier, which GitHub counts and no finished list holds; zero outside a run

 @param listed - the finished runs the lists held

 @param since - the moment of the oldest run the reading reached

 @param note - the note the count is written into

 @example
 ```ts
 await countLeftOut({ runner, repository, workflowFile, attempts, ownRunId, listed, since, note });
 ```
 */
export async function countLeftOut({
  runner,
  repository,
  workflowFile,
  attempts,
  ownRunId,
  listed,
  since,
  note,
  event = 'push',
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly workflowFile: string;
  readonly attempts: number;
  readonly ownRunId: number;
  readonly listed: readonly WorkflowRun[];
  readonly since: Date;
  readonly note: ReadNote;
  readonly event?: RecordingEvent;
},): Promise<void> {
  try {
    /**
     Every push run of `main` GitHub holds since that moment.
     */
    const counted = await runsCountedSince({
      runner,
      repository,
      workflowFile,
      since,
      attempts,
      event,
    },);
    /**
     How many of them a finished list held.
     */
    const held = listed.filter(function isSince(run: WorkflowRun,): boolean {
      return run.createdAt
        .getTime()
        >= since.getTime();
    },)
      .length;
    /**
     This run itself, which is not finished and is no run a reader would look for.
     */
    const own = (ownRunId > 0) && (!listed.some(function isOwn(run: WorkflowRun,): boolean {
      return run.id === ownRunId;
    },))
      ? 1
      : 0;
    /**
     The runs no list held, this run apart.
     */
    const unheld = counted - held
      - own;
    note.leftOut = Math.max(
      0,
      unheld,
    );
    note.leftOutSince = since.toISOString();
  }
  catch (error) {
    note.countFailure = String(error,);
  }
}

//endregion The runs no list held
