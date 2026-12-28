/**
 Formats the line that names the long checks beside a release that are still running or already red.

 @module
 */

import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import {
  releaseChecksStillGoing,
  releaseChecksThatDidNotPass,
  type RunJob,
  type RunOutcome,
} from './run-outcome.ts';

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
 Describe the long checks beside a release that still run or already ended red, and how to wait for them.

 @param outcome - what the run says about itself

 @param runLink - link of the run, used for a check that carries none

 @param waitCommand - command that waits for the checks too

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
}: {
  readonly outcome: RunOutcome;
  readonly runLink: string;
  readonly waitCommand: string;
}): Lookup<string> {
  /**
   Checks whose jobs have not ended.
   */
  const going = releaseChecksStillGoing(outcome);
  /**
   Checks that already ended red.
   */
  const red = releaseChecksThatDidNotPass(outcome);
  if ((going.length === 0) && (red.length === 0))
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
  if (going.length > 0)
    parts.push(`wait for them with: ${waitCommand}`);
  return foundValue(parts.join('; '));
}
