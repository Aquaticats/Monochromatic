#!/usr/bin/env node

/**
 The task loop of the heavy Linux jobs of `.github/workflows/push-checks.yml`: a step that runs the build and unit tasks the
 catalogue gives its job and the check chooser selected, in the catalogue's order, and publishes which of them passed.

 The loop itself, and what a failure does to the rest of the list, is `ci-push-checks-heavy-linux-logic.ts` beside this
 file; this entry reads the runner's `GITHUB_JOB` and the step's two other variables and gives the loop their answers.
 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node before any
 dependency is installed.

 @example
 ```bash
 GITHUB_JOB=heavy-linux CHECKS_RUN='unit-logger-core' node package/monorepo-task/core-exec/src/ci-push-checks-heavy-linux.ts
 ```
 */

import {
  loopTasksOfJob,
  outcomeLinesOf,
  runTasksInOrder,
  selectedTasksOf,
  type SubsetTask,
  type TaskOutcome,
} from './ci-push-checks-heavy-linux-logic.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The number of failures that is no failure at all.
 */
const NO_FAILURES = 0;

/**
 Runs one task through the Pants binary installed by the job.

 @param task - the task to run

 @returns its exit status

 @example
 ```ts
 const status = await runOneTask({ id: 'unit-logger-core', task: '//package/logger/core:test:unit', title: '' });
 ```
 */
async function runOneTask(task: SubsetTask,): Promise<number> {
  /**
   What the Pants target left; the target's own output is the step's, so neither stream is captured.
   */
  const outcome = await runProgram({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: task.task, },),
    cwd: process.cwd(),
  },);
  return outcome.status;
}

/**
 Runs the tasks of this job that the check chooser selected.

 @throws {@link StepExitError} With status 1 when any selected task failed

 @example
 ```ts
 await runHeavyLinuxStep();
 ```
 */
async function runHeavyLinuxStep(): Promise<void> {
  /**
   The job this step is part of, which says whose tasks the loop runs.
   */
  const job = requiredEnvironment('GITHUB_JOB',);
  /**
   Every task the loop could run in this job.
   */
  const tasks = loopTasksOfJob({ job, },);
  /**
   The tasks the check chooser selected, in the loop's own order.
   */
  const selected = selectedTasksOf({
    tasks,
    selected: requiredEnvironment('CHECKS_RUN',),
  },);
  say(`${job}: ${String(selected.length,)} of ${String(tasks.length,)} fast-subset tasks selected`,);
  /**
   What each selected task gave.
   */
  const outcomes = await runTasksInOrder({
    tasks: selected,
    runTask: runOneTask,
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: outcomeLinesOf({ outcomes, },),
  },);
  /**
   The tasks that did not pass.
   */
  const failed = outcomes.filter(function isFailed(outcome: TaskOutcome,): boolean {
    return outcome.status !== NO_FAILURES;
  },);
  if (failed.length !== NO_FAILURES) {
    sayOnStandardError(`${String(failed.length,)} of the fast subset's tasks failed: ${failed
      .map(function nameOf(outcome: TaskOutcome,): string {
        return outcome.task;
      },)
      .join(' ',)}`,);
    throw new StepExitError(1,);
  }
}

await runStep(runHeavyLinuxStep,);
