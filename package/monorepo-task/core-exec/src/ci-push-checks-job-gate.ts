#!/usr/bin/env node

/**
 The last step of each job of `.github/workflows/push-checks.yml` that runs a check: it names the checks of the job that
 did not pass, with the command that runs each again, and ends the job red.

 What counts as not passing is `ci-push-checks-job-gate-logic.ts` beside this file; this entry reads the runner's
 `GITHUB_JOB` and the step's `CHECKS_RUN` (the plan's `checks-run`) and `STEPS` (`toJSON(steps)`). The whole plan is not
 handed over: a Windows job cannot take a variable that long.

 A job whose machines divide its checks sets `CHECKS_ELSEWHERE` on each machine to the checks another one runs, so that a
 step skipped for that reason does not turn it red. The status job still wants the check's own answer.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node, also after a
 step that installs dependencies failed.

 @example
 ```bash
 GITHUB_JOB=quick CHECKS_RUN=lint STEPS='{"lint":{"outcome":"failure","outputs":{}}}' node package/monorepo-task/core-exec/src/ci-push-checks-job-gate.ts
 ```
 */

import {
  annotationLineOf,
  failedChecksOf,
  stepResultsOf,
} from './ci-push-checks-job-gate-logic.ts';
import {
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Names what did not pass and ends the step red when anything did not.

 @throws {@link StepExitError} With status 1 when a check of this job did not pass

 @example
 ```ts
 await runJobGate();
 ```
 */
function runJobGate(): Promise<void> {
  /**
   The job this step is the last one of.
   */
  const job = requiredEnvironment('GITHUB_JOB',);
  /**
   The checks of the job that did not pass.
   */
  const failed = failedChecksOf({
    job,
    checksRun: requiredEnvironment('CHECKS_RUN',),
    steps: stepResultsOf({ text: requiredEnvironment('STEPS',), },),
    checksElsewhere: process.env
      .CHECKS_ELSEWHERE
      ?? '',
  },);
  if (failed.length === 0) {
    say(`Every check the job "${job}" ran passed.`,);
    return Promise.resolve();
  }
  // Standard output, as the summary line, so the log keeps the order they are written in.
  for (const check of failed) say(annotationLineOf({ check, },),);
  say(`Failed in the job "${job}": ${failed.map(function idOf(check,): string {
    return check.id;
  },)
    .join(', ',)}`,);
  throw new StepExitError(1,);
}

await runStep(runJobGate,);
