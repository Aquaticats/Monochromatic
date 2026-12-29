/**
 Asks GitHub what failed in one completed red run: the jobs of the run, the push-checks status job's red checks, and the
 job logs that say what is red. Only a red run's end calls this; a green run never asks GitHub.

 @module
 */

import {
  isGreenConclusion,
  jobsInAnswer,
  redChecksInStatusLog,
  redJobsOfCheck,
  type GithubJob,
  type GithubJobStep,
} from './github-run-failure-lines.ts';
import { failureLinesOfJobLog, } from './github-run-log-failure-lines.ts';
import {
  type CommandOutput,
  runCommandWithChildProcess,
} from './run-command.ts';
import { DEFAULT_GITHUB_REPOSITORY, } from './github-runs-list.ts';

//region The words the answer is written in

/**
 How long one ask of GitHub may take, in milliseconds.
 */
const ASK_TIMEOUT_MILLISECONDS: number = 60_000;

/**
 How many failed jobs of another workflow get their logs read.
 */
const MAX_JOB_LOGS_READ: number = 20;

/**
 How many characters of a failed ask's explanation the answer keeps.
 */
const ASK_ERROR_CHARACTERS: number = 300;

/**
 The name of the push-checks last job, whose log names every red check.
 */
export const PUSH_CHECKS_STATUS_JOB_NAME: string = 'one status for this commit';

/**
 The absence of a job log because GitHub did not answer.
 */
const NO_LOG: unique symbol = Symbol('the job log could not be read from GitHub');

/**
 One job's log, or the fact that GitHub did not answer for it.
 */
type LogAnswer = string | typeof NO_LOG;

/**
 One job of the run with the steps that failed in it.
 */
type RedJobEntry = {
  /**
   The job itself.
   */
  readonly job: GithubJob;

  /**
   The job's steps that did not pass or get skipped.
   */
  readonly failedSteps: readonly GithubJobStep[];
};

/**
 What reading one run's jobs answered: the jobs, or why GitHub did not answer.
 */
type JobsAnswer =
  | {
    /**
     Whether GitHub answered the run's jobs.
     */
    readonly found: true;

    /**
     The run's jobs.
     */
    readonly jobs: readonly GithubJob[];
  }
    | {
    /**
     Whether GitHub answered the run's jobs.
     */
      readonly found: false;

    /**
     Why GitHub did not answer.
     */
      readonly problem: string;
    };

//endregion The words the answer is written in

/**
 What a report of a red run prints, and what it could not ask GitHub.
 */
export type RedRunFailureReport = {
  /**
   The lines printed after the run's own line.
   */
  readonly lines: readonly string[];

  /**
   What GitHub did not answer, printed on standard error.
   */
  readonly problems: readonly string[];
};

/**
 Reads the first useful explanation from a failed command.

 @param output - what the command printed and how it ended

 @returns one line naming its failure, bounded

 @example
 ```ts
 const said = failureOfCommand(output);
 ```
 */
function failureOfCommand(output: CommandOutput,): string {
  /**
   The command's standard error with surrounding whitespace removed.
   */
  const stderrText = output.stderr
    .trim();
  /**
   Why the command never ran to an exit, when it never did.
   */
  const problemText = output.problem ?? '';
  /**
   What the failed call said, which is its standard error when it wrote one.
   */
  const said = (stderrText !== '')
    ? stderrText
    : ((problemText !== '')
      ? problemText
      : `gh exited with status ${String(output.status,)}`);
  /**
   That explanation on one line.
   */
  const oneLine = said.replaceAll(
    '\n',
    ' ',
  );
  return oneLine.slice(
    0,
    ASK_ERROR_CHARACTERS,
  );
}

/**
 Turns a failure into the one-line reason a problem carries.

 @param error - what was thrown

 @returns its text, bounded

 @example
 ```ts
 const said = failureReasonOf(error);
 ```
 */
function failureReasonOf(error: unknown,): string {
  /**
   The failure's text on one line.
   */
  const oneLine = String(error,)
    .replaceAll(
    '\n',
    ' ',
    );
  return oneLine.slice(
    0,
    ASK_ERROR_CHARACTERS,
  );
}

/**
 The line naming the command that repeats one job by its number.

 @param jobId - the job's number on GitHub

 @returns the command line

 @example
 ```ts
 const line = rerunJobLineOf({ jobId: 162874480294 });
 ```
 */
function rerunJobLineOf({ jobId, }: { readonly jobId: number },): string {
  return `  gh run rerun --job ${String(jobId,)} --repo ${DEFAULT_GITHUB_REPOSITORY}`;
}

/**
 Asks GitHub for the jobs of one run.

 @param runId - the run's number

 @returns the run's jobs

 @throws Error when gh fails or answers no jobs list

 @example
 ```ts
 const jobs = await readRunJobs({ runId: 52390750161 });
 ```
 */
async function readRunJobs({ runId, }: { readonly runId: number },): Promise<readonly GithubJob[]> {
  /**
   The run's number as a word.
   */
  const runText = String(runId,);
  /**
   What `gh run view --json jobs` answered.
   */
  const answer = await runCommandWithChildProcess({
    command: 'gh',
    words: [
      'run',
      'view',
      runText,
      '--repo',
      DEFAULT_GITHUB_REPOSITORY,
      '--json',
      'jobs',
    ],
    timeoutMilliseconds: ASK_TIMEOUT_MILLISECONDS,
  },);
  if (answer.status !== 0) {
    throw new Error(`gh run view ${runText} failed: ${failureOfCommand(answer,)}`,);
  }
  return jobsInAnswer({
    answer: JSON.parse(answer.stdout,),
  },);
}

/**
 Asks GitHub for one job's log.

 @param jobId - the job's number

 @returns the job's log text

 @throws Error when gh fails or answers no log

 @example
 ```ts
 const log = await readJobLog({ jobId: 162054638291 });
 ```
 */
async function readJobLog({ jobId, }: { readonly jobId: number },): Promise<string> {
  /**
   The API path of this job's log.
   */
  const path = `repos/${DEFAULT_GITHUB_REPOSITORY}/actions/jobs/${String(jobId,)}/logs`;
  /**
   What `gh api` answered.
   */
  const answer = await runCommandWithChildProcess({
    command: 'gh',
    words: [
      'api',
      '--allow-escape-sequences',
      path,
    ],
    timeoutMilliseconds: ASK_TIMEOUT_MILLISECONDS,
    // GitHub decides how long a log is: the wrapper's whole test run printed 59 MB (run 52401564526, 2026-12-28).
    outputBytes: Number.POSITIVE_INFINITY,
  },);
  if (answer.status !== 0) {
    throw new Error(`gh api ${path} failed: ${failureOfCommand(answer,)}`,);
  }
  return answer.stdout;
}

/**
 Reads one run's jobs or the reason GitHub did not answer.

 @param runId - the run's number

 @returns the jobs or the problem line

 @example
 ```ts
 const answer = await jobsOrProblemOf({ runId: 52390750161 });
 ```
 */
async function jobsOrProblemOf({ runId, }: { readonly runId: number },): Promise<JobsAnswer> {
  try {
    /**
     The run's jobs.
     */
    const jobs = await readRunJobs({ runId, },);
    return {
      found: true,
      jobs,
    };
  }
  catch (error) {
    return {
      found: false,
      problem: `could not read what failed from GitHub for run ${String(runId,)}: ${failureReasonOf(error,)}`,
    };
  }
}

/**
 Lists the failed jobs and steps of a run whose workflow has no push-checks status job, with the first lines of each job's
 log that say what is red.

 @param jobs - every job of the run

 @param logOf - reads one job's log, answering NO_LOG when GitHub did not answer

 @returns the lines printed after the run's line

 @example
 ```ts
 const lines = await genericFailureLines({ jobs, logOf });
 ```
 */
async function genericFailureLines({
  jobs,
  logOf,
}: {
  readonly jobs: readonly GithubJob[];
  readonly logOf: (jobId: number) => Promise<LogAnswer>;
},): Promise<readonly string[]> {
  /**
   Every job that ended red or has a step that did.
   */
  const redJobs: readonly RedJobEntry[] = jobs.map(function withFailedSteps(job,): RedJobEntry {
    return {
      job,
      failedSteps: job.steps
        .filter(function isFailedStep(step,) {
          return !isGreenConclusion({ conclusion: step.conclusion, },);
        },),
    };
  },)
    .filter(function isRedJob(entry,) {
      return (!isGreenConclusion({ conclusion: entry.job
        .conclusion, },)) || (entry.failedSteps
          .length
          > 0);
    },);
  if (redJobs.length === 0) {
    return ['no failed job or step appears in GitHub\'s jobs answer',];
  }
  /**
   The lines collected so far.
   */
  const lines: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one job's log at a time, at most the bound, so the order of the lines matches the job list. */
  for (const [index, entry,] of redJobs.entries()) {
    /**
     The job of this entry.
     */
    const { job, } = entry;
    /**
     The steps of this job that failed, empty when the job failed around them.
     */
    const { failedSteps, } = entry;
    /**
     Whether the job's own conclusion was success, hiding its failed step.
     */
    const endedSuccess = job.conclusion === 'success';
    if (endedSuccess) {
      lines.push(`job ${String(job.databaseId,)} "${job.name}" ended "success" but has failed steps:`,);
    }
    else {
      lines.push(`failed job ${String(job.databaseId,)} "${job.name}" (${job.conclusion === '' ? 'no conclusion' : job.conclusion}):`,);
    }
    lines.push(rerunJobLineOf({ jobId: job.databaseId, }),);
    for (const step of failedSteps) {
      if (endedSuccess) {
        lines.push(`  step ${String(step.number,)} "${step.name}" failed inside job ${String(job.databaseId,)} "${job.name}", which ended "success"`,);
      }
      else {
        lines.push(`  failed step ${String(step.number,)} "${step.name}" (${step.conclusion === '' ? 'no conclusion' : step.conclusion})`,);
      }
    }
    if (index < MAX_JOB_LOGS_READ) {
      /**
       The job's log, or NO_LOG when GitHub did not answer.
       */
      const log = await logOf(job.databaseId,);
      if ((typeof log) === 'symbol') continue;
      for (const line of failureLinesOfJobLog({ log, },)) {
        lines.push(`  ${line}`,);
      }
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (redJobs.length > MAX_JOB_LOGS_READ) {
    lines.push(`${String(redJobs.length - MAX_JOB_LOGS_READ,)} more red job(s) were named but their logs were not read`,);
  }
  return lines;
}

/**
 Builds what a red run prints after its line: every red check the push-checks status job named with its job and log
 causes, or the failed jobs and steps of another workflow.

 @param runId - the run's number

 @returns the lines and the problems GitHub left

 @example
 ```ts
 const report = await failureReportOfRun({ runId: 52390750161 });
 ```
 */
export async function failureReportOfRun({ runId, }: { readonly runId: number },): Promise<RedRunFailureReport> {
  /**
   The run's jobs, or why GitHub did not answer for them.
   */
  const jobsAnswer = await jobsOrProblemOf({ runId, },);
  if (!jobsAnswer.found) {
    return {
      lines: [],
      problems: [jobsAnswer.problem,],
    };
  }
  /**
   Every job of the run.
   */
  const { jobs, } = jobsAnswer;
  /**
   What GitHub did not answer while reading the job logs.
   */
  const problems: string[] = [];
  /**
   Each job's log already read, or NO_LOG when its read failed.
   */
  const logs = new Map<number, LogAnswer>();
  /**
   Reads one job's log once, answering NO_LOG when GitHub did not answer.

   @param jobId - the job's number

   @returns its log, or NO_LOG when it could not be read
   */
  async function logOf(jobId: number,): Promise<LogAnswer> {
    /**
     The log or failure this run already recorded for this job.
     */
    const held = logs.get(jobId,);
    if (held !== undefined) return held;
    try {
      /**
       The job's log as GitHub answered it.
       */
      const log = await readJobLog({ jobId, },);
      logs.set(
        jobId,
        log,
      );
      return log;
    }
    catch (error) {
      logs.set(
        jobId,
        NO_LOG,
      );
      problems.push(`could not read log of job ${String(jobId,)}: ${failureReasonOf(error,)}`,);
      return NO_LOG;
    }
  }
  /**
   The push-checks last job, whose log names every red check, when this run has one.
   */
  const statusJob = jobs.find(function isStatusJob(job,) {
    return job.name === PUSH_CHECKS_STATUS_JOB_NAME;
  },);
  if (statusJob !== undefined) {
    /**
     The status job's log, or NO_LOG when GitHub did not answer.
     */
    const statusLog = await logOf(statusJob.databaseId,);
    if ((typeof statusLog) !== 'symbol') {
      /**
       The red checks the status job named.
       */
      const redChecks = redChecksInStatusLog({ log: statusLog, },);
      if (redChecks.length > 0) {
        /**
         The lines collected for each red check.
         */
        const lines: string[] = [];
        /* oxlint-disable eslint/no-await-in-loop -- one red check after another so the printed lines keep the status job's order. */
        for (const check of redChecks) {
          /**
           The jobs of the run that carry this check.
           */
          const checkJobs = redJobsOfCheck({
            jobs,
            check,
          },);
          if (checkJobs.length === 0) {
            lines.push(`red check ${check.id} (job ${check.jobId}): no job with a record step for it in this run's jobs`,);
            continue;
          }
          for (const job of checkJobs) {
            lines.push(
              `red check ${check.id} (job ${String(job.databaseId,)}):`,
              rerunJobLineOf({ jobId: job.databaseId, }),
            );
            /**
             The red job's log, or NO_LOG when GitHub did not answer.
             */
            const log = await logOf(job.databaseId,);
            if ((typeof log) === 'symbol') continue;
            /**
             The first lines of the job log that say what is red.
             */
            const failureLines = failureLinesOfJobLog({ log, },);
            if (failureLines.length === 0) {
              lines.push(`  no cause line named in the job log; read job ${String(job.databaseId,)}`,);
            }
            else {
              for (const line of failureLines) lines.push(`  ${line}`,);
            }
          }
        }
        /* oxlint-enable eslint/no-await-in-loop */
        return {
          lines,
          problems,
        };
      }
    }
  }
  /**
   The failed jobs and steps another workflow's run names.
   */
  const lines = await genericFailureLines({
    jobs,
    logOf,
  },);
  return {
    lines,
    problems,
  };
}
