/**
 Finding the finished `plugin-bundles` run of the update's commit and reading what its step and log say.

 Only runs a writer of this repository started are read: a pull request's run is never taken.

 @module
 */

import { stripAnsi, } from './strip-ansi-text.ts';
import type { CheckEffects, } from './daily-update-package-check-types.ts';
import {
  apiAnswer,
  idTextOf,
  jsonOf,
  PLUGIN_BUNDLES_CHECK_STEP_NAME,
  REPOSITORY,
  runsListed,
  type ListedRun,
} from './daily-update-plugin-bundles-gh.ts';
import {
  EVENTS_ONLY_WRITERS_START,
  isRecord,
  textFieldOf,
} from './take-plugin-bundles-programs.ts';

//region Constants

/**
 How many build failure lines a thrown error names.
 */
const MAX_FAILURE_LINES = 5;

//endregion Constants

//region Reading one run's step

/**
 The step of a run that checks the committed plugin bundles.
 */
type PluginBundlesStep = {
  /**
   Whether the run has such a step.
   */
  readonly found: boolean;
  /**
   The step's conclusion, empty when GitHub reported none.
   */
  readonly conclusion: string;
  /**
   The job holding it, empty when the step was not found.
   */
  readonly jobId: string;
};

/**
 The `plugin-bundles` step of one run.

 @param checkEffects - the outside world of the report

 @param runId - run number

 @returns the step, or that the run has none

 @throws Error when the jobs cannot be read

 @example
 ```ts
 await pluginBundlesStepOf({ checkEffects, runId: '123', },);
 ```
 */
async function pluginBundlesStepOf({
  checkEffects,
  runId,
}: {
  readonly checkEffects: CheckEffects;
  readonly runId: string;
},): Promise<PluginBundlesStep> {
  /**
   The parsed answer of the run's jobs.
   */
  const answer = await jsonOf({
    checkEffects,
    path: `repos/${REPOSITORY}/actions/runs/${runId}/jobs?filter=latest&per_page=100`,
    what: `the jobs of run ${runId}`,
  },);
  /**
   The jobs the answer lists.
   */
  const jobs = isRecord(answer,) && Array.isArray(answer.jobs,) ? answer.jobs : [];
  for (const job of jobs) {
    if (!isRecord(job,)) continue;
    /**
     The steps of this job.
     */
    const steps = Array.isArray(job.steps,) ? job.steps : [];
    for (const step of steps) {
      if (!isRecord(step,)) continue;
      if (textFieldOf({
        record: step,
        field: 'name',
      },) !== PLUGIN_BUNDLES_CHECK_STEP_NAME) continue;
      return {
        found: true,
        conclusion: textFieldOf({
          record: step,
          field: 'conclusion',
        },),
        jobId: idTextOf({ record: job, },),
      };
    }
  }
  return {
    found: false,
    conclusion: '',
    jobId: '',
  };
}

//endregion Reading one run's step

//region Finding the run

/**
 What a finished run of the update's commit already says of `plugin-bundles`.
 */
export type FoundPluginBundlesRun =
  | { readonly kind: 'none' }
    | { readonly kind: 'not-red' }
    | {
      readonly kind: 'red';
      readonly runId: string
    };

/**
 A finished run of the update's commit that ran `plugin-bundles`, or that it has none.

 @param checkEffects - the outside world of the report

 @param commit - the update's commit

 @returns the red run, that the check did not turn red, or that no run holds its result

 @throws Error when GitHub's answer cannot be read

 @example
 ```ts
 await findCompletedPluginBundlesRun({ checkEffects, commit: 'abc', },);
 ```
 */
export async function findCompletedPluginBundlesRun({
  checkEffects,
  commit,
}: {
  readonly checkEffects: CheckEffects;
  readonly commit: string;
},): Promise<FoundPluginBundlesRun> {
  /**
   The runs GitHub listed for the commit.
   */
  const runs = await runsListed({
    checkEffects,
    query: `head_sha=${encodeURIComponent(commit,)}&per_page=100`,
  },);
  /**
   Finished writer runs of the update's commit.
   */
  const candidates = runs.filter(function isFinishedWriterRun(run: ListedRun,): boolean {
    return (run.headSha === commit)
      && EVENTS_ONLY_WRITERS_START.includes(run.event,)
      && (run.status === 'completed')
      && ((run.conclusion === 'success') || (run.conclusion === 'failure'));
  },);
  /**
   Each candidate run with its `plugin-bundles` step.
   */
  const checks = await Promise.all(candidates.map(async function stepFor(run: ListedRun,) {
    return {
      run,
      step: await pluginBundlesStepOf({
        checkEffects,
        runId: run.id,
      },),
    };
  },),);
  for (const checked of checks) {
    if (!checked.step
      .found) continue;
    if (checked.step
      .conclusion
      === 'failure') return {
        kind: 'red',
        runId: checked.run
          .id,
      };
    if ((checked.step
      .conclusion
      === 'success') || (checked.step
        .conclusion
        === 'skipped'))
      return { kind: 'not-red', };
  }
  return { kind: 'none', };
}

//endregion Finding the run

//region Reading the outcome

/**
 Whether one red run's log names a bundle build that failed.

 @param log - the job's log, with terminal colors stripped

 @returns the build failure lines, empty when the build did not fail

 @example
 ```ts
 buildFailureLinesOf('::error::plugin x (package/x): its build failed with exit status 1');
 ```
 */
function buildFailureLinesOf(log: string,): readonly string[] {
  return log.split('\n',)
    .filter(function namesBuildFailure(line: string,): boolean {
      return line.includes('its build failed with exit status',)
        || line.includes('reading what its build changed failed with exit status',);
    },)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },);
}

/**
 What one run's `plugin-bundles` step came to.

 @param checkEffects - the outside world of the report

 @param runId - run number

 @param started - whether this update started the run

 @returns whether the check was red

 @throws Error when a started run did not run the check, when a bundle build failed, or when GitHub did not answer

 @example
 ```ts
 await pluginBundlesRunOutcome({ checkEffects, runId: '123', started: false, },);
 ```
 */
export async function pluginBundlesRunOutcome({
  checkEffects,
  runId,
  started,
}: {
  readonly checkEffects: CheckEffects;
  readonly runId: string;
  readonly started: boolean;
},): Promise<{ readonly red: boolean }> {
  /**
   The run's `plugin-bundles` step.
   */
  const step = await pluginBundlesStepOf({
    checkEffects,
    runId,
  },);
  if (!step.found) {
    if (!started) return { red: false, };
    throw new Error(`the plugin-bundles check of run ${runId} did not run`,);
  }
  if (step.conclusion !== 'failure') {
    if ((step.conclusion === 'success') || (step.conclusion === 'skipped')
      || (!started)) return { red: false, };
    throw new Error(
      `the plugin-bundles check of run ${runId} ended ${
        step.conclusion === '' ? 'without a conclusion' : `with conclusion ${step.conclusion}`
      }`,
    );
  }
  /**
   The answer of the job log read.
   */
  const answer = await apiAnswer({
    checkEffects,
    args: [
      'api',
      '--method',
      'GET',
      '--allow-escape-sequences',
      `repos/${REPOSITORY}/actions/jobs/${step.jobId}/logs`,
    ],
    what: `the log of job ${step.jobId} of run ${runId}`,
  },);
  /**
   Lines naming a bundle build that failed.
   */
  const failures = buildFailureLinesOf(stripAnsi(answer.stdout,),);
  /**
   The first build failure lines, for the thrown message.
   */
  const namedFailures = failures.slice(
    0,
    MAX_FAILURE_LINES,
  )
    .join('; ',);
  if (failures.length > 0) {
    throw new Error(
      `the plugin-bundles run ${runId} could not build a bundle: ${namedFailures}`,
    );
  }
  return { red: true, };
}

//endregion Reading the outcome
