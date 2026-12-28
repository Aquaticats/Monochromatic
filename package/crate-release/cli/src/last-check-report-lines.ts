/**
 The words one release check's report line is made of, and the verdict of its last finished run.

 @module
 */

import {
  defaultWorkflow,
  workingDirectoryRepository,
} from './constants.ts';
import {
  oneLine,
} from './last-check-github-answers.ts';
import type {
  CheckCandidate,
} from './last-check-github-reader.ts';
import type {
  Lookup,
} from './lookup.ts';
import type {
  ReleaseCheckSpec,
} from './release-checks.ts';
import {
  passingConclusions,
} from './run-outcome.ts';

/**
 What a finished run says about the check.
 */
export type CheckVerdict = 'green' | 'red' | 'cancelled';

/**
 Put the number of commits after a checked commit into the words of the report line.

 @param count - the count, or why git could not give it

 @returns a phrase that reads after the comma following the time

 @example
 ```ts
 commitsAfterText();
 ```
 */
export function commitsAfterText(count: Lookup<number>): string {
  if (!count.found)
    return `commits of this package after it not counted (${oneLine(count.reason)})`;
  return count.value === 1
    ? '1 commit of this package after it'
    : `${String(count.value)} commits of this package after it`;
}

/**
 Decide a candidate run's verdict, from the run itself or from its called jobs.

 @param candidate - standalone run or cargo-publish run with the check's called jobs

 @returns green, red or cancelled

 @example
 ```ts
 verdictOf();
 ```
 */
export function verdictOf(candidate: CheckCandidate): CheckVerdict {
  if (!candidate.called)
    return candidate.run
      .conclusion
      === 'success'
      ? 'green'
      : (candidate.run
        .conclusion
        === 'cancelled' ? 'cancelled' : 'red');
  if ((candidate.run
    .conclusion
    === 'cancelled')
    || candidate.jobs
      .some(function isCancelled(job) {
        return job.conclusion === 'cancelled';
      }))
    return 'cancelled';
  return candidate.jobs
    .some(function didNotPass(job) {
      return !passingConclusions.includes(job.conclusion);
    })
    ? 'red'
    : 'green';
}

/**
 Link GitHub gives a run.

 @param candidate - run

 @param repo - repository of the report, when named

 @returns the run's address

 @example
 ```ts
 runLink();
 ```
 */
export function runLink({
  candidate,
  repo,
}: {
  readonly candidate: CheckCandidate;
  readonly repo?: string;
}): string {
  return candidate.run
    .htmlUrl
    === ''
    ? `https://github.com/${repo ?? workingDirectoryRepository}/actions/runs/${candidate.run
      .id}`
    : candidate.run
      .htmlUrl;
}

/**
 The line saying no finished run exists.

 @param check - the check

 @returns one plain line

 @example
 ```ts
 noFinishedLine();
 ```
 */
export function noFinishedLine(check: ReleaseCheckSpec): string {
  return `last ${check.name}: no finished run of ${check.workflow} or of its called jobs in ${defaultWorkflow} at GitHub`;
}

/**
 The line saying GitHub could not be asked.

 @param check - the check

 @param reason - why it could not be asked

 @returns one plain line

 @example
 ```ts
 unreachableLine();
 ```
 */
export function unreachableLine({
  check,
  reason,
}: {
  readonly check: ReleaseCheckSpec;
  readonly reason: string;
}): string {
  return `last ${check.name}: could not ask GitHub: ${oneLine(reason)}`;
}

/**
 The line of a cancelled run.

 @param check - the check

 @param link - the run link

 @param details - the run details

 @returns one plain line

 @example
 ```ts
 cancelledLine();
 ```
 */
export function cancelledLine({
  check,
  link,
  details,
}: {
  readonly check: ReleaseCheckSpec;
  readonly link: string;
  readonly details: string;
}): string {
  return `last ${check.name}: run ${link} was cancelled (${details})`;
}

/**
 The line of a green run.

 @param check - the check

 @param link - the run link

 @param details - the run details

 @returns one plain line

 @example
 ```ts
 greenLine();
 ```
 */
export function greenLine({
  check,
  link,
  details,
}: {
  readonly check: ReleaseCheckSpec;
  readonly link: string;
  readonly details: string;
}): string {
  return `last ${check.name}: ${details}: nothing red; ${link}`;
}

/**
 The line of a red run whose log is gone.

 @param check - the check

 @param link - the run link

 @param details - the run details

 @param reason - why the log is gone

 @returns one plain line

 @example
 ```ts
 logGoneLine();
 ```
 */
export function logGoneLine({
  check,
  link,
  details,
  reason,
}: {
  readonly check: ReleaseCheckSpec;
  readonly link: string;
  readonly details: string;
  readonly reason: string;
}): string {
  return `last ${check.name}: run ${link} is red (${details}), but its log is gone: ${oneLine(reason)}`;
}

/**
 The line of a red run with its red test and stage names.

 @param check - the check

 @param link - the run link

 @param details - the run details

 @param tests - red test names

 @param stages - red stage names

 @returns one plain line

 @example
 ```ts
 redLine();
 ```
 */
export function redLine({
  check,
  link,
  details,
  tests,
  stages,
}: {
  readonly check: ReleaseCheckSpec;
  readonly link: string;
  readonly details: string;
  readonly tests: readonly string[];
  readonly stages: readonly string[];
}): string {
  if ((tests.length === 0) && (stages.length === 0))
    return `last ${check.name}: ${details}: red, but no red test or stage was named; ${link}`;
  return `last ${check.name}: ${details}: red tests: ${tests.length === 0 ? 'none named' : tests.join(', ')}; red stages: ${stages.length === 0 ? 'none named' : stages.join(', ')}; ${link}`;
}
