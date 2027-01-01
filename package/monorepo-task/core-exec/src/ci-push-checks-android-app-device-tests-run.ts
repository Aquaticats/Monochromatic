/**
 Running the instrumented tasks of the `music-player-android-device-tests` job and judging each one by its exit status
 and the summary line its runner prints.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { watchedRun, } from './ci-push-checks-android-app-run.ts';
import {
  instrumentedVerdictOf,
  type InstrumentedVerdict,
} from './ci-push-checks-android-app-device-tests-logic.ts';
import { taskLinesOf, } from './ci-push-checks-task-list-logic.ts';
import { say, } from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';

//region The task lines

/**
 The task lines the step runs.

 @param text - the `TASKS` variable's value or the check's default task lines

 @returns each task's words

 @throws {@link Error} When no task line is named

 @example
 ```ts
 tasksOf({ text: '//package/music-player/android-app:test:instrumented' }).length; // 1
 ```
 */
export function tasksOf({ text, }: { readonly text: string; },): readonly (readonly string[])[] {
  /**
   The named task lines.
   */
  const tasks = taskLinesOf({ text, },);
  if (tasks.length === 0) {
    throw new Error('TASKS names no task, so this check would pass having run nothing',);
  }
  return tasks;
}

//endregion The task lines

//region One task's result

/**
 One task and what it came to.
 */
export type TaskVerdict = {
  /**
   The task's address.
   */
  readonly task: string;
  /**
   Whether the task ended green and its summary shows the whole suite passed.
   */
  readonly verdict: InstrumentedVerdict;
  /**
   How many milliseconds the task took.
   */
  readonly milliseconds: number;
};

/**
 Runs the task lines in order on the emulator and judges each one.

 @param tasks - each task line's words

 @param checkout - the checkout root the tasks run in

 @returns each task's verdict in the order the tasks ran

 @example
 ```ts
 await runInstrumentedTasks({ tasks: tasksOf({ text: undefined }), checkout: process.cwd() });
 ```
 */
export async function runInstrumentedTasks({
  tasks,
  checkout,
}: {
  readonly tasks: readonly (readonly string[])[];
  readonly checkout: string;
},): Promise<readonly TaskVerdict[]> {
  /**
   Every task's verdict, in the order the tasks ran.
   */
  const verdicts: TaskVerdict[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the tasks share the checkout's build outputs and one emulator, so they run one after another. */
  for (const words of tasks) {
    /**
     The task's address, as the workflow named it.
     */
    const task = words[0] ?? '';
    say(`::group::${task}`,);
    /**
     The Pants invocation for this task line.
     */
    const invocation = pantsTaskInvocationOf({ words, },);
    /**
     When the task started.
     */
    const taskStartedAt = performance.now();
    /**
     What Pants ended with and printed.
     */
    const run = await watchedRun({
      file: PANTS_PROGRAM,
      args: invocation.args,
      cwd: checkout,
    },);
    /**
     How long the task took.
     */
    const milliseconds = performance.now() - taskStartedAt;
    say('::endgroup::',);
    /**
     The summary line's verdict for this task.
     */
    const verdict = instrumentedVerdictOf({
      status: run.status,
      output: run.lines
        .join('\n',),
    },);
    for (const line of verdict.lines) say(line,);
    say(`TIMING: ${task} took ${String(Math.round(milliseconds,),)} ms`,);
    verdicts.push({
      task,
      verdict,
      milliseconds,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return verdicts;
}

//endregion One task's result
