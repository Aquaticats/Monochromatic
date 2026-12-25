#!/usr/bin/env node

/**
 The last job of `.github/workflows/push-checks.yml`: the one status the finishing run's commit gets.

 The comparison itself is `ci-push-checks-status-logic.ts` beside this file; this entry reads the variables the workflow
 hands over and ends the step with the run's answer. The log starts with the checks that did not pass, each with its job. A run that starts keeps every job it selected, so a cancelled job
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
 The number of checks or jobs that is no failure at all.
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
  /**
   The checks that did not pass.
   */
  const failedChecks = report.checks
    .filter(function isRed(check: CheckReport,): boolean {
      return ((check.verdict === 'failed') || (check.verdict === 'unreadable'));
    },);
  /**
   Those checks by name, each with the job whose log holds it.
   */
  const failedNames = failedChecks.map(function nameOf(check: CheckReport,): string {
    return `${check.id} (job ${check.job})`;
  },)
    .join(', ',);
  // What did not pass stands first, so no reader has to search the list of every check for it.
  if (failedChecks.length !== NO_FAILURES) {
    say(`${String(failedChecks.length,)} check(s) did not pass: ${failedNames}`,);
    for (const check of failedChecks) {
      say(`  ${check.id}, in the job "${check.job}": ${check.detail}`,);
    }
    say('Every check of this run:',);
  }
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
  if (failedChecks.length !== NO_FAILURES) {
    sayOnStandardError(`::error title=Checks that did not pass::${failedNames}. This commit's status is red.`,);
    throw new StepExitError(1,);
  }
  if (report.failedJobs
    .length
    !== NO_FAILURES) {
    sayOnStandardError('::error::No check is called failed, yet a job did not pass; each such job is named in this log. This commit\'s status is red.',);
    throw new StepExitError(1,);
  }
  say('Every planned check passed; this commit\'s status is green.',);
  // The step reads and reports without waiting on anything; runStep awaits a promise, so the green end hands it a settled one.
  return Promise.resolve();
}

await runStep(runStatusStep,);
