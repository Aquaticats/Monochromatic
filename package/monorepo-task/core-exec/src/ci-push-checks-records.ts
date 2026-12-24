/**
 The record store: for each check, the newest push run on `main` whose head is an ancestor of this head and whose job
 holds a successful `record <id> <marker>` step.

 Nothing here writes: the store is the Actions API's own answer about past runs, read with `actions: read`. A commit
 status or a tag could forge a required check, and the watermark decision rejects both, so the two reads this module
 makes are the whole store.

 The one thing the store asks the caller to change is the checkout's history: the oldest run it may read names how far
 back the fetched history must reach, and `deepenHistoryTo` is called with that moment before any ancestry is asked.
 A run whose head the fetched history cannot reach is counted and named in the line the run's log carries, never dropped
 in silence.

 @module
 */

import {
  answerOf,
  momentOfAnswer,
  readApi,
} from './ci-push-checks-api-answer.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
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
  JOBS_PAGE_SIZE,
  JOB_QUERY,
  RUN_LIST_PAGE_SIZE,
  RUN_QUERY,
  runsOf as runsOfAnswer,
  stepsOf as stepsOfAnswer,
  type JobStep as JobStepShape,
  type WorkflowRun as WorkflowRunShape,
} from './ci-push-checks-records-runs.ts';
import {
  recordEntriesInJobsOf as recordEntriesInJobsOfMarks,
  recordedOf as recordedOfMarks,
  type RecordMark as RecordMarkShape,
} from './ci-push-checks-records-marks.ts';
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
 How many past runs of the workflow one plan reads jobs for at most, its own run included.

 Every push run on `main` writes every check's carry record, so the newest ancestor run normally answers for all of
 them. The run list is one page of {@link RUN_LIST_PAGE_SIZE} runs, so runs newer than this run's head, which a delayed
 plan sees in the list, are skipped without spending a jobs request; the cap on jobs reads is what stops a run whose
 records never appear from reading the whole history one request per run.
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

 The read stops as soon as every check has a record. A run whose read fails is reported as unreadable for the checks it
 could still have answered, and the checks already found keep their record: a partial read is still evidence. A run whose head
 the fetched history cannot reach is counted, and the line the run's log carries names how many there were and why.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param workflowFile - the workflow file whose past runs are listed

 @param headCommit - the commit this run validates

 @param ownRunId - this run's own identifier, which is never read as a record

 @param checks - every check whose record the run list may hold

 @param ancestryOf - answers what a recorded commit is to this head

 @param deepenHistoryTo - deepens the checkout's history to the moment it is given, and answers the line the run's log
 carries for it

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
},): Promise<RecordTable> {
  /**
   What is known so far, by check id, from a record step that passed at the run's own head.
   */
  const stateOf = new Map<string, RecordState>();
  /**
   Passes a quick-job carry step names from an earlier commit, used only for a check no run in the window passed at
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
  const note: {
    failure: string;
    runsRead: number;
    missing: number;
    deepening: string
  } = {
    failure: '',
    runsRead: 0,
    missing: 0,
    deepening: '',
  };
  /**
   Checks a run read before any failed read left out of its record steps, which no failed run can answer for: the runs
   come newest first, so every run that could not be read is older than the one that lacked the step.
   */
  const addedSince = new Set<string>();
  /**
   The runs of this workflow on `main`, newest first, or nothing when the list itself could not be read.
   */
  const runs = await runsOfRunList({
    runner,
    repository,
    workflowFile,
    attempts,
    note,
  },);
  /**
   The runs this read may ask about, in the order the list gave them, newest first, at most one run-list page.
   */
  const mayRead = runs.slice(
    0,
    RUN_LIST_PAGE_SIZE,
  );
  /**
   The most ancestor runs whose jobs this read may ask for, which leaves one request of the old budget for the run list.
   */
  const ancestorReadLimit = Math.max(
    1,
    runsLimit - 1,
  );
  /**
   The oldest run this read may ask about, which is how far back the history has to reach.
   */
  const oldest = mayRead.at(-1,);
  if ((deepenHistoryTo !== undefined) && (oldest !== undefined)) {
    note.deepening = await deepenHistoryTo(oldest.createdAt,);
  }
  /* oxlint-disable eslint/no-await-in-loop -- the runs are read newest first and the loop stops as soon as every check has a record, so reading several runs at once would spend API calls the ordering exists to avoid. */
  for (const run of mayRead) {
    if (stateOf.size === checks.length) break;
    if (note.runsRead >= ancestorReadLimit) break;
    if (run.id === ownRunId) continue;
    /**
     What this run's head is to this head, which is what makes its record count for this head.
     */
    const descent = (run.headSha === headCommit) ? 'ancestor' : await ancestryOf(run.headSha,);
    if (descent === 'missing') {
      note.missing += 1;
      continue;
    }
    if (descent !== 'ancestor') continue;
    note.runsRead += 1;
    /**
     The checks this run's jobs hold a record for, with the marks each step carries, and the checks its record steps
     name whether they ran or not; neither holds any check when its own read failed.
     */
    const {
      recorded,
      listed,
    } = await recordsInRun({
      runner,
      repository,
      run,
      checks,
      attempts,
      note,
    },);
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
     The oldest moment among the carried passes, when any names one, so one deepening reaches every commit they name.
     */
    let deepest = oldest?.createdAt;
    for (const carried of fallenBack) {
      /**
       The carried marks of this check.
       */
      const [
        ,
        mark,
      ] = carried;
      if ((mark.passedAt !== undefined) && ((deepest === undefined) || (mark.passedAt
        .getTime()
        < deepest.getTime()))) {
        deepest = mark.passedAt;
      }
    }
    if ((deepenHistoryTo !== undefined) && (deepest !== undefined)
      && (deepest.getTime() < (oldest?.createdAt
        .getTime()
        ?? deepest.getTime()))) {
      note.deepening = await deepenHistoryTo(deepest,);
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
  return tableOf({
    stateOf,
    checks,
    note,
    addedSince,
  },);
}

/**
 The workflow's runs on `main`, or none when the list itself could not be read.

 @param options - the runner, the repository and workflow file, the attempts, and the note a failure is recorded in

 @returns the runs, newest first

 @example
 ```ts
 await runsOfRunList({ runner, repository, workflowFile, attempts: READ_ATTEMPTS, note });
 ```
 */
/**
 The workflow's runs on `main`, or none when the list itself could not be read.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param workflowFile - the workflow file whose past runs are listed

 @param attempts - how many times one read may be tried

 @param note - the note a failed read is recorded in

 @returns the runs, newest first

 @example
 ```ts
 await runsOfRunList({ runner, repository, workflowFile, attempts: READ_ATTEMPTS, note });
 ```
 */
async function runsOfRunList({
  runner,
  repository,
  workflowFile,
  attempts,
  note,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly workflowFile: string;
  readonly attempts: number;
  readonly note: {
    failure: string;
    runsRead: number;
    missing: number;
    deepening: string
  };
},): Promise<readonly WorkflowRun[]> {
  try {
    return runsOf(await readApi({
      runner,
      path: `repos/${repository}/actions/workflows/${workflowFile}/runs${RUN_QUERY}`,
      attempts,
    },),);
  }
  catch (error) {
    note.failure = `the run list could not be read: ${String(error,)}`;
    return [];
  }
}

/**
 Which checks one run holds a record for, and which its record steps name at all.

 A job's record steps are listed whether they ran or were skipped, under the check ids and markers the workflow had at
 the run's commit, so the ids a run lists are the checks it could have recorded.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param run - one run of the workflow

 @param checks - every check whose record the run list may hold

 @param attempts - how many times one read may be tried

 @param note - the note a failed read is recorded in

 @returns the run's records, and the ids its record steps name under each check's current marker; both empty when its
 read failed

 @example
 ```ts
 await recordsInRun({ runner, repository, run, checks, attempts: READ_ATTEMPTS, note });
 ```
 */
async function recordsInRun({
  runner,
  repository,
  run,
  checks,
  attempts,
  note,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly run: WorkflowRun;
  readonly checks: readonly PushCheck[];
  readonly attempts: number;
  readonly note: {
    failure: string;
    runsRead: number;
    missing: number;
    deepening: string
  };
},): Promise<{
  readonly recorded: ReadonlyMap<string, RecordMark>;
  readonly listed: ReadonlySet<string>;
}> {
  try {
    /**
     Every step of every job of this run.
     */
    const jobs = stepsOf(await readApi({
      runner,
      path: `repos/${repository}/actions/runs/${String(run.id,)}/jobs${JOB_QUERY}`,
      attempts,
    },),);
    /**
     The marker each check carries today, by its id.
     */
    const markerOf = new Map(checks.map(function pairOf(check: PushCheck,): readonly [string, string] {
      return [check.id, check.marker,] as const;
    },),);
    /**
     The ids this run's record steps name, run or skipped.
     */
    const listed = new Set(jobs.flat()
      .flatMap(function declaredBy(step: JobStep,) {
        return recordedOfMarks(step.name,);
      },)
      .filter(function isCurrent(declared,): boolean {
        return markerOf.get(declared.id,) === declared.marker;
      },)
      .map(function idOf(declared,): string {
        return declared.id;
      },),);
    return {
      recorded: recordEntriesInJobsOf({
        jobs,
        checks,
      },),
      listed,
    };
  }
  catch (error) {
    note.failure = `run ${String(run.id,)} could not be read: ${String(error,)}`;
    return {
      recorded: new Map<string, RecordMark>(),
      listed: new Set<string>(),
    };
  }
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
