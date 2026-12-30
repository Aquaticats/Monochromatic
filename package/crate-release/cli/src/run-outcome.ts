import {
  jobsNotDecidingRelease,
  mergeJobName,
} from './constants.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { parseRunCreatedAt } from './run-results.ts';

/**
 Status a run and each of its jobs reports once it has ended; every other status means the run is still going, whether
 it is queued, waiting for a runner or running a job.
 */
export const completedStatus = 'completed';

/**
 Conclusion of a run or a job that passed.
 */
export const successConclusion = 'success';

/**
 Conclusions a job may hold without having failed its run: a skipped job never ran, and a neutral one reported nothing
 to fail. Every other conclusion of a finished job names what stopped the run.
 */
export const passingConclusions: readonly string[] = [
  'success',
  'skipped',
  'neutral',
];

/**
 One step of a job, as GitHub's jobs answer lists it.
 */
export type RunStep = {
  readonly name: string;
  readonly number: number;
  readonly status: string;
  readonly conclusion: string;
};

/**
 One job of a run, with what GitHub's jobs answer calls `id` under `databaseId`.
 */
export type RunJob = {
  /**
   Identifier of the job, which is also the identifier of its check run and so names its annotations; absent when the
   answer held none.
   */
  readonly databaseId?: number;
  /**
   Address of the job at GitHub, when the answer gave one.
   */
  readonly link?: string;
  readonly name: string;
  readonly status: string;
  readonly conclusion: string;
  readonly steps: readonly RunStep[];
};

/**
 What a run itself says about itself: the workflow it belongs to, its creation time, how far it got and what each of its
 jobs concluded.

 This is the only verdict the release helpers accept. `gh run watch --exit-status` exits 1 both for a run that concluded
 otherwise than success and for a failure of the watcher itself, such as an API call that errored while the run was
 still going, so its status says nothing about the run.
 */
export type RunOutcome = {
  readonly workflowName: string;
  readonly createdAt: string;
  readonly status: string;
  readonly conclusion: string;
  /**
   Which attempt of the run this answer describes, from one; a run whose failed jobs were started again has a higher
   one. Absent when the answer held none.
   */
  readonly attempt?: number;
  /**
   Address of the run at GitHub, when the answer gave one.
   */
  readonly link?: string;
  /**
   Branch the workflow ran on, when the answer gave one.
   */
  readonly headBranch?: string;
  readonly jobs: readonly RunJob[];
};

/**
 Read a conclusion that may be absent, which `gh` prints as an empty text.

 @param value - the field as the answer held it

 @returns the conclusion, or an empty text when the run has ended in no conclusion yet

 @example
 ```ts
 conclusionOf(null);
 ```
 */
function conclusionOf(value: unknown): string {
  return ((typeof value) === 'string') ? value : '';
}

/**
 Read the link an answer gave for a run or a job.

 @param value - the answer record

 @returns the first non-empty link of the forms GitHub uses, or nothing when it gave none

 @example
 ```ts
 linkOf({ html_url: 'https://github.com/o/r/actions/runs/1' });
 ```
 */
function linkOf(value: Readonly<Record<string, unknown>>): Lookup<string> {
  /**
   Address under the field GitHub's REST API uses.
   */
  const html = value.html_url;
  if (((typeof html) === 'string') && (html !== ''))
    return foundValue(html);
  /**
   Address under the field `gh run view` uses.
   */
  const recorded = value.url;
  if (((typeof recorded) === 'string') && (recorded !== ''))
    return foundValue(recorded);
  return missingValue('The answer holds no link.');
}

/**
 Read the steps of one job.

 @param job - one job as the answer held it

 @returns the steps in the order the answer lists them; empty when the job reports none

 @example
 ```ts
 parseSteps({ steps: [] });
 ```
 */
function parseSteps(job: Readonly<Record<string, unknown>>): readonly RunStep[] {
  if (!Array.isArray(job.steps))
    return [];
  return (job.steps as readonly unknown[])
    .flatMap(function toStep(step) {
      return isRecord(step)
        && ((typeof step.name) === 'string')
        && ((typeof step.status) === 'string')
        ? [{
          name: step.name as string,
          number: ((typeof step.number) === 'number') ? step.number as number : 0,
          status: step.status as string,
          conclusion: conclusionOf(step.conclusion),
        }]
        : [];
    });
}

/**
 Read the jobs of a run.

 @param jobs - the jobs as the pages of GitHub's answer list them

 @returns those that have a name and a status

 @example
 ```ts
 parseJobs([]);
 ```
 */
export function parseRunJobs(jobs: readonly unknown[]): readonly RunJob[] {
  return jobs
    .flatMap(function toJob(job) {
      if (!(isRecord(job)
        && ((typeof job.name) === 'string')
        && ((typeof job.status) === 'string')))
        return [];
      /**
       Link GitHub gave the job, when it gave one.
       */
      const link = linkOf(job);
      return [{
        ...(((typeof job.id) === 'number') ? { databaseId: job.id as number } : {}),
        ...(link.found ? { link: link.value } : {}),
        name: job.name as string,
        status: job.status as string,
        conclusion: conclusionOf(job.conclusion),
        steps: parseSteps(job),
      }];
    });
}

/**
 One page of the jobs of a run: how many jobs the run has in all, and the jobs of this page.
 */
export type JobsPage = {
  readonly total: number;
  readonly jobs: readonly unknown[];
};

/**
 Read a page of GitHub's answer about the jobs of a run.

 @param body - JSON text of `repos/<repository>/actions/runs/<run>/jobs`

 @returns the page, or a miss that says what the answer lacks

 @example
 ```ts
 parseJobsPage('{"total_count":0,"jobs":[]}');
 ```
 */
export function parseJobsPage(body: string): Lookup<JobsPage> {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if (!answer.found)
    return answer;
  if ((!isRecord(answer.value))
    || ((typeof answer.value
      .total_count) !== 'number')
    || (!Array.isArray(answer.value
      .jobs)))
    return missingValue('The jobs answer holds no total_count and list of jobs.');
  return foundValue({
    total: answer.value
      .total_count as number,
    jobs: answer.value
      .jobs as readonly unknown[],
  });
}

/**
 Read what a run says about itself from GitHub's answers about it and its jobs.

 @param run - JSON text of `repos/<repository>/actions/runs/<run>`

 @param jobs - the jobs of every page of its jobs

 @returns the outcome, or a miss that says what the run's answer lacks

 @example
 ```ts
 parseRunOutcome({ run: '{"name":"crate-release","created_at":"2026-11-11T00:55:54Z","status":"completed","conclusion":"success"}', jobs: [] });
 ```
 */
export function parseRunOutcome({
  run,
  jobs,
}: {
  readonly run: string;
  readonly jobs: readonly unknown[];
}): Lookup<RunOutcome> {
  /**
   Parsed answer.
   */
  const answer = parseJson(run);
  if (!answer.found)
    return answer;
  if (!isRecord(answer.value))
    return missingValue('The run answer is not a JSON object.');
  /**
   Creation time of the run, which the callers order runs by.
   */
  const createdAt = parseRunCreatedAt(run);
  if (!createdAt.found)
    return createdAt;
  /**
   How the run stands, as its own answer reports it: its workflow's name, its attempt, status and conclusion.
   */
  const {
    run_attempt: attempt,
    name: workflowName,
    status,
    conclusion,
    head_branch: headBranch,
  } = answer.value;
  if (((typeof workflowName) !== 'string') || (workflowName === ''))
    return missingValue('The run answer holds no workflow name.');
  if ((typeof status) !== 'string')
    return missingValue('The run answer holds no status.');
  /**
   Link GitHub gave the run, when it gave one.
   */
  const link = linkOf(answer.value);
  return foundValue({
    workflowName,
    createdAt: createdAt.value,
    status,
    conclusion: conclusionOf(conclusion),
    ...(((typeof attempt) === 'number') ? { attempt: attempt as number } : {}),
    ...(link.found ? { link: link.value } : {}),
    ...(((typeof headBranch) === 'string') ? { headBranch } : {}),
    jobs: parseRunJobs(jobs),
  });
}

/**
 Say whether a run has ended.

 @param outcome - what the run says about itself

 @returns true when the run has ended, whatever it concluded

 @example
 ```ts
 isRunCompleted(outcome);
 ```
 */
export function isRunCompleted(outcome: RunOutcome): boolean {
  return outcome.status === completedStatus;
}

/**
 Say whether a run ended successfully.

 @param outcome - what the run says about itself

 @returns true only for a run that ended with the success conclusion

 @example
 ```ts
 runPassed(outcome);
 ```
 */
export function runPassed(outcome: RunOutcome): boolean {
  return outcome.conclusion === successConclusion;
}

/**
 List the jobs of a run that have not ended, with their status.

 @param outcome - what the run says about itself

 @returns texts such as `build-binary (monochromatic-lint, x86_64-unknown-linux-gnu) (in_progress)`; empty when no job is going

 @example
 ```ts
 jobsStillGoing(outcome);
 ```
 */
export function jobsStillGoing(outcome: RunOutcome): readonly string[] {
  return outcome.jobs
    .filter(function isGoing(job) {
      return job.status !== completedStatus;
    })
    .map(function describe(job) {
      return `${job.name} (${job.status})`;
    });
}

/**
 Describe one run in one line, from what the run itself says.

 @param workflow - workflow file of the run

 @param runId - numeric run identifier

 @param outcome - what the run says about itself

 @returns a line that says whether the run ended and how, or which jobs it is still running

 @example
 ```ts
 describeRunOutcome({ workflow: 'cargo-publish.yml', runId: '42', outcome });
 ```
 */
export function describeRunOutcome({
  workflow,
  runId,
  outcome,
}: {
  readonly workflow: string;
  readonly runId: string;
  readonly outcome: RunOutcome;
}): string {
  if (isRunCompleted(outcome))
    return `${workflow} run ${runId}: completed with ${outcome.conclusion === '' ? 'no conclusion' : outcome.conclusion}`;
  /**
   Jobs the run has not ended, when it reports any.
   */
  const going = jobsStillGoing(outcome);
  return going.length === 0
    ? `${workflow} run ${runId} is still going: ${outcome.status}`
    : `${workflow} run ${runId} is still going: ${going.join(', ')}`;
}

/**
 List the jobs of a run that ended without passing.

 @param outcome - what the run says about itself

 @returns the jobs whose conclusion is neither empty nor one a passing run may hold

 @example
 ```ts
 jobsThatDidNotPass(outcome);
 ```
 */
export function jobsThatDidNotPass(outcome: RunOutcome): readonly RunJob[] {
  return outcome.jobs
    .filter(function didNotPass(job) {
      return (job.conclusion !== '') && (!passingConclusions.includes(job.conclusion));
    });
}

/**
 Whether a job's result decides whether a release is out.

 The jobs of a called workflow are named `<calling job> / <job>`, so the two long checks beside a wrapper release are
 recognized by their calling job and every other job counts, including one added later that nothing lists yet.

 @param name - the job name GitHub reports

 @returns false for a job of either long check, true for every other job

 @example
 ```ts
 isReleaseDecidingJobName('publish-crate (forbidden-strings)');
 ```
 */
export function isReleaseDecidingJobName(name: string): boolean {
  return !jobsNotDecidingRelease.some(function isCheckJob(callingJob) {
    return (name === callingJob) || name.startsWith(`${callingJob} / `);
  });
}

/**
 The jobs of a run split by whether they decide its release or are long checks beside it.
 */
export type ReleaseJobGroups = {
  readonly deciding: readonly RunJob[];
  readonly checks: readonly RunJob[];
};

/**
 Split a run's jobs into those that decide whether its release is out and the long checks beside it.

 @param outcome - what the run says about itself

 @returns the deciding jobs and the checks

 @example
 ```ts
 releaseJobGroups(outcome);
 ```
 */
export function releaseJobGroups(outcome: RunOutcome): ReleaseJobGroups {
  return {
    deciding: outcome.jobs
      .filter(function decidesRelease(job) {
        return isReleaseDecidingJobName(job.name);
      }),
    checks: outcome.jobs
      .filter(function isCheck(job) {
        return !isReleaseDecidingJobName(job.name);
      }),
  };
}

/**
 Whether every job of a run that decides its release ended and passed, leaving only a check still open.

 @param outcome - what the run says about itself

 @returns true when the run may be cancelled for the next release of its crate

 @example
 ```ts
 decidingJobsPassedAndOnlyChecksOpen(outcome);
 ```
 */
export function decidingJobsPassedAndOnlyChecksOpen(outcome: RunOutcome): boolean {
  /**
   The run's deciding jobs and long checks.
   */
  const groups = releaseJobGroups(outcome);
  /**
   The last deciding job, which needs every other deciding job.
   */
  const last = outcome.jobs
    .find(function isMerge(job) {
      return job.name === mergeJobName;
    });
  if ((last === undefined)
    || (last.status !== completedStatus)
    || (!passingConclusions.includes(last.conclusion)))
    return false;
  /**
   The run's deciding jobs and long checks.
   */
  const {
    deciding,
    checks,
  } = groups;
  /**
   Whether every deciding job ended and passed.
   */
  const decidingPassed = (deciding.length > 0)
    && deciding.every(function endedPassed(job) {
      return (job.status === completedStatus) && passingConclusions.includes(job.conclusion);
    });
  /**
   Whether a check is still open.
   */
  const checkOpen = checks.some(function isOpen(job) {
    return job.status !== completedStatus;
  });
  return decidingPassed && checkOpen;
}

/**
 Whether a job finished without passing.

 @param job - one job of the run

 @returns true when the job has a conclusion that is not a passing one

 @example
 ```ts
 jobDidNotPass({ name: 'merge-release', status: 'completed', conclusion: 'failure', steps: [] });
 ```
 */
function jobDidNotPass(job: RunJob): boolean {
  return (job.conclusion !== '') && (!passingConclusions.includes(job.conclusion));
}

/**
 List the long checks beside a release that have not ended.

 @param outcome - what the run says about itself

 @returns the check jobs still open, in answer order

 @example
 ```ts
 releaseChecksStillGoing(outcome);
 ```
 */
export function releaseChecksStillGoing(outcome: RunOutcome): readonly RunJob[] {
  /**
   The run's deciding jobs and long checks.
   */
  const groups = releaseJobGroups(outcome);
  return groups.checks
    .filter(function isOpen(job) {
      return job.status !== completedStatus;
    });
}

/**
 List the long checks beside a release that ended without passing.

 @param outcome - what the run says about itself

 @returns the check jobs that did not pass, in answer order

 @example
 ```ts
 releaseChecksThatDidNotPass(outcome);
 ```
 */
export function releaseChecksThatDidNotPass(outcome: RunOutcome): readonly RunJob[] {
  /**
   The run's deciding jobs and long checks.
   */
  const groups = releaseJobGroups(outcome);
  return groups.checks
    .filter(jobDidNotPass);
}

/**
 List the jobs of a run that decide whether a release is out and ended without passing.

 @param outcome - what the run says about itself

 @returns the deciding jobs whose conclusion is not a passing one; empty when every deciding job passed

 @example
 ```ts
 releaseJobsThatDidNotPass(outcome);
 ```
 */
export function releaseJobsThatDidNotPass(outcome: RunOutcome): readonly RunJob[] {
  /**
   The run's deciding jobs and long checks.
   */
  const groups = releaseJobGroups(outcome);
  return groups.deciding
    .filter(jobDidNotPass);
}

/**
 List the jobs of a run that did not pass, each with the step that did not pass.

 @param outcome - what the run says about itself

 @returns one line per such job; empty when every job passed, was skipped or was neutral

 @example
 ```ts
 describeRunFailures(outcome);
 ```
 */
export function describeRunFailures(outcome: RunOutcome): readonly string[] {
  return jobsThatDidNotPass(outcome)
    .map(function describe(job) {
      /**
       First step of the job that did not pass, in the order the answer lists them.
       */
      const step = job.steps
        .find(function didNotPassEither(candidate) {
          return (candidate.conclusion !== '') && (!passingConclusions.includes(candidate.conclusion));
        });
      return step === undefined
        ? `job ${job.name} concluded ${job.conclusion}`
        : `job ${job.name} concluded ${job.conclusion} at step ${JSON.stringify(step.name)}`;
    });
}
