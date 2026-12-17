#!/usr/bin/env node

/**
 The last job of `.github/workflows/push-checks.yml`: the one status a commit gets.

 The comparison itself is `ci-push-checks-status-logic.ts` beside this file; this entry reads the variables the workflow
 hands over, reads the annotations of every cancelled job, and ends the step with the run's answer. A job GitHub replaced
 while it waited never ran a step, so its annotation is the only thing that says a later run took its place.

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
import { withAnnotations, } from './ci-push-checks-status-annotations.ts';
import { runProgram, } from './ci-push-checks-run.ts';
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
async function runStatusStep(): Promise<void> {
  /**
   The comparison's input, with the annotations of every cancelled job read into it.

   A job GitHub replaced never ran a step, so its own outputs say nothing; the annotation on its check run is the only
   thing the runner leaves behind, and the comparison needs it before it can tell a replaced job from a cancelled one.
   */
  const input = await withAnnotations({
    input: inputOf(),
    runner: runProgram,
  },);
  /**
   The run's answer.
   */
  const report = verdictOf({ input, },);
  for (const check of report.checks) {
    say(`${check.verdict
      .padEnd(10,)} ${check.id}: ${check.detail}`,);
  }
  if (report.replacedRun !== '') say(report.replacedRun,);
  for (const job of report.failedJobs) {
    sayOnStandardError(`::error::${job}`,);
  }
  say(
    `${String(report.planned,)} check(s) planned, ${String(report.notNeeded,)} not needed at this commit, ${String(report.moved,)} moved to a later run`,
  );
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
}

await runStep(runStatusStep,);
