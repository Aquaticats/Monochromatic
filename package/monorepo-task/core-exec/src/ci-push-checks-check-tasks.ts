#!/usr/bin/env node

/**
 One check of `.github/workflows/push-checks.yml` whose work is several Pants tasks, run as one step.

 The list and its running are `ci-push-checks-task-list-logic.ts` beside this file; this entry reads the workflow's own
 `TASKS` variable and ends the step with the list's status. A failed step publishes `repeat`, the commands of the tasks
 that failed, which the job's last step (`ci-push-checks-job-gate.ts`) prints. Imports only `node:` modules and sibling
 files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 TASKS='//package/logger/core:build' node package/monorepo-task/core-exec/src/ci-push-checks-check-tasks.ts
 ```
 */

import {
  commandLineOfTask,
  runTasks,
  taskLinesOf,
} from './ci-push-checks-task-list-logic.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runStep,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The number of failures that is no failure at all, and of tasks that is no task at all.
 */
const NO_FAILURES = 0;

/**
 Runs one task line through the Pants the job's setup put on `PATH`.

 @param words - the task and the forwarded usage words it takes
 
 @param cwd - the checkout

 @returns its exit status

 @example
 ```ts
 const status = await runOneTask({ words: ['//package/logger/core:build'], cwd: process.cwd() });
 ```
 */
async function runOneTask({
  words,
  cwd,
}: {
  readonly words: readonly string[];
  readonly cwd: string;
},): Promise<number> {
  /**
   The Pants arguments and environment this task line needs.
   */
  const invocation = pantsTaskInvocationOf({ words, },);
  /**
   What the Pants target left; the target's own output is the step's, so neither stream is captured.
   */
  const outcome = await runProgram({
    file: PANTS_PROGRAM,
    args: invocation.args,
    cwd,
    env: invocation.env,
  },);
  return outcome.status;
}

/**
 Runs this check's tasks for the step.

 @throws {@link StepExitError} With status 1 when any task failed, or when `TASKS` names none

 @example
 ```ts
 await runCheckTasks();
 ```
 */
async function runCheckTasks(): Promise<void> {
  /**
   The tasks the workflow gave this check.
   */
  const tasks = taskLinesOf({ text: requiredEnvironment('TASKS',), },);
  if (tasks.length === NO_FAILURES) {
    sayOnStandardError('::error::TASKS names no task, so this check would pass having run nothing. Name its tasks in the '
      + 'env block of the workflow step, one Pants task to a line.',);
    throw new StepExitError(1,);
  }
  /**
   What each of them gave.
   */
  const statuses = await runTasks({
    tasks,
    cwd: process.cwd(),
    runOneTask,
  },);
  /**
   The task lines that did not pass.
   */
  const failed = tasks.filter(function isFailed(
    _words: readonly string[],
    at: number,
  ): boolean {
    return statuses[at] !== NO_FAILURES;
  },);
  if (failed.length !== NO_FAILURES) {
    // Only a runner names a file for step outputs; a person who runs the program reads the log above.
    if (process.env
      .GITHUB_OUTPUT
      !== undefined) {
      await appendToRunnerFile({
        variable: 'GITHUB_OUTPUT',
        text: `repeat=${JSON.stringify(failed.map(function commandOf(words: readonly string[],): string {
          return commandLineOfTask({ words, },);
        },),)}\n`,
      },);
    }
    sayOnStandardError(`${String(failed.length,)} of this check's ${String(tasks.length,)} tasks failed.`,);
    throw new StepExitError(1,);
  }
}

await runStep(runCheckTasks,);
