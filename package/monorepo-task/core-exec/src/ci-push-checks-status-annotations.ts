/**
 The reads the last job makes before it compares: this run's own job list, then the annotations on every job GitHub reports
 as cancelled.

 GitHub ends a replaced job and a hand-cancelled job with the same result, and the steps of a replaced job never ran, so
 the job publishes nothing the last job could compare. The annotation on the job's check run is the only thing left, and
 the last job reads it with `checks: read` and `actions: read`.

 Two reads, both through `gh api`:

 - this run's jobs, once, which is what gives a job's own check run id, matched by the job's `name:` from
   `ci-push-checks-job-names.ts`;
 - one check run's annotations per cancelled job.

 A read that fails is never an empty read: `answerOf` refuses a failed status or an answer that is not JSON, `readAnswer`
 tries again, and a read that still fails leaves its job `unread`, which keeps the run red with that reason printed. The
 path this module reads was measured on a real run: run 47677572586's heavy Linux check run 146172162060 answers one
 annotation, the replacement message (read 2026-12-06).

 @module
 */

import { JOB_NAMES, } from './ci-push-checks-job-names.ts';
import { answerOf, READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import {
  cancelledJobsOf,
  type AnnotationRead,
  type StatusInput,
} from './ci-push-checks-status-logic.ts';
import type {
  ProgramRunner,
  ProgramRun,
} from './ci-push-checks-types.ts';

//region The API's own words

/**
 How many jobs of one run are read in one request.

 A push run holds one quick job and a handful of heavy ones, so a single page holds every job whose annotations this step
 may need.
 */
const JOBS_PAGE_SIZE = 100;

/**
 How many annotations of one check run are read in one request.

 A cancelled job carries the one annotation GitHub wrote when it took the job off the queue; the page is the API's
 default maximum, so nothing a replacement writes is left on a second page.
 */
const ANNOTATIONS_PAGE_SIZE = 100;

/**
 The query this run's jobs are read with: the latest attempt of each job, one page.
 */
const JOBS_QUERY = `?filter=latest&per_page=${String(JOBS_PAGE_SIZE,)}`;

/**
 The query one check run's annotations are read with: one page, the API's maximum.
 */
const ANNOTATIONS_QUERY = `?per_page=${String(ANNOTATIONS_PAGE_SIZE,)}`;

/**
 The variables `gh` and this module address the reads with, named in the sentence a run without them gets.
 */
const REPOSITORY_VARIABLE = 'GITHUB_REPOSITORY';
const RUN_ID_VARIABLE = 'GITHUB_RUN_ID';

//endregion The API's own words

//region Reading one answer

/**
 One `gh api` read's parsed answer, tried more than once before it is refused.

 The Actions API answers a 5xx or a timeout on its own busy moments, and a commit must not turn red for one; the retries
 are what tell a busy API from a read that cannot happen at all.

 @param options - the runner, the path asked for, and how many attempts one read may take

 @returns the parsed answer

 @throws {@link SelectionError} when every attempt failed or answered something that is not JSON

 @example
 ```ts
 await readAnswer({ runner, path: 'repos/o/r/check-runs/7/annotations' });
 ```
 */
async function readAnswer({
  runner,
  path,
  attempts = READ_ATTEMPTS,
}: {
  readonly runner: ProgramRunner;
  readonly path: string;
  readonly attempts?: number;
},): Promise<unknown> {
  /**
   What the last attempt refused with, which is what the caller is told once every attempt has failed.
   */
  let message = `the Actions API read ${path} failed ${String(attempts,)} times`;
  /* oxlint-disable eslint/no-await-in-loop -- the attempts are ordered fallbacks whose first success answers, so running them at once would spend the requests the ordering exists to save. */
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    /**
     What this attempt's program answered.
     */
    let answer: ProgramRun;
    try {
      answer = await runner({
        program: 'gh',
        args: [
          'api',
          '--method',
          'GET',
          path,
        ],
      },);
    }
    catch (error) {
      message = `the Actions API read ${path} could not be started: ${String(error,)}`;
      continue;
    }
    try {
      return answerOf({
        asked: `the Actions API read ${path}`,
        run: answer,
      },);
    }
    catch (error) {
      if (Error.isError(error,)) message = error.message;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(message,);
}

/**
 The text a caught value says, for a reason a reader acts on.

 @param error - what a read threw

 @returns the message, or the value as text when it is not an error

 @example
 ```ts
 reasonOf(new Error('not JSON')); // 'not JSON'
 ```
 */
function reasonOf(error: unknown,): string {
  return Error.isError(error,) ? error.message : String(error,);
}

//endregion Reading one answer

//region This run's jobs, matched by the name the workflow gives each

/**
 This run's jobs, by the name the workflow gives each of them.

 A job's `id` in this answer is the check run id its annotations are read with.

 @param answer - the parsed answer of this run's job list

 @returns each name and check run id, and each entry whose shape this module cannot read

 @throws {@link Error} when the answer holds no job list at all, which is not an empty list

 @example
 ```ts
 jobIdsOf({ jobs: [{ id: 7, name: 'heavy Linux checks' }] });
 ```
 */
function jobIdsOf({ answer, }: { readonly answer: unknown; },): ReadonlyMap<string, number> {
  if (((typeof answer) !== 'object') || (answer === null)) {
    throw new Error('this run\'s job list is not an object',);
  }
  /**
   The list the answer holds, or nothing when the API answered a shape this program does not know.
   */
  const jobs = (answer as { readonly jobs?: unknown; }).jobs;
  if (!Array.isArray(jobs,)) {
    throw new Error('this run\'s job list holds no jobs array',);
  }
  /**
   Each job's name and check run id, as far as the answer names them.
   */
  const ids = new Map<string, number>();
  for (const job of jobs as readonly unknown[]) {
    if (((typeof job) !== 'object') || (job === null)) continue;
    /**
     The job's name, which the workflow's `name:` is matched against.
     */
    const name: unknown = (job as { readonly name?: unknown; }).name;
    /**
     The identifier the annotations of that job are read with.
     */
    const id: unknown = (job as { readonly id?: unknown; }).id;
    if (((typeof name) !== 'string') || ((typeof id) !== 'number')) continue;
    // A name the list holds twice keeps its first entry: every entry of one name is one attempt of one job, and the
    // latest attempt is what this list was asked for.
    if (!ids.has(name,)) ids.set(name, id,);
  }
  return ids;
}

//endregion This run's jobs, matched by the name the workflow gives each

//region One check run's annotations

/**
 The message of every annotation one check run holds.

 @param answer - the parsed answer of one check run's annotations read

 @returns each annotation's own message, in the order the API listed them

 @throws {@link Error} when the answer is not a list, because a shape nobody can read is never "no annotation"

 @example
 ```ts
 messagesOf([{ message: 'Canceling since ... exists' }]);
 ```
 */
function messagesOf({ answer, }: { readonly answer: unknown; },): readonly string[] {
  if (!Array.isArray(answer,)) {
    throw new Error('the annotations answer is not a list of annotations',);
  }
  /**
   Every annotation's message, as far as the answer names one.
   */
  const messages: string[] = [];
  for (const annotation of answer as readonly unknown[]) {
    if (((typeof annotation) !== 'object') || (annotation === null)) {
      throw new Error('the annotations answer holds an entry that is not an annotation',);
    }
    /**
     The annotation's own message, which the replacement decision reads word for word.
     */
    const message: unknown = (annotation as { readonly message?: unknown; }).message;
    if ((typeof message) !== 'string') {
      throw new Error('the annotations answer holds an annotation with no message',);
    }
    messages.push(message,);
  }
  return messages;
}

//endregion One check run's annotations

//region The reads the last job makes

/**
 One cancelled job's annotations, read and matched to this run's job list.

 @param options - the job's id, this run's jobs by name, the repository and the program every read goes through

 @returns what the annotations say, or why nobody could read them

 @example
 ```ts
 await annotationOf({ job: 'heavy-linux', ids, repository: 'o/r', runner });
 ```
 */
async function annotationOf({
  job,
  ids,
  repository,
  runner,
}: {
  readonly job: string;
  readonly ids: ReadonlyMap<string, number>;
  readonly repository: string;
  readonly runner: ProgramRunner;
},): Promise<AnnotationRead> {
  /**
   The `name:` the workflow gives this job, which is the only thing the API names a job by.
   */
  const name = JOB_NAMES[job] ?? '';
  if (name === '') {
    return {
      kind: 'unread',
      message: `no job name is known for ${job}, so its check run cannot be found`,
    };
  }
  /**
   The check run id of the job carrying that name in this run.
   */
  const checkRun = ids.get(name,);
  if (checkRun === undefined) {
    return {
      kind: 'unread',
      message: `this run lists no job named "${name}", so the annotations of the job GitHub replaced cannot be found`,
    };
  }
  try {
    return {
      kind: 'read',
      messages: messagesOf({
        answer: await readAnswer({
          runner,
          path: `repos/${repository}/check-runs/${String(checkRun,)}/annotations${ANNOTATIONS_QUERY}`,
        },),
      },),
    };
  }
  catch (error) {
    return {
      kind: 'unread',
      message: reasonOf(error,),
    };
  }
}

/**
 What every cancelled job's annotations say, read from this run's own job list.

 A read that fails leaves its job unread; nothing here guesses, and no job is read that was not cancelled.

 @param options - the comparison's input and the program every read goes through

 @returns one answer per cancelled job, by job id

 @example
 ```ts
 await annotationsOf({ input, runner });
 ```
 */
export async function annotationsOf({
  input,
  runner,
}: {
  readonly input: StatusInput;
  readonly runner: ProgramRunner;
},): Promise<Readonly<Record<string, AnnotationRead>>> {
  /**
   The jobs this step has a question about, which are the ones GitHub reported as cancelled.
   */
  const cancelled = cancelledJobsOf({ input, },);
  if (cancelled.length === 0) return {};
  /**
   The repository the reads are addressed in, and this run's own identifier.
   */
  const { repository, runId, } = input.run;
  if ((repository === '') || (runId === '')) {
    /**
     Why no read could be addressed.
     */
    const missing = repository === '' ? REPOSITORY_VARIABLE : RUN_ID_VARIABLE;
    /**
     One unread answer per cancelled job, all with the same reason.
     */
    const unnamed: Record<string, AnnotationRead> = {};
    for (const job of cancelled) {
      unnamed[job] = {
        kind: 'unread',
        message: `${missing} is not set, so the annotations of a cancelled job cannot be read`,
      };
    }
    return unnamed;
  }
  /**
   This run's jobs, by the name the workflow gives each of them.
   */
  let ids: ReadonlyMap<string, number>;
  try {
    ids = jobIdsOf({
      answer: await readAnswer({
        runner,
        path: `repos/${repository}/actions/runs/${runId}/jobs${JOBS_QUERY}`,
      },),
    },);
  }
  catch (error) {
    /**
     What every cancelled job is told when this run's own job list could not be read.
     */
    const refusal = `this run's jobs could not be read (${reasonOf(error,)}), so no cancelled job's annotations can be found`;
    /**
     One unread answer per cancelled job, all with the same reason.
     */
    const unlisted: Record<string, AnnotationRead> = {};
    for (const job of cancelled) {
      unlisted[job] = {
        kind: 'unread',
        message: refusal,
      };
    }
    return unlisted;
  }
  /**
   Each cancelled job's annotations, read one job's own call at a time.
   */
  const answers = await Promise.all(cancelled.map(async function answerFor(job: string,): Promise<readonly [string, AnnotationRead]> {
    return [
      job,
      await annotationOf({
        job,
        ids,
        repository,
        runner,
      },),
    ] as const;
  },),);
  return Object.fromEntries(answers,);
}

/**
 The comparison's input with every cancelled job's annotations read into it.

 A run with nothing cancelled is answered as it came: this step asks GitHub nothing about a run where every job ran or was
 not selected.

 @param options - the comparison's input and the program every read goes through

 @returns the input, with `annotations` filled in

 @example
 ```ts
 const input = await withAnnotations({ input: inputOf(), runner: runProgram });
 ```
 */
export async function withAnnotations({
  input,
  runner,
}: {
  readonly input: StatusInput;
  readonly runner: ProgramRunner;
},): Promise<StatusInput> {
  return {
    ...input,
    annotations: await annotationsOf({
      input,
      runner,
    },),
  };
}

//endregion The reads the last job makes
