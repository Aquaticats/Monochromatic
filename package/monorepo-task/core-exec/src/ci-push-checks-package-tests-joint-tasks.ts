/**
 Runs of the tasks one package shares in one Pants call: judging each task from the call, or running each alone when
 the call is red or an address or its targets printed no completed line.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  completedTargetMillisecondsOf,
  taskTargetAddressOf,
} from './ci-push-checks-package-tests-joint-call.ts';
import {
  failingLinesOf,
  PANTS_RAN_NOTHING,
  redReasonOf,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import type {
  JudgedRun,
  RunTools,
} from './ci-push-checks-package-tests-judged-runs.ts';

//region Judging one run

/**
 One run of a package's task with its verdict.

 @param run - the task's status and output

 @param reason - why the run is red, or an empty string

 @param task - the task reference that was run

 @param failingLines - the lines that say what failed, defaulting to those read from the run's output

 @returns the reason and the failing lines, none for a green run, and the task

 @example
 ```ts
 judgedRunOf({ run: { status: 0, output: '' }, reason: '', task: '//package/a/core:test:unit' });
 ```
 */
export function judgedRunOf({
  run,
  reason,
  task,
  failingLines = failingLinesOf({ output: run.output, },),
}: {
  readonly run: PackageTestRun;
  readonly reason: string;
  readonly task: string;
  readonly failingLines?: readonly string[];
},): JudgedRun {
  return {
    reason,
    failingLines: reason === '' ? [] : failingLines,
    task,
  };
}

/**
 Runs one of a package's other test, check or verify tasks, says how long it took and judges it. The line that says how
 long is what a change of the list of tasks no job runs is decided by.

 @param folder - the package

 @param task - the task reference

 @param tools - what the shard checks with

 @returns the run judged, its reason naming the task

 @example
 ```ts
 await judgedTestTaskOf({ folder: 'package/a/core', task: '//package/a/core:test:scripts', tools });
 ```
 */
export async function judgedTestTaskOf({
  folder,
  task,
  tools,
}: {
  readonly folder: string;
  readonly task: string;
  readonly tools: RunTools;
},): Promise<JudgedRun> {
  /**
   When the task started.
   */
  const startedAt = tools.now();
  /**
   What the task left.
   */
  const run = await tools.runTestTask({
    folder,
    task,
    ...(tools.write === undefined ? {} : { write: tools.write, }),
  },);
  tools.print(`task-time ${task} ${String(tools.now() - startedAt,)}`,);
  /**
   Why it is red, or an empty string.
   */
  const reason = redReasonOf({ run, },);
  return judgedRunOf({
    run,
    reason: reason === '' ? '' : `${task}: ${reason}`,
    task,
  },);
}

/**
 Runs a package's other tasks together in one Pants call, reading each task's time from Pants' own completed lines. A
 call that is red, or that printed no completed line for a task or any target it runs after, runs each task once more
 alone so the culprit is named with its own output and its time is measured on its own.

 @param folder - the package

 @param tasks - the task references to run together

 @param earlierOutputs - what the package's earlier Pants calls printed, for tasks they ran and Pants cached

 @param taskReachedAddresses - the normalized Pants addresses each task and its same-package dependencies name

 @param tools - what the shard checks with

 @returns each task judged, in the order given

 @example
 ```ts
 await judgedJointTasksOf({ folder: 'package/a/core', tasks: ['//package/a/core:test:scripts'], earlierOutputs: [], taskReachedAddresses: new Map(), tools });
 ```
 */
export async function judgedJointTasksOf({
  folder,
  tasks,
  earlierOutputs,
  taskReachedAddresses,
  tools,
}: {
  readonly folder: string;
  readonly tasks: readonly string[];
  readonly earlierOutputs: readonly string[];
  readonly taskReachedAddresses: ReadonlyMap<string, readonly string[]>;
  readonly tools: RunTools;
},): Promise<readonly JudgedRun[]> {
  /**
   What the joint call left.
   */
  const run = await tools.runTestTasks({
    folder,
    tasks,
    cwd: tools.cwd,
    ...(tools.write === undefined ? {} : { write: tools.write, }),
  },);
  /**
   Milliseconds each target took in the joint call, from Pants' own completed lines.
   */
  const jointCompleted = completedTargetMillisecondsOf({ output: run.output, },);
  /**
   Milliseconds each target took in the package's earlier calls, from Pants' own completed lines.
   */
  const earlierCompleted = new Map<string, number>();
  for (const earlierOutput of earlierOutputs) {
    for (const [address, milliseconds,] of completedTargetMillisecondsOf({ output: earlierOutput, },)) {
      if (!earlierCompleted.has(address,)) {
        earlierCompleted.set(
          address,
          milliseconds,
        );
      }
    }
  }
  /**
   The normalized Pants addresses one task and its same-package dependencies name.

   @param task - the task reference

   @returns its normalized Pants addresses, and those of the targets it runs after
   */
  function reachedAddressesOf(task: string,): readonly string[] {
    return taskReachedAddresses.get(task,)
      ?? [taskTargetAddressOf({ task, },),];
  }
  /**
   Whether Pants printed a completed line in either call for one task or one of the targets it runs after.

   @param task - the task reference

   @returns whether a completed line names it or a target it runs after
   */
  function ranInACall(task: string,): boolean {
    return reachedAddressesOf(task,)
      .some(function hasCompleted(address: string,): boolean {
        return jointCompleted.has(address,) || earlierCompleted.has(address,);
      },);
  }
  /**
   Milliseconds Pants reported for one task, or the sum of its completed dependencies when Pants cached its own line.

   @param task - the task reference

   @returns its milliseconds
   */
  function millisecondsOfTask(task: string,): number {
    /**
     The task's own normalized Pants address.
     */
    const own = taskTargetAddressOf({ task, },);
    /**
     The task's own time from the joint call or an earlier call, when Pants printed it.
     */
    const ownMilliseconds = jointCompleted.get(own,)
      ?? earlierCompleted.get(own,);
    if (ownMilliseconds !== undefined) return ownMilliseconds;
    /**
     Sum of the task's dependencies' times Pants printed.
     */
    const total = { milliseconds: 0, };
    for (const address of reachedAddressesOf(task,)) {
      if (address === own) continue;
      /**
       The dependency's time from the joint call or an earlier call.
       */
      const dependencyMilliseconds = jointCompleted.get(address,)
        ?? earlierCompleted.get(address,);
      if (dependencyMilliseconds !== undefined) total.milliseconds += dependencyMilliseconds;
    }
    return total.milliseconds;
  }
  /**
   Whether the call printed Pants' line that it ran no target.
   */
  const ranNothing = run.output
    .includes(PANTS_RAN_NOTHING,);
  /**
   Whether the call passed and every task or a target it runs after has a completed line.
   */
  const passed = (run.stoppedAfterMilliseconds === undefined)
    && (run.status === 0)
    && (!ranNothing)
    && tasks.every(ranInACall,);
  if (passed) {
    return tasks.map(function passedTask(task: string,): JudgedRun {
      tools.print(`task-time ${task} ${String(millisecondsOfTask(task,),)}`,);
      return judgedRunOf({
        run: {
          status: 0,
          output: '',
        },
        reason: '',
        task,
      },);
    },);
  }
  /**
   Each task run again alone, in order, so a red one is named with its own output.
   */
  const runs: JudgedRun[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each task runs alone so its own output names it. */
  for (const task of tasks) {
    runs.push(await judgedTestTaskOf({
      folder,
      task,
      tools,
    },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if ((run.status === 0) || runs.some(function isRed(judged: JudgedRun,): boolean {
    return judged.reason !== '';
  },)) return runs;
  /**
   The tasks Pants names as failed in the joint call, or all of them when it names only a step one runs after.
   */
  const named = tasks.filter(function isNamed(task: string,): boolean {
    return run.output
      .includes(`at ${taskTargetAddressOf({ task, },)}' failed`,);
  },);
  // A pass alone after a failure beside the others is no pass: the next run would meet the same.
  return (named.length === 0 ? tasks : named).map(function redTogether(task: string,): JudgedRun {
    return judgedRunOf({
      run,
      reason: `${task}: it failed beside the package's other small tasks and passed alone, so they share something it reads `
        + 'or writes, or it judges by time; mend that, or name it with its reason in '
        + 'ci-push-checks-package-tests-serial-tasks.data.ts',
      task,
    },);
  },);
}

//endregion Judging one run
