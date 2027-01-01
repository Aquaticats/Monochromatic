/**
 The record store: for each check, the newest finished push run on `main` whose head is an ancestor of this head and whose
 job holds a successful `record <id> <marker>` step.

 Nothing here writes: the store is the Actions API's own answer about past runs, read with `actions: read`. A commit
 status or a tag could forge a required check, and the watermark decision rejects both, so the reads this module makes
 are the whole store.

 The one thing the store asks the caller to change is the checkout's history: the oldest run the jobs reads can reach
 names how far back the fetched history must reach, and `deepenHistoryTo` is called with that moment before any
 ancestry is asked, and again only when the reading goes further back.
 A run whose head the fetched history cannot reach is counted and named in the line the run's log carries, never dropped
 in silence.

 @module
 */

import {
  countLeftOut,
  finishedRunsOf,
  type ReadNote,
  type RecordingEvent,
} from './ci-push-checks-records-run-list.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type Ancestry,
  type ProgramRunner,
  type PushCheck,
  type RecordState
} from './ci-push-checks-types.ts';
import {
  RUN_LIST_PAGE_SIZE,
  runsOf as runsOfAnswer,
  stepsOf as stepsOfAnswer,
  type JobStep as JobStepShape,
  type WorkflowRun as WorkflowRunShape,
} from './ci-push-checks-records-runs.ts';
import {
  recordEntriesInJobsOf as recordEntriesInJobsOfMarks,
  type RecordMark as RecordMarkShape,
} from './ci-push-checks-records-marks.ts';
import { recordsInRun, } from './ci-push-checks-records-run-read.ts';
import { tableOf, } from './ci-push-checks-records-table.ts';

export {
  recordedOf,
  recordsInJobsOf,
} from './ci-push-checks-records-marks.ts';

/**
 The runs one run-list answer holds, in the order the API returned them; defined in `ci-push-checks-records-runs.ts`.

 @param answer - the parsed answer of the run list

 @returns each run's identifier, head commit and creation moment

 @example
 ```ts
 runsOf({ workflow_runs: [] });
 ```
 */
export const runsOf: typeof runsOfAnswer = runsOfAnswer;

/**
 Every step of every job one jobs answer holds; defined in `ci-push-checks-records-runs.ts`.

 @param answer - the parsed answer of one run's jobs read

 @returns each job's steps, in the order the API returned them

 @example
 ```ts
 stepsOf({ jobs: [] });
 ```
 */
export const stepsOf: typeof stepsOfAnswer = stepsOfAnswer;

/**
 Which checks one run holds a successful record for, with the state token each record step carries; defined in
 `ci-push-checks-records-marks.ts`.

 @param request - the jobs and checks to read

 @returns each check id and its state token

 @example
 ```ts
 recordEntriesInJobsOf({ jobs: [], checks: [] });
 ```
 */
export const recordEntriesInJobsOf: typeof recordEntriesInJobsOfMarks = recordEntriesInJobsOfMarks;

/**
 One run of the workflow, as the run list answers it.
 */
export type WorkflowRun = WorkflowRunShape;

/**
 One step of one job, as the jobs read answers it.
 */
export type JobStep = JobStepShape;

/**
 The state one successful record step declares beyond its check id and marker.
 */
export type RecordMark = RecordMarkShape;

//region The API's own words

export { RECORD_STEP_PREFIX, } from './ci-push-checks-records-marks.ts';

/**
 How many milliseconds one second holds, which turns a carried pass's epoch seconds into a moment.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How many times one read is tried before it is reported as unreadable.

 The Actions API answers a 5xx or a timeout on its own busy moments; a second attempt costs one request and buys the
 whole run's coverage, and a third bounds the wait.
 */
export const READ_ATTEMPTS = 3;

/**
 How many requests of the run list and the jobs reads one plan was sized for: it reads jobs for one run fewer.

 A run counts against this only when it can hold a record, which is one that lists a record step or whose jobs could not
 be read. Every push run that finishes writes every known pass into the check chooser's job, so the newest one normally answers for
 all of them; the cap stops a check that has never passed from having the whole page of runs read for it.
 */
export const RUNS_READ_LIMIT = 20;

/**
 The store's answer for every check, with one line saying how much of it was read.
 */
export type RecordTable = {
  /**
   Each check's state, by check id.
   */
  readonly stateOf: ReadonlyMap<string, RecordState>;
  /**
   One line for the run's log: how many runs were read, and what could not be.
   */
  readonly detail: string;
};

//endregion The API's own words


//region The record of one check

//region The whole table

/**
 Every check's record, read from the newest runs of the workflow on `main` that this head descends from.

 Only the runs that ended in success or failure are listed (`ci-push-checks-records-run-list.ts`), so the replaced runs
 between them are never read. The read stops as soon as every check has a record. A run or a list whose read fails is
 reported as unreadable for the checks it could still have answered, and the checks already found keep their record: a
 partial read is still evidence. The line the run's log carries counts the runs that were left out, and why.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param workflowFile - the workflow file whose past runs are listed

 @param headCommit - the commit this run validates

 @param ownRunId - this run's own identifier, which is never read as a record

 @param checks - every check whose record the run list may hold

 @param ancestryOf - answers what a recorded commit is to this head

 @param deepenHistoryTo - deepens the checkout's history to the moment it is given, and answers the line the run's log
 carries for it

 @param event - the event whose runs wrote the records read: a push for every check, the daily run for the checks that
 run at night

 @returns each check's state, with one line saying how much was read

 @example
 ```ts
 await readRecordsOf({ runner, repository, workflowFile, headCommit, ownRunId, checks, ancestryOf, deepenHistoryTo });
 ```
 */
export async function readRecordsOf({
  runner,
  repository,
  workflowFile,
  headCommit,
  ownRunId,
  checks,
  ancestryOf,
  deepenHistoryTo,
  runsLimit = RUNS_READ_LIMIT,
  attempts = READ_ATTEMPTS,
  event = 'push',
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly workflowFile: string;
  readonly headCommit: string;
  readonly ownRunId: number;
  readonly checks: readonly PushCheck[];
  readonly ancestryOf: (commit: string,) => Promise<Ancestry>;
  readonly deepenHistoryTo?: (moment: Date,) => Promise<string>;
  readonly runsLimit?: number;
  readonly attempts?: number;
  readonly event?: RecordingEvent;
},): Promise<RecordTable> {
  /**
   What is known so far, by check id, from a record step that passed at the run's own head.
   */
  const stateOf = new Map<string, RecordState>();
  /**
   Passes a plan-job carry step names from an earlier commit, used only for a check no run in the window passed at
   its own head.
   */
  const carriedOf = new Map<string, {
    readonly commit: string;
    readonly state?: string;
    readonly passedAt?: Date;
  }>();
  /**
   What the reads and the deepening left, which is what the detail line says.
   */
  const note: ReadNote = {
    failure: '',
    runsRead: 0,
    missing: 0,
    elsewhere: 0,
    withoutRecordSteps: 0,
    deepening: '',
    leftOut: 0,
    leftOutSince: '',
    countFailure: '',
  };
  /**
   Checks a run read before any failed read left out of its record steps, which no failed run can answer for: the runs
   come newest first, so every run that could not be read is older than the one that lacked the step.
   */
  const addedSince = new Set<string>();
  /**
   The finished push runs of this workflow on `main`, newest first, at most one run-list page of them.
   */
  const mayRead = await finishedRunsOf({
    runner,
    repository,
    workflowFile,
    attempts,
    note,
    event,
  },);
  /**
   The most runs that can hold a record whose jobs this read may ask for.
   */
  const ancestorReadLimit = Math.max(
    1,
    runsLimit - 1,
  );
  /**
   How many runs have counted against that limit, and the oldest run the reading reached, when it reached any.

   One object rather than two `let`s of their own.
   */
  const reading: {
    counted: number;
    reached: Absence<Date>;
    deepenedTo: number;
  } = {
    counted: 0,
    reached: NOTHING_FOUND,
    deepenedTo: Number.NEGATIVE_INFINITY,
  };
  /**
   The oldest run listed.
   */
  const oldest = mayRead.at(-1,);
  /**
   The oldest run the jobs reads reach when every listed run from the newest on counts against them. The history is
   deepened that far, and to the oldest run listed only when the reading goes past it: a page of finished runs reaches
   days back, far past the runs a plan usually reads.
   */
  const reachable = mayRead.at(Math.min(
    ancestorReadLimit,
    mayRead.length,
  ) - 1,);
  if ((deepenHistoryTo !== undefined) && (reachable !== undefined)) {
    note.deepening = await deepenHistoryTo(reachable.createdAt,);
    reading.deepenedTo = reachable.createdAt
      .getTime();
  }
  /* oxlint-disable eslint/no-await-in-loop -- the runs are read newest first and the loop stops as soon as every check has a record, so reading several runs at once would spend API calls the ordering exists to avoid. */
  for (const run of mayRead) {
    if (stateOf.size === checks.length) break;
    if (reading.counted >= ancestorReadLimit) break;
    reading.reached = present(run.createdAt,);
    if (run.id === ownRunId) continue;
    if ((deepenHistoryTo !== undefined) && (oldest !== undefined)
      && (run.createdAt
        .getTime()
        < reading.deepenedTo)) {
      note.deepening = await deepenHistoryTo(oldest.createdAt,);
      reading.deepenedTo = oldest.createdAt
        .getTime();
    }
    /**
     What this run's head is to this head, which is what makes its record count for this head.
     */
    const descent = (run.headSha === headCommit) ? 'ancestor' : await ancestryOf(run.headSha,);
    if (descent === 'missing') {
      note.missing += 1;
      continue;
    }
    if (descent !== 'ancestor') {
      note.elsewhere += 1;
      continue;
    }
    note.runsRead += 1;
    /**
     The checks this run's jobs hold a record for, with the marks each step carries, and the checks its record steps
     name whether they ran or not; neither holds any check when its own read failed.
     */
    const {
      recorded,
      listed,
      mayHoldRecord,
    } = await recordsInRun({
      runner,
      repository,
      run,
      checks,
      attempts,
      note,
    },);
    if (mayHoldRecord) reading.counted += 1;
    else note.withoutRecordSteps += 1;
    // A run that lists no record step at all, such as a replaced waiting run with no job, says nothing about which
    // checks existed.
    if ((note.failure === '') && (listed.size > 0)) {
      for (const check of checks) {
        if (!listed.has(check.id,)) addedSince.add(check.id,);
      }
    }
    for (const [id, mark,] of recorded) {
      if (stateOf.has(id,)) continue;
      if ((mark.passed !== undefined) && (mark.passed !== run.headSha)) {
        // A carried pass names an earlier commit; keep the newest carrier's one as a fallback while the window is
        // still searched for a run that passed at its own head.
        if (!carriedOf.has(id,)) {
          carriedOf.set(
            id,
            {
              commit: mark.passed,
              ...(mark.state === undefined ? {} : { state: mark.state, }),
              ...(mark.passedAt === undefined ? {} : { passedAt: new Date(mark.passedAt * MILLISECONDS_PER_SECOND,), }),
            },
          );
        }
        continue;
      }
      // The runs come newest first, so the first actual pass a check has is its newest one: an older run would only
      // widen its range, and a carried pass from a newer run is superseded by it.
      stateOf.set(
        id,
        {
          kind: 'found',
          commit: run.headSha,
          ...(mark.state === undefined ? {} : { state: mark.state, }),
          observedAt: run.createdAt,
        },
      );
      carriedOf.delete(id,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The carried passes to fall back on, for checks no run in the window passed at its own head.
   */
  const fallenBack = [...carriedOf.entries(),].filter(function notActual([id,]) {
    return !stateOf.has(id,);
  },);
  if (fallenBack.length > 0) {
    /**
     The oldest moment the carried passes name, so one deepening reaches every commit they name.
     */
    const deepest = Math.min(...fallenBack.map(function momentOf([, mark,],): number {
      return mark.passedAt
        ?.getTime()
        ?? Number.POSITIVE_INFINITY;
    },),);
    if ((deepenHistoryTo !== undefined) && (deepest < reading.deepenedTo)) {
      note.deepening = await deepenHistoryTo(new Date(deepest,),);
    }
    /**
     What each distinct carried commit is to this head, asked once so several checks carrying one commit cost one read.
     */
    const descentOf = new Map<string, Promise<Ancestry>>();
    for (const carried of fallenBack) {
      /**
       The carried marks of this check.
       */
      const [
        ,
        mark,
      ] = carried;
      if (!descentOf.has(mark.commit,))
        descentOf.set(
          mark.commit,
          ancestryOf(mark.commit,),
        );
    }
    /**
     Each carried pass and what its commit is to this head.
     */
    const descents = await Promise.all(fallenBack.map(async function descentOfEntry(entry,) {
      /**
       The check id of this carried pass, and the carried marks of that check.
       */
      const [
        id,
        mark,
      ] = entry;
      return {
        id,
        mark,
        descent: await descentOf.get(mark.commit,),
      };
    },),);
    for (const descentEntry of descents) {
      /**
       The check id of this carried pass, its marks and what its commit is to this head.
       */
      const {
        id,
        mark,
        descent,
      } = descentEntry;
      if (descent !== 'ancestor') continue;
      stateOf.set(
        id,
        {
          kind: 'found',
          commit: mark.commit,
          ...(mark.state === undefined ? {} : { state: mark.state, }),
          ...(mark.passedAt === undefined ? {} : { observedAt: mark.passedAt, }),
        },
      );
    }
  }
  if (reading.reached
    .present) {
    await countLeftOut({
      runner,
      repository,
      workflowFile,
      attempts,
      ownRunId,
      listed: mayRead,
      since: reading.reached
        .value,
      note,
      event,
    },);
  }
  return tableOf({
    stateOf,
    checks,
    note,
    addedSince,
  },);
}

/**
 The table of every check's state, with the line the run's log carries.

 @param options - what is known, the checks wanted, and the note the reads left

 @returns each check's state and the detail line

 @example
 ```ts
 tableOf({ stateOf, checks, note });
 ```
 */
//endregion The whole table
