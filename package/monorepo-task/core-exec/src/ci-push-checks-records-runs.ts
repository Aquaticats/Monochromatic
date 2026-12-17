/**
 Reading the runs of a workflow and the steps of their jobs, which the record store answers from.

 @module
 */

import { momentOfAnswer, } from './ci-push-checks-api-answer.ts';
import { SelectionError, } from './ci-push-checks-error.ts';

//region The API's own words

/**
 How many runs one run-list request asks for.

 One page holds more runs than the old twenty so a plan delayed behind newer, non-ancestor pushes still finds an
 ancestor run inside its one run-list request; the jobs reads stay capped by {@link RUNS_READ_LIMIT}.
 */
export const RUN_LIST_PAGE_SIZE: number = 100;

/**
 How many jobs of one run are read in one request.

 A push run holds one quick job and a handful of heavy ones, so a single page holds every job whose step writes a record.
 */
export const JOBS_PAGE_SIZE: number = 100;

/**
 The query a run list is read with: the runs of `main`, newest first, one page.

 `per_page` is the cap of runs read, and the branch and event narrow the list to the runs that may hold a record at all.
 */
export const RUN_QUERY: string = `?branch=main&event=push&per_page=${String(RUN_LIST_PAGE_SIZE,)}`;
/**
 The query one run's jobs are read with: the latest attempt of each job, one page.
 */
export const JOB_QUERY: string = `?filter=latest&per_page=${String(JOBS_PAGE_SIZE,)}`;
/**
 The conclusion a step must carry to count as a record.
 */
export const SUCCESS: string = 'success';

/**
 The fields of one run the plan reads, out of many the API's answer holds.
 */
type RunFields = {
  /**
   The run's own identifier.
   */
  readonly id?: unknown;
  /**
   The commit the run was started for.
   */
  readonly head_sha?: unknown;
  /**
   The moment GitHub created the run, as the API spells a date and time.
   */
  readonly created_at?: unknown;
};

/**
 The fields of one job the plan reads, out of many the API's answer holds.
 */
type JobFields = {
  /**
   The steps the job lists.
   */
  readonly steps?: unknown;
};

/**
 One run of the workflow, as the run list answers it.

 Only the fields the plan reads are named; the API's answer holds many more.
 */
export type WorkflowRun = {
  /**
   The run's own identifier, which the jobs read is addressed by.
   */
  readonly id: number;
  /**
   The commit the run was started for, which a record's coverage is anchored at.
   */
  readonly headSha: string;
  /**
   The moment GitHub created the run, which is how far back the checkout's history has to reach for this run's record.
   */
  readonly createdAt: Date;
};

/**
 One step of one job, as the jobs read answers it.
 */
export type JobStep = {
  /**
   The step's name, which a record step's own name is matched against.
   */
  readonly name: string;
  /**
   Whether the step ended successfully, which is what makes a record a record.
   */
  readonly succeeded: boolean;
};

//endregion The API's own words

//region Reading the runs, then their jobs

/**
 The runs one run-list answer holds, in the order the API returned them, which is newest first.

 A run missing any of the three fields the store reads is left out, because a run this program cannot place in time is a
 run it cannot deepen the checkout's history for: the checks then read what they would read with no record at all, which is
 the coverage-safe answer.

 @param answer - the parsed answer of the run list

 @returns each run's identifier, head commit and creation moment

 @throws {@link SelectionError} when the answer holds no run list at all, which is not an empty list

 @example
 ```ts
 runsOf({ workflow_runs: [{ id: 1, head_sha: 'a'.repeat(40), created_at: '2026-12-06T17:07:59Z' }] });
 ```
 */
export function runsOf(answer: unknown,): readonly WorkflowRun[] {
  if (((typeof answer) !== 'object') || (answer === null)) {
    throw new SelectionError('the run list answer is not an object',);
  }
  /**
   The list the answer holds, or nothing when the API answered a shape this program does not know.
   */
  const runs = (answer as { readonly workflow_runs?: unknown; }).workflow_runs;
  if (!Array.isArray(runs,)) {
    throw new SelectionError('the run list answer holds no workflow_runs array',);
  }
  /**
   The runs this plan can read, which are the ones with an identifier and a head commit.
   */
  const read: WorkflowRun[] = [];
  for (const run of runs as readonly unknown[]) {
    if (((typeof run) !== 'object') || (run === null)) continue;
    /**
     The run's own fields, which only the identifier and the head commit are read from.
     */
    const fields = run as RunFields;
    /**
     The identifier the jobs read is addressed by.
     */
    const id: unknown = fields.id;
    /**
     The commit the run was started for.
     */
    const headSha: unknown = fields.head_sha;
    if (((typeof id) !== 'number') || ((typeof headSha) !== 'string')) continue;
    /**
     The moment GitHub created the run, told apart from the text of a moment that cannot be read.
     */
    const createdAt = momentOfAnswer(fields.created_at,);
    if (!createdAt.present) continue;
    read.push({
      id,
      headSha,
      createdAt: createdAt.value,
    },);
  }
  return read;
}


/**
 Every step of every job one jobs answer holds.

 @param answer - the parsed answer of one run's jobs read

 @returns each job's steps, in the order the API returned them

 @throws {@link SelectionError} when the answer holds no job list at all

 @example
 ```ts
 stepsOf({ jobs: [{ steps: [{ name: 'record lint m', conclusion: 'success' }] }] });
 ```
 */
export function stepsOf(answer: unknown,): readonly (readonly JobStep[])[] {
  if (((typeof answer) !== 'object') || (answer === null)) {
    throw new SelectionError('the jobs answer is not an object',);
  }
  /**
   The list the answer holds, or nothing when the API answered a shape this program does not know.
   */
  const {jobs} = (answer as { readonly jobs?: unknown; });
  if (!Array.isArray(jobs,)) {
    throw new SelectionError('the jobs answer holds no jobs array',);
  }
  /**
   Each job's steps, as far as the answer names them.
   */
  const read: (readonly JobStep[])[] = [];
  for (const job of jobs as readonly unknown[]) {
    if (((typeof job) !== 'object') || (job === null)) continue;
    /**
     The job's own fields, which only the steps are read from.
     */
    const fields = job as JobFields;
    /**
     The steps this job holds, which a job still running may not list at all.
     */
    const steps: unknown = fields.steps;
    if (!Array.isArray(steps,)) continue;
    read.push(stepsOfJob(steps,),);
  }
  return read;
}

/**
 One job's steps, as far as the answer names them.

 @param steps - the job's own `steps` array

 @returns each step's name and whether it succeeded

 @example
 ```ts
 stepsOfJob([{ name: 'record lint m', conclusion: 'success' }]);
 ```
 */
function stepsOfJob(steps: readonly unknown[],): readonly JobStep[] {
  /**
   The steps this job lists, with their conclusions.
   */
  const listed: JobStep[] = [];
  for (const step of steps) {
    if (((typeof step) !== 'object') || (step === null)) continue;
    /**
     The step's name, which a record step is found by.
     */
    const name: unknown = (step as { readonly name?: unknown; }).name;
    /**
     The step's conclusion, which a step that has not finished answers nothing for.
     */
    const conclusion: unknown = (step as { readonly conclusion?: unknown; }).conclusion;
    if ((typeof name) !== 'string') continue;
    listed.push({
      name,
      succeeded: conclusion === SUCCESS,
    },);
  }
  return listed;
}

//endregion Reading the runs, then their jobs
