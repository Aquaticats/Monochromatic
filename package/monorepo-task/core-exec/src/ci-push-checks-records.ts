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

import { SelectionError, } from './ci-push-checks-error.ts';
import type {
  Ancestry,
  ProgramRunner,
  PushCheck,
  RecordState,
} from './ci-push-checks-types.ts';

//region The API's own words

/**
 The prefix every record step's name starts with, which is how a step is told from the runner's own steps.
 */
export const RECORD_STEP_PREFIX = 'record ';

/**
 How many times one read is tried before it is reported as unreadable.

 The Actions API answers a 5xx or a timeout on its own busy moments; a second attempt costs one request and buys the
 whole run's coverage, and a third bounds the wait.
 */
export const READ_ATTEMPTS = 3;

/**
 How many runs of the workflow one plan reads at most.

 Every push run on `main` writes every check's record, so the newest run normally answers for all of them; the cap is
 what stops a run whose records never appear from reading the whole history one request per run.
 */
export const RUNS_READ_LIMIT = 20;

/**
 How many jobs of one run are read in one request.

 A push run holds one quick job and a handful of heavy ones, so a single page holds every job whose step writes a record.
 */
const JOBS_PAGE_SIZE = 100;

/**
 The query a run list is read with: the runs of `main`, newest first, one page.

 `per_page` is the cap of runs read, and the branch and event narrow the list to the runs that may hold a record at all.
 */
const RUN_QUERY = `?branch=main&event=push&per_page=${String(RUNS_READ_LIMIT,)}`;
/**
 The query one run's jobs are read with: the latest attempt of each job, one page.
 */
const JOB_QUERY = `?filter=latest&per_page=${String(JOBS_PAGE_SIZE,)}`;
/**
 The conclusion a step must carry to count as a record.
 */
const SUCCESS = 'success';

/**
 What one read may say when it refuses, which the retries below carry from attempt to attempt.
 */
type RefusalNote = {
  /**
   The sentence the caller is told when every attempt has failed.
   */
  message: string;
};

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

//region Reading one answer

/**
 The parsed JSON of one `gh api` answer.

 @param options - what was asked, and what the program answered

 @returns the answer as a value

 @throws {@link SelectionError} when the program failed or its answer is not JSON, because a read that did not happen is
 never an empty read

 @example
 ```ts
 answerOf({ asked: 'the run list', run: { code: 0, stdout: '{"workflow_runs":[]}', stderr: '' } });
 ```
 */
/**
 The parsed JSON of one `gh api` answer.

 @param asked - what was asked, as a run log names it

 @param run - one run of the workflow

 @returns the answer as a value

 @throws {@link SelectionError} when the program failed or its answer is not JSON, because a read that did not happen is
 never an empty read

 @example
 ```ts
 answerOf({ asked: 'the run list', run: { code: 0, stdout: '{"workflow_runs":[]}', stderr: '' } });
 ```
 */
export function answerOf({
  asked,
  run,
}: {
  readonly asked: string;
  readonly run: {
    readonly code: number;
    readonly stdout: string;
    readonly stderr: string
  };
},): unknown {
  if (run.code !== 0) {
    throw new SelectionError(`${asked} could not be read (exit ${String(run.code,)}): ${run.stderr
      .trim()}`,);
  }
  try {
    return JSON.parse(run.stdout,);
  }
  catch (error) {
    throw new SelectionError(`${asked} was not JSON: ${String(error,)}`,);
  }
}

/**
 One `gh api` path, read with retries.

 @param options - the runner, the path asked for, and how many attempts one read may take

 @returns the parsed answer

 @throws {@link SelectionError} when every attempt failed or answered something that is not JSON

 @example
 ```ts
 await readApi({ runner, path: 'repos/o/r/actions/workflows/w.yml/runs', attempts: READ_ATTEMPTS });
 ```
 */
/**
 One `gh api` path, read with retries.

 @param runner - the program every read goes through

 @param path - the repository-relative path or the API path read

 @param attempts - how many times one read may be tried

 @returns the parsed answer

 @throws {@link SelectionError} when every attempt failed or answered something that is not JSON

 @example
 ```ts
 await readApi({ runner, path: 'repos/o/r/actions/workflows/w.yml/runs', attempts: READ_ATTEMPTS });
 ```
 */
async function readApi({
  runner,
  path,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly path: string;
  readonly attempts: number;
},): Promise<unknown> {
  /**
   What the last attempt refused with, which is what the caller is told once every attempt has failed.
   */
  const refusal: RefusalNote = { message: `the Actions API read ${path} failed ${String(attempts,)} times`, };
  /* oxlint-disable eslint/no-await-in-loop -- the attempts are ordered fallbacks whose first success answers, so running them at once would spend the requests the ordering exists to save. */
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    try {
      return answerOf({
        asked: `the Actions API read ${path}`,
        run: await runner({
          program: 'gh',
          args: [
            'api',
            '--method',
            'GET',
            path,
          ],
        },),
      },);
    }
    catch (error) {
      if (Error.isError(error,)) refusal.message = error.message;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new SelectionError(refusal.message,);
}

//endregion Reading one answer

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
    if (createdAt === undefined) continue;
    read.push({
      id,
      headSha,
      createdAt,
    },);
  }
  return read;
}

/**
 The moment one API answer spells, or nothing when it spells no moment this program can read.

 @param answer - one field of an API answer, which the API writes as a date and time

 @returns the moment it names, or `undefined` for a field that is not text or does not parse

 @example
 ```ts
 momentOfAnswer('2026-12-06T17:07:59Z');
 ```
 */
function momentOfAnswer(answer: unknown,): Date | undefined {
  if ((typeof answer) !== 'string') return undefined;
  /**
   What the text parses to, which is a number of milliseconds or not a number at all.
   */
  const moment = Date.parse(answer,);
  return Number.isNaN(moment,) ? undefined : new Date(moment,);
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

//region The record of one check

/**
 The check id and marker one record step's name declares.

 @param name - one step's name

 @returns the check id and marker the name declares, or an empty list for a name that is not a record step's

 @example
 ```ts
 recordedOf('record lint ci-push-checks-static-changed-v1');
 // [{ id: 'lint', marker: 'ci-push-checks-static-changed-v1' }]
 ```
 */
export function recordedOf(name: string,): readonly {
  readonly id: string;
  readonly marker: string
}[] {
  if (!name.startsWith(RECORD_STEP_PREFIX,)) return [];
  /**
   The words after the prefix, which are the check id and then its marker and nothing else.
   */
  const words = name.slice(RECORD_STEP_PREFIX.length,)
    .trim()
    .split(' ',);
  if (words.length !== 2) return [];
  /**
   The check id and the marker the name declares, which is both words and nothing else.
   */
  const [id, marker] = words;
  if ((id === undefined) || (marker === undefined)) return [];
  return [{
    id,
    marker,
  },];
}

/**
 Which checks one run holds a successful record for, under the marker each check carries today.

 @param jobs - the steps of one run's jobs

 @param checks - the checks whose records this run may hold

 @returns each check id the run recorded

 @example
 ```ts
 recordsInJobsOf({ jobs: stepsOf({ answer }), checks: CHECK_CATALOGUE });
 ```
 */
export function recordsInJobsOf({
  jobs,
  checks,
}: {
  readonly jobs: readonly (readonly JobStep[])[];
  readonly checks: readonly PushCheck[];
},): ReadonlySet<string> {
  /**
   Every check by its own id, so a step's declared id is matched without searching the catalogue.

   The marker cannot be the key: checks that read the same thing on purpose carry the same marker, and only the id says
   which of them a record belongs to.
   */
  const checkOfId = new Map<string, PushCheck>();
  for (const check of checks) checkOfId.set(
    check.id,
    check,
  );
  /**
   The checks this run recorded.
   */
  const recorded = new Set<string>();
  for (const steps of jobs) {
    for (const step of steps) {
      if (!step.succeeded) continue;
      for (const declared of recordedOf(step.name,)) {
        /**
         The check this id belongs to, or no check at all for an id the catalogue no longer carries.
         */
        const check = checkOfId.get(declared.id,);
        if (check === undefined) continue;
        if (check.marker !== declared.marker) continue;
        recorded.add(check.id,);
      }
    }
  }
  return recorded;
}

//endregion The record of one check

//region The whole table

/**
 Every check's record, read from the newest runs of the workflow on `main` that this head descends from.

 The read stops as soon as every check has a record. A run whose read fails is reported as unreadable for the checks it
 was still needed for, and the checks already found keep their record: a partial read is still evidence. A run whose head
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
   What is known so far, by check id.
   */
  const stateOf = new Map<string, RecordState>();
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
   The runs this read may ask about, in the order the list gave them, newest first.
   */
  const mayRead = runs.slice(
    0,
    runsLimit,
  );
  /**
   The oldest run this read may ask about, which is how far back the history has to reach.
   */
  const oldest = mayRead.at(-1,);
  if ((deepenHistoryTo !== undefined) && (oldest !== undefined)) {
    note.deepening = await deepenHistoryTo(oldest.createdAt,);
  }
  /* oxlint-disable eslint/no-await-in-loop -- the runs are read newest first and the loop stops as soon as every check has a record, so reading several runs at once would spend API calls the ordering exists to avoid. */
  for (const run of runs) {
    if (stateOf.size === checks.length) break;
    if (note.runsRead >= runsLimit) break;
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
     The checks this run's jobs hold a record for, or no check at all when its own read failed.
     */
    const recorded = await recordsInRun({
      runner,
      repository,
      run,
      checks,
      attempts,
      note,
    },);
    for (const id of recorded) {
      stateOf.set(
        id,
        {
          kind: 'found',
          commit: run.headSha,
        },
      );
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return tableOf({
    stateOf,
    checks,
    note,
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
 Which checks one run holds a record for.

 @param options - the runner, the repository, the run, the checks, the attempts, and the note a failure is recorded in

 @returns the check ids the run recorded, or none when its own read failed

 @example
 ```ts
 await recordsInRun({ runner, repository, run, checks, attempts: READ_ATTEMPTS, note });
 ```
 */
/**
 Which checks one run holds a record for.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param run - one run of the workflow

 @param checks - every check whose record the run list may hold

 @param attempts - how many times one read may be tried

 @param note - the note a failed read is recorded in

 @returns the check ids the run recorded, or none when its own read failed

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
},): Promise<ReadonlySet<string>> {
  try {
    return recordsInJobsOf({
      jobs: stepsOf(await readApi({
        runner,
        path: `repos/${repository}/actions/runs/${String(run.id,)}/jobs${JOB_QUERY}`,
        attempts,
      },),),
      checks,
    },);
  }
  catch (error) {
    note.failure = `run ${String(run.id,)} could not be read: ${String(error,)}`;
    return new Set<string>();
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
/**
 The table of every check's state, with the line the run's log carries.

 @param stateOf - each check's state as the reads settled it

 @param checks - every check whose record the run list may hold

 @param note - the note a failed read is recorded in

 @returns each check's state and the detail line

 @example
 ```ts
 tableOf({ stateOf, checks, note });
 ```
 */
function tableOf({
  stateOf,
  checks,
  note,
}: {
  readonly stateOf: ReadonlyMap<string, RecordState>;
  readonly checks: readonly PushCheck[];
  readonly note: {
    failure: string;
    runsRead: number;
    missing: number;
    deepening: string
  };
},): RecordTable {
  /**
   The states the reads already settled, by check id.
   */
  const settled = stateOf;
  /**
   Each check's state, in the order the checks are listed, with a check no successful read covered taking the failure.
   */
  const states: RecordState[] = checks.map(function stateOfCheck(check: PushCheck,): RecordState {
    /**
     The state the reads already settled for this check, when they settled one.
     */
    const found = settled.get(check.id,);
    if (found !== undefined) return found;
    return note.failure === ''
      ? { kind: 'absent', }
      : {
        kind: 'unreadable',
        message: note.failure,
      };
  },);
  /**
   How many checks hold a record.
   */
  const found = states.filter(function isFound(state: RecordState,): boolean {
    return state.kind === 'found';
  },)
    .length;
  /**
   How many checks no successful read covered.
   */
  const unreadable = states.filter(function isUnreadable(state: RecordState,): boolean {
    return state.kind === 'unreadable';
  },)
    .length;
  /**
   What the deepening did, as its own clause, or nothing when this read compared no history at all.
   */
  const deepened = note.deepening === ''
    ? ''
    : `; ${note.deepening}`;
  /**
   The runs the fetched history could not reach, as its own clause, or nothing when it reached every one of them.
   */
  const skipped = note.missing === 0
    ? ''
    : `, ${String(note.missing,)} run(s) skipped: head not in the fetched history`;
  /**
   The counts, then what the history held, then the runs it could not reach, then what a read failed to look for.
   */
  const counts = `${String(note.runsRead,)} run(s) read, ${String(found,)} of ${String(checks.length,)} checks hold a record`;
  return {
    stateOf: new Map(checks.map(function pairOf(
      check: PushCheck,
      at: number,
    ): readonly [
      string,
      RecordState
    ] {
      /**
       The state this check ended with, which the list above settled for every check.
       */
      const state = states[at] ?? { kind: 'absent', };
      return [
        check.id,
        state,
      ] as const;
    },),),
    detail: `${counts}${deepened}${skipped}${unreadable > 0
      ? `, ${String(unreadable,)} could not be looked for: ${note.failure}`
      : ''}`,
  };
}

//endregion The whole table
