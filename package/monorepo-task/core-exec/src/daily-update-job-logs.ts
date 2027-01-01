/**
 Reads a run's jobs and the logs of chosen jobs as text, as GitHub's API answers them.

 @module
 */

import { readApi, } from './ci-push-checks-api-answer.ts';
import { READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import { JOB_QUERY, } from './ci-push-checks-records-runs.ts';
import { NAMESPACE_RUNNER_PREFIX, } from './namespace-machine-setup-inputs.ts';
import { stripAnsi, } from './strip-ansi-text.ts';
import type {
  CheckEffects,
  GhRequest,
  GhResult,
} from './daily-update-package-check-types.ts';

/**
 The repository as `gh api` fills it in, from the repository `gh` runs in or the one `GH_REPO` names.
 */
export const REPOSITORY = '{owner}/{repo}';

/**
 The flag with which `gh api` prints a log that holds color codes.
 */
const ESCAPES_FLAG = '--allow-escape-sequences';

/**
 One field of an API answer.

 @param value - the answer or a part of it

 @param key - the field's name

 @returns the field, or nothing for a value without it

 @example
 ```ts
 fieldOf({ value: { id: 1, }, key: 'id', },); // 1
 ```
 */
export function fieldOf({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): unknown {
  return ((typeof value) === 'object') && (value !== null) ? Reflect.get(
    value,
    key,
  ) : undefined;
}

/**
 A list field of an API answer.

 @param value - the answer

 @param key - the field's name

 @returns the list, empty when the field is none

 @example
 ```ts
 listOf({ value: { jobs: [], }, key: 'jobs', },);
 ```
 */
export function listOf({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): readonly unknown[] {
  /**
   The field.
   */
  const field = fieldOf({
    value,
    key,
  },);
  return Array.isArray(field,) ? field : [];
}

/**
 The jobs of one run, as GitHub answers them.

 @param gh - the update's `gh`

 @param runId - the run's number

 @returns the run's jobs

 @throws Error when the read fails or its answer is not JSON

 @example
 ```ts
 await runJobsOf({ gh, runId: 1 });
 ```
 */
export async function runJobsOf({
  gh,
  runId,
}: {
  readonly gh: CheckEffects['gh'];
  readonly runId: number;
},): Promise<readonly unknown[]> {
  return listOf({
    value: await readApi({
      runner: async function runGhRead({ args, },) {
        /**
         What `gh` answered.
         */
        const answer: GhResult = await gh({
          args,
          stdin: '',
        },);
        return {
          code: answer.exitCode,
          stdout: answer.stdout,
          stderr: answer.stderr,
        };
      },
      path: `repos/${REPOSITORY}/actions/runs/${String(runId,)}/jobs${JOB_QUERY}`,
      attempts: READ_ATTEMPTS,
    },),
    key: 'jobs',
  },);
}

/**
 One job's name and its log.
 */
export type NamedJobLog = {
  readonly name: string;
  readonly text: string;
};

/**
 Reads the logs of the jobs whose names start with one of the given prefixes.

 @param gh - the update's `gh`

 @param runId - the run's number

 @param jobNamePrefixes - the job name prefixes to read

 @returns the chosen jobs' names and logs, empty when no job matches

 @throws Error when a jobs read or a log read fails

 @example
 ```ts
 await runJobLogsOf({ gh, runId: 1, jobNamePrefixes: ['TypeScript package type checks and tests'] });
 ```
 */
export async function runJobLogsOf({
  gh,
  runId,
  jobNamePrefixes,
}: {
  readonly gh: CheckEffects['gh'];
  readonly runId: number;
  readonly jobNamePrefixes: readonly string[];
},): Promise<readonly NamedJobLog[]> {
  /**
   The jobs that ran on a GitHub machine and whose names start with one of the prefixes. A skipped job has no log, and
   asking for one would lose the whole run. The lists hold what a GitHub machine takes: the plan compares that with the
   faster Namespace machine to choose between them, so a time measured there would keep the next run on GitHub.
   */
  const chosen = (await runJobsOf({
    gh,
    runId,
  },))
    .filter(function printsMeasuredTimes(job: unknown,): boolean {
      if (fieldOf({
        value: job,
        key: 'conclusion',
      },) === 'skipped') return false;
      if (String(fieldOf({
        value: job,
        key: 'runner_name',
      },),)
        .startsWith(NAMESPACE_RUNNER_PREFIX,)) return false;
      /**
       The job's name.
       */
      const name = String(fieldOf({
        value: job,
        key: 'name',
      },),);
      return jobNamePrefixes.some(function startsWith(prefix: string,): boolean {
        return name.startsWith(prefix,);
      },);
    },);
  return await Promise.all(chosen.map(async function logOf(job: unknown,): Promise<NamedJobLog> {
    /**
     The job's identifier.
     */
    const id = fieldOf({
      value: job,
      key: 'id',
    },);
    if (((typeof id) !== 'number') && ((typeof id) !== 'string'))
      throw new Error(`job of run ${String(runId,)} has no identifier`,);
    return {
      name: String(fieldOf({
        value: job,
        key: 'name',
      },),),
      text: await readJobLog({
        gh,
        jobId: id,
      },),
    };
  },),);
}

/**
 Reads one job's log as plain text without terminal colors.

 @param gh - the update's `gh`

 @param jobId - the job's number

 @returns the job's log

 @throws Error when the log could not be read

 @example
 ```ts
 await readJobLog({ gh, jobId: 1 });
 ```
 */
export async function readJobLog({
  gh,
  jobId,
}: {
  readonly gh: (request: GhRequest) => Promise<GhResult>;
  readonly jobId: string | number;
},): Promise<string> {
  /**
   What `gh` answered.
   */
  const answer = await gh({
    args: [
      'api',
      '--method',
      'GET',
      // A job's log carries terminal colors, and `gh` refuses to print them without this flag (2.108.0).
      ESCAPES_FLAG,
      `repos/${REPOSITORY}/actions/jobs/${String(jobId,)}/logs`,
    ],
    stdin: '',
  },);
  if (answer.exitCode !== 0)
    throw new Error(`the log of job ${String(jobId,)} could not be read: ${answer.stderr
      .trim()}`,);
  return stripAnsi(answer.stdout,);
}
