/**
 Formats the lines that name the long checks beside a release, and the rehearsal report that reads them.

 @module
 */

import {
  failureExitCode,
  jobsNotDecidingRelease,
} from './constants.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import {
  completedStatus,
  describeRunFailures,
  describeRunOutcome,
  passingConclusions,
  releaseChecksStillGoing,
  releaseChecksThatDidNotPass,
  releaseJobsThatDidNotPass,
  type RunJob,
  type RunOutcome,
} from './run-outcome.ts';

/**
 The state of one long check beside a release.
 */
export type ReleaseCheckState = 'green' | 'red' | 'still going' | 'not run';

/**
 One long check and its state.
 */
export type ReleaseCheckJobState = {
  readonly name: string;
  readonly state: ReleaseCheckState;
  readonly jobs: readonly RunJob[];
};

/**
 Describe one check job with its state and link when one is known.

 @param job - check job

 @param state - status or conclusion to show

 @param runLink - link of the run, used when the job carries none

 @returns the job name, state and link
 */
function describedJob({
  job,
  state,
  runLink,
}: {
  readonly job: RunJob;
  readonly state: string;
  readonly runLink: string;
}): string {
  /**
   Link the job carries, when it carries one.
   */
  const { link } = job;
  if ((link !== undefined) && (link !== ''))
    return `${job.name} (${state}) ${link}`;
  return runLink === '' ? `${job.name} (${state})` : `${job.name} (${state}) ${runLink}`;
}

/**
 Whether a job name belongs to a check of a called workflow.

 @param name - calling job id of the check

 @param jobName - job name GitHub reports

 @returns true for a job of that check
 */
function belongsToCheck({
  name,
  jobName,
}: {
  readonly name: string;
  readonly jobName: string;
}): boolean {
  return (jobName === name) || jobName.startsWith(`${name} / `);
}

/**
 Read the state of each of the two long checks beside a wrapper release.

 @param outcome - what the run says about itself

 @returns one entry per check, in the order the workflow calls them

 @example
 ```ts
 releaseCheckStates(outcome);
 ```
 */
export function releaseCheckStates(outcome: RunOutcome): readonly ReleaseCheckJobState[] {
  return jobsNotDecidingRelease
    .map(function stateOf(name): ReleaseCheckJobState {
      /**
       The jobs of this check that GitHub listed.
       */
      const jobs = outcome.jobs
        .filter(function isOfCheck(job) {
          return belongsToCheck({
            name,
            jobName: job.name,
          });
        });
      if (jobs.length === 0)
        return {
          name,
          state: 'not run',
          jobs,
        };
      /**
       Whether a job of this check ended without passing.
       */
      const red = jobs.some(function didNotPass(job) {
        return (job.conclusion !== '') && (!passingConclusions.includes(job.conclusion));
      });
      if (red)
        return {
          name,
          state: 'red',
          jobs,
        };
      if (jobs.some(function isOpen(job) {
        return job.status !== completedStatus;
      }))
        return {
          name,
          state: 'still going',
          jobs,
        };
      if (jobs.some(function ranGreen(job) {
        return (job.conclusion === 'success') || (job.conclusion === 'neutral');
      }))
        return {
          name,
          state: 'green',
          jobs,
        };
      return {
        name,
        state: 'not run',
        jobs,
      };
    });
}

/**
 Whether a run's long checks belong to its crate: the registry names some for the crate, or one of them really started.

 The publish workflow holds the two checks for every crate, so GitHub lists them as skipped in the run of a crate that
 has none.

 @param outcome - what the run says about itself

 @param expectsChecks - true when the registry names long checks for the crate

 @returns whether a check that did not run is worth a line

 @example
 ```ts
 longChecksBelongToTheCrate({ outcome, expectsChecks: false });
 ```
 */
function longChecksBelongToTheCrate({
  outcome,
  expectsChecks,
}: {
  readonly outcome: RunOutcome;
  readonly expectsChecks: boolean;
}): boolean {
  if (expectsChecks)
    return true;
  /**
   The run's jobs that really started or still wait to.
   */
  const started = outcome.jobs
    .filter(function wasNotSkipped(job) {
      return job.conclusion !== 'skipped';
    });
  return started.some(function isCheckJob(job) {
    return jobsNotDecidingRelease.some(function belongs(name) {
      return belongsToCheck({
        name,
        jobName: job.name,
      });
    });
  });
}

/**
 Describe the long checks beside a release that still run, already ended red or were not run, and how to wait for them.

 @param outcome - what the run says about itself

 @param runLink - link of the run, used for a check that carries none

 @param waitCommand - command that waits for the checks too

 @param expectsChecks - true when the registry names long checks for the crate

 @returns one line, or a miss when every check passed or none exists

 @example
 ```ts
 describeReleaseCheckStatus({ outcome, runLink: '', waitCommand: 'crate-release-await --wait-for-checks 1 1.0.0' });
 ```
 */
export function describeReleaseCheckStatus({
  outcome,
  runLink,
  waitCommand,
  expectsChecks = false,
}: {
  readonly outcome: RunOutcome;
  readonly runLink: string;
  readonly waitCommand: string;
  readonly expectsChecks?: boolean;
}): Lookup<string> {
  /**
   Checks whose jobs have not ended.
   */
  const going = releaseChecksStillGoing(outcome);
  /**
   Checks that already ended red.
   */
  const red = releaseChecksThatDidNotPass(outcome);
  /**
   Whether this crate has long checks, so that one that did not run is worth a line.
   */
  const hasLongChecks = longChecksBelongToTheCrate({
    outcome,
    expectsChecks,
  });
  /**
   Checks of this crate whose jobs GitHub listed but which did not run.
   */
  const notRun = hasLongChecks
    ? releaseCheckStates(outcome)
      .filter(function skipped({
        state,
        jobs,
      }) {
        return (state === 'not run') && (jobs.length > 0);
      })
    : [];
  if ((going.length === 0)
    && (red.length === 0)
    && (notRun.length === 0))
    return missingValue('Every check passed or no long check exists.');
  /**
   Parts of the line, in reading order.
   */
  const parts: string[] = [];
  if (going.length > 0) {
    /**
     Running checks with their state and link.
     */
    const running = going
      .map(function describeRunning(job) {
        return describedJob({
          job,
          state: job.status,
          runLink,
        });
      })
      .join(', ');
    parts.push(`checks still running: ${running}`);
  }
  if (red.length > 0) {
    /**
     Red checks with their conclusion and link.
     */
    const failed = red
      .map(function describeRed(job) {
        return describedJob({
          job,
          state: job.conclusion,
          runLink,
        });
      })
      .join(', ');
    parts.push(`long checks already red: ${failed}`);
  }
  if (notRun.length > 0)
    parts.push(`long checks not run: ${notRun
      .map(function nameOf({ name }) {
        return name;
      })
      .join(', ')}`);
  if (going.length > 0)
    parts.push(`wait for them with: ${waitCommand}`);
  return foundValue(parts.join('; '));
}

/**
 Build the report of a rehearsal publish run, which publishes nothing and waits for both long checks.

 @param workflow - workflow file of the run

 @param runId - numeric identifier of the run

 @param outcome - what the run says about itself

 @param waitCommand - command that waits for long checks still going

 @param waitedForChecks - true when the wait followed the run until its long checks ended

 @returns the lines to print and whether the rehearsal is green

 @example
 ```ts
 formatRehearsalReport({ workflow: 'cargo-publish.yml', runId: '42', outcome, waitCommand: '', waitedForChecks: true });
 ```
 */
export function formatRehearsalReport({
  workflow,
  runId,
  outcome,
  waitCommand,
  waitedForChecks,
  expectsChecks = false,
  buildAndTestOnly = false,
}: {
  readonly workflow: string;
  readonly runId: string;
  readonly outcome: Lookup<RunOutcome>;
  readonly waitCommand: string;
  readonly waitedForChecks: boolean;
  readonly expectsChecks?: boolean;
  readonly buildAndTestOnly?: boolean;
}): {
  readonly lines: readonly string[];
  readonly ok: boolean;
} {
  if (!outcome.found)
    return {
      lines: [`${workflow} run ${runId}: ${outcome.reason}`],
      ok: false,
    };
  /**
   Whether the report names the two long checks.
   */
  const showChecks = (!buildAndTestOnly)
    && longChecksBelongToTheCrate({
      outcome: outcome.value,
      expectsChecks,
    });
  /**
   The states of the two long checks, when this crate has them.
   */
  const states = showChecks ? releaseCheckStates(outcome.value) : [];
  /**
   Check whose state is red.
   */
  const red = states.filter(function isRed({ state }) {
    return state === 'red';
  });
  /**
   Check whose state is not run.
   */
  const notRun = states.filter(function isNotRun({ state }) {
    return state === 'not run';
  });
  /**
   Check whose state is still going.
   */
  const going = states.filter(function isGoing({ state }) {
    return state === 'still going';
  });
  /**
   Deciding jobs that did not pass.
   */
  const decidingFailures = releaseJobsThatDidNotPass(outcome.value);
  /**
   Why the rehearsal is not green.
   */
  const problems = [
    ...decidingFailures.map(function describeDeciding(job) {
      return `job ${job.name} concluded ${job.conclusion}`;
    }),
    ...red.map(function describeRed({ name }) {
      return `long check ${name} is red`;
    }),
    ...notRun.map(function describeNotRun({ name }) {
      return `long check ${name} was not run`;
    }),
    ...(waitedForChecks
      ? going.map(function describeGoing({ name }) {
        return `long check ${name} is still going`;
      })
      : []),
  ];
  /**
   Lines naming the publish run, its failures, both checks and what the rehearsal did not check.
   */
  const lines = [
    describeRunOutcome({
      workflow,
      runId,
      outcome: outcome.value,
    }),
    ...describeRunFailures(outcome.value),
    ...states.map(function lineOf({
      name,
      state,
    }) {
      return `long check ${name}: ${state}`;
    }),
    ...((going.length === 0) || (waitCommand === '')
      ? []
      : [`wait for them with: ${waitCommand}`]),
    'crates.io and release assets: not checked, a rehearsal publishes nothing',
    problems.length === 0
      ? `REHEARSAL PASSED${going.length > 0 ? ': deciding jobs passed, long checks still going' : ''}`
      : `REHEARSAL CHECK FAILED: ${problems.join('; ')}`,
  ];
  return {
    lines,
    ok: problems.length === 0,
  };
}

/**
 Print the report of a rehearsal publish run.

 @param workflow - workflow file of the run

 @param runId - numeric identifier of the run

 @param outcome - what the run says about itself

 @param waitCommand - command that waits for long checks still going

 @param waitedForChecks - true when the wait followed the run until its long checks ended

 @param print - prints one line

 @returns zero when the rehearsal is green, the failure status otherwise

 @example
 ```ts
 printRehearsalReport({ workflow: 'cargo-publish.yml', runId: '42', outcome, waitCommand: '', waitedForChecks: true, print: console.log });
 ```
 */
export function printRehearsalReport({
  workflow,
  runId,
  outcome,
  waitCommand,
  waitedForChecks,
  expectsReleaseChecks = false,
  buildAndTestOnly = false,
  print,
}: {
  readonly workflow: string;
  readonly runId: string;
  readonly outcome: Lookup<RunOutcome>;
  readonly waitCommand: string;
  readonly waitedForChecks: boolean;
  readonly expectsReleaseChecks?: boolean;
  readonly buildAndTestOnly?: boolean;
  readonly print: (line: string) => void;
}): number {
  /**
   What the rehearsal reports and whether it is green.
   */
  const report = formatRehearsalReport({
    workflow,
    runId,
    outcome,
    waitCommand,
    waitedForChecks,
    expectsChecks: expectsReleaseChecks,
    buildAndTestOnly,
  });
  for (const line of report.lines)
    print(line);
  return report.ok ? 0 : failureExitCode;
}
