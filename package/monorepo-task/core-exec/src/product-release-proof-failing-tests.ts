/**
 Names the tests that failed, for the refusal of a release: a run's records name the red crate, and the log of the job
 that ran it names the tests. It is read after the refusal is decided and only adds to what is said, so a log that cannot
 be read changes nothing but the message.

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

import { readApi, } from './ci-push-checks-api-answer.ts';
import { JOB_QUERY, } from './ci-push-checks-records-runs.ts';
import { withoutColorCodes, } from './ci-push-checks-rust-tests-task.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';
import type { Suite, } from './product-release-proof-needs.ts';

/**
 What marks a line of a log as naming a test that failed: nextest's verdicts, and the line the Android app's host checks
 end a failed task with.
 */
const FAILED_TEST_MARKS: readonly string[] = [
  'FAIL [',
  'SIGSEGV [',
  'SIGABRT [',
  'TIMEOUT [',
  'FAILED: ',
];

/**
 How many failing lines a refusal quotes for one suite.
 */
const LINES_QUOTED = 5;

/**
 The failing lines of one job's log that belong to one suite, as the log prints them after its time stamps. A crate's
 lines stand in the groups the Rust tests step opens for it; a check as a whole has every failing line of the job.

 @param log - the job's log

 @param suite - the suite

 @returns the lines, each once, in the order the log has them

 @example
 ```ts
 failingLinesIn({ log: '2026-01-01T00:00:00Z FAIL [ 1s] (1/1) a b', suite: { name: 'x', checkId: 'x', folder: '' } });
 ```
 */
export function failingLinesIn({
  log,
  suite,
}: {
  readonly log: string;
  readonly suite: Suite;
},): readonly string[] {
  /**
   The lines found, without repeats.
   */
  const found = new Set<string>();
  /**
   Whether the line being read stands in a group of the suite's.
   */
  const reading = { inside: suite.folder === '', };
  for (const raw of log.split('\n',)) {
    /**
     The line without colors, the carriage return of a Windows log, and its time stamp.
     */
    const line = withoutColorCodes(raw,)
      .trimEnd()
      .replace(
        /^\S+Z /u,
        '',
      );
    if ((suite.folder !== '') && line.startsWith('##[group]',))
      reading.inside = line.startsWith(`##[group]${suite.folder}: `,);
    else if ((suite.folder !== '') && line.startsWith('##[endgroup]',))
      reading.inside = false;
    else if (reading.inside && FAILED_TEST_MARKS.some(function marks(mark: string,): boolean {
      return line.includes(mark,);
    },))
      found.add(line.trim(),);
  }
  return [...found,];
}

/**
 The numbers of the failed jobs of one run.

 @param answer - the run's jobs, as the API answers them

 @returns the numbers

 @example
 ```ts
 failedJobsOf({ jobs: [{ id: 1, conclusion: 'failure' }] }); // [1]
 ```
 */
function failedJobsOf(answer: unknown,): readonly number[] {
  /**
   The list the answer holds.
   */
  const jobs = ((typeof answer) === 'object') && (answer !== null) ? Reflect.get(
    answer,
    'jobs',
  ) : undefined;
  return (Array.isArray(jobs,) ? jobs as readonly unknown[] : [])
    .filter(function failed(job: unknown,): boolean {
      return ((typeof job) === 'object') && (job !== null) && (Reflect.get(
        job,
        'conclusion',
      ) === 'failure');
    },)
    .map(function numberOf(job: unknown,): number {
      return Number(Reflect.get(
        job as object,
        'id',
      ),);
    },);
}

/**
 The failing tests of one suite in one run, as far as the logs of its failed jobs name them.

 @param runner - the program every read goes through

 @param repository - the repository

 @param runId - the run

 @param suite - the red or unpassed suite

 @param attempts - how many times the job list may be read

 @returns a few lines that name them, none when the logs name none or cannot be read

 @example
 ```ts
 await failingTestsOf({ runner, repository: 'o/n', runId: 1, suite, attempts: 3 });
 ```
 */
export async function failingTestsOf({
  runner,
  repository,
  runId,
  suite,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly runId: number;
  readonly suite: Suite;
  readonly attempts: number;
},): Promise<readonly string[]> {
  /**
   The run's failed jobs.
   */
  const jobs = failedJobsOf(await readApi({
    runner,
    path: `repos/${repository}/actions/runs/${String(runId,)}/jobs${JOB_QUERY}`,
    attempts,
  },),);
  /**
   Their logs; one that cannot be read gives nothing.
   */
  const logs = await Promise.all(jobs.map(async function logOf(job: number,): Promise<string> {
    /**
     What the read answered.
     */
    const answer = await runner({
      program: 'gh',
      args: [
        'api',
        '--method',
        'GET',
        `repos/${repository}/actions/jobs/${String(job,)}/logs`,
      ],
    },);
    return answer.code === 0 ? answer.stdout : '';
  },),);
  return logs
    .flatMap(function linesOfLog(log: string,): readonly string[] {
      return failingLinesIn({
        log,
        suite,
      },);
    },)
    .slice(
      0,
      LINES_QUOTED,
    );
}
