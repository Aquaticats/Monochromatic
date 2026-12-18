#!/usr/bin/env node

/**
 The last job of `.github/workflows/push-checks.yml`: the one status the finishing run's commit gets.

 The comparison itself is `ci-push-checks-status-logic.ts` beside this file; this entry reads the variables the workflow
 hands over and ends the step with the run's answer. A run that starts keeps every job it selected, so a cancelled job
 stays red and no annotation read can replace its checks with a later run's.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node and no dependency
 installed.

 @example
 ```bash
 PLAN='{"checks-run":"lint","lint-outcome":"success"}' node package/monorepo-task/core-exec/src/ci-push-checks-status.ts
 ```
 */

import {
  verdictOf,
  type CheckReport,
} from './ci-push-checks-status-logic.ts';
import { inputOf, } from './ci-push-checks-status-input.ts';
import {
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The number of parts that is no failure at all.
 */
const NO_FAILURES = 0;

/**
 Reports the run and ends the step with the status the commit gets.

 @throws {@link StepExitError} With status 1 when the run is not green

 @example
 ```ts
 await runStatusStep();
 ```
 */
function runStatusStep(): Promise<void> {
  /**
   The run's answer.
   */
  const report = verdictOf({ input: inputOf(), },);
  for (const check of report.checks) {
    say(`${check.verdict
      .padEnd(10,)} ${check.id}: ${check.detail}`,);
  }
  for (const job of report.failedJobs) {
    sayOnStandardError(`::error::${job}`,);
  }
  say(`${String(report.planned,)} check(s) planned, ${String(report.notNeeded,)} not needed at this commit`,);
  if (report.problem !== '') {
    sayOnStandardError(`::error::${report.problem}`,);
    throw new StepExitError(1,);
  }
  /**
   The checks that did not pass, which the summary line names by count.
   */
  const failedChecks = report.checks
    .filter(function isRed(check: CheckReport,): boolean {
      return ((check.verdict === 'failed') || (check.verdict === 'unreadable'));
    },);
  /**
   How many parts of the run did not pass: the checks and the jobs that failed outside them.
   */
  const failedParts = failedChecks.length
    + report.failedJobs
      .length;
  if (failedParts !== NO_FAILURES) {
    sayOnStandardError(`::error::${String(failedParts,)} part(s) of this run did not pass; each one is named above, and this commit's status is red.`,);
    throw new StepExitError(1,);
  }
  say('Every planned check passed; this commit\'s status is green.',);
  // The step reads and reports without waiting on anything; runStep awaits a promise, so the green end hands it a settled one.
  return Promise.resolve();
}

await runStep(runStatusStep,);
