/**
 Reading the Android app and Kotlin linter job logs of one run: each task's Pants `Completed` duration plus the
 `PASSED:`/`FAILED:`/`DOWNLOAD REFUSED:` verdict line for its task address.

 A red or refused task contributes nothing, and the `build.native` dependency contributes only when the
 `test.instrumented.build` task that runs it passed.

 @module
 */

import {
  ANDROID_APP_MILLISECONDS,
  ANDROID_APP_TASK_DEPENDENCIES,
} from './ci-push-checks-android-app-times.data.ts';
import {
  pantsDurationMillisecondsOf,
  type LogEntry,
} from './ci-push-checks-measured-times-log-lines.ts';
import { LINTER_KOTLIN_TASK, } from './ci-push-checks-linter-kotlin-logic.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

/**
 The job display-name prefix of the Android app and Kotlin linter job.
 */
const ANDROID_APP_JOB_PREFIX = 'Android music player and Kotlin linter checks';

/**
 The Pants printed target address of a task reference, without the leading `//`.

 @param task - the task reference

 @returns the Pants log's address

 @example
 ```ts
 pantsLoggedAddressOf('//package/a/b:test:native'); // 'package/a/b:test.native'
 ```
 */
function pantsLoggedAddressOf(task: string,): string {
  /**
   The Pants target address.
   */
  const address = pantsTargetAddressOf({ task, },);
  return address.startsWith('//',) ? address.slice(2,) : address;
}

/**
 The task reference a Pants `Completed:` line names, when it names one in the tables.

 @param message - the line's message

 @param addressToTask - each table task's Pants logged address

 @returns the task reference, or nothing

 @example
 ```ts
 completedTaskOf('06:26:19.53 [INFO] Completed: Running the `adhoc_tool` at package/a/b:test.native (1m 14.2s)', addressToTask);
 ```
 */
function completedTaskOf(
  message: string,
  addressToTask: ReadonlyMap<string, string>,
): { readonly task: string; readonly milliseconds: number } | undefined {
  /**
   Where the Completed marker stands.
   */
  const completedAt = message.indexOf('Completed: ',);
  if (completedAt < 0) return undefined;
  /**
   What follows the marker.
   */
  const rest = message.slice(completedAt + 'Completed: '.length,);
  /**
   Where the target address begins after ` at `.
   */
  const at = rest.indexOf(' at ',);
  if (at < 0) return undefined;
  /**
   Where the duration opens.
   */
  const open = rest.lastIndexOf(' (',);
  if (open < at) return undefined;
  /**
   The Pants target address.
   */
  const address = rest.slice(
    at + ' at '.length,
    open,
  )
    .trim();
  /**
   The duration text inside the parentheses.
   */
  const durationText = rest.slice(
    open + 2,
    rest.endsWith(')',) ? -1 : undefined,
  );
  /**
   The duration in milliseconds.
   */
  const milliseconds = pantsDurationMillisecondsOf(durationText,);
  /**
   The task reference for the address.
   */
  const task = addressToTask.get(address,);
  if ((task === undefined) || (milliseconds === undefined)) return undefined;
  return {
    task,
    milliseconds,
  };
}

/**
 The task reference a verdict line names.

 @param message - the line's message

 @param tasks - every task reference the tables hold

 @returns `{ task, passed }`, or nothing for another line

 @example
 ```ts
 verdictTaskOf('PASSED: //package/a/b:test:native in 76 s', ['//package/a/b:test:native']);
 ```
 */
function verdictTaskOf(
  message: string,
  tasks: readonly string[],
): { readonly task: string; readonly passed: boolean } | undefined {
  /**
   The verdict prefixes and whether each is a pass.
   */
  const verdicts = [
    {
      prefix: 'PASSED: ',
      passed: true,
    },
    {
      prefix: 'FAILED: ',
      passed: false,
    },
    {
      prefix: 'DOWNLOAD REFUSED: ',
      passed: false,
    },
  ];
  for (const verdict of verdicts) {
    if (!message.startsWith(verdict.prefix,)) continue;
    /**
     What follows the verdict.
     */
    const rest = message.slice(verdict.prefix.length,);
    for (const task of tasks) {
      if (rest.startsWith(`${task} `,)) return {
        task,
        passed: verdict.passed,
      };
      if (rest.startsWith(`${task}: `,)) return {
        task,
        passed: verdict.passed,
      };
    }
    return undefined;
  }
  return undefined;
}

/**
 The measured Android app task times and Kotlin linter test time of one run.

 @param entries - the run log's entries

 @returns task milliseconds by task reference, with the Kotlin linter test keyed by its own task address

 @example
 ```ts
 androidAppMeasurementsOfLog({ entries: [] });
 ```
 */
export function androidAppMeasurementsOfLog({ entries, }: {
  readonly entries: readonly LogEntry[];
},): {
  readonly taskMilliseconds: ReadonlyMap<string, number>;
  readonly linterKotlinMilliseconds: ReadonlyMap<string, number>;
} {
  /**
   Every task reference the tables hold, the Kotlin linter's included.
   */
  const tasks = [
    ...Object.keys(ANDROID_APP_MILLISECONDS,),
    LINTER_KOTLIN_TASK,
  ];
  /**
   Each task's Pants logged address mapped back to its task reference.
   */
  const addressToTask = new Map(tasks.map(function pairOf(task: string,): readonly [
    string,
    string
  ] {
    return [
      pantsLoggedAddressOf(task,),
      task,
    ];
  },),);
  /**
   Pants Completed durations by task reference.
   */
  const completed = new Map<string, number>();
  /**
   Tasks whose verdict line said they passed.
   */
  const passed = new Set<string>();
  /**
   Tasks whose verdict line said they were red or refused.
   */
  const red = new Set<string>();
  for (const entry of entries) {
    if (!entry.job.startsWith(ANDROID_APP_JOB_PREFIX,)) continue;
    /**
     The task a Completed line names.
     */
    const completedTask = completedTaskOf(
      entry.message,
      addressToTask,
    );
    if (completedTask !== undefined) {
      completed.set(
        completedTask.task,
        completedTask.milliseconds,
      );
      continue;
    }
    /**
     The task a verdict line names.
     */
    const verdict = verdictTaskOf(
      entry.message,
      tasks,
    );
    if (verdict === undefined) continue;
    if (verdict.passed) passed.add(verdict.task,);
    else red.add(verdict.task,);
  }
  /**
   Tasks that are dependencies of others: an address listed in any dependency list.
   */
  const dependencyTasks = new Set(Object.values(ANDROID_APP_TASK_DEPENDENCIES,)
    .flat(),);
  /**
   App task times that passed.
   */
  const taskMilliseconds = new Map<string, number>();
  for (const task of Object.keys(ANDROID_APP_MILLISECONDS,)) {
    if (red.has(task,)) continue;
    if (dependencyTasks.has(task,)) {
      /**
       Whether a task that runs this dependency passed.
       */
      const runnerPassed = Object.entries(ANDROID_APP_TASK_DEPENDENCIES,)
        .some(function hasPassedRunner([
          runner,
          dependencies,
        ]: readonly [
          string,
          readonly string[]
        ],): boolean {
          return dependencies.includes(task,) && passed.has(runner,);
        },);
      if (!runnerPassed) continue;
    }
    else if (!passed.has(task,)) continue;
    /**
     The task's Completed time.
     */
    const milliseconds = completed.get(task,);
    if (milliseconds !== undefined) taskMilliseconds.set(
      task,
      milliseconds,
    );
  }
  /**
   The Kotlin linter test's time, when its task passed.
   */
  const linterKotlinMilliseconds = new Map<string, number>();
  /**
   The Kotlin linter test's Completed time.
   */
  const linterTime = completed.get(LINTER_KOTLIN_TASK,);
  if (passed.has(LINTER_KOTLIN_TASK,) && (linterTime !== undefined)) linterKotlinMilliseconds.set(
    LINTER_KOTLIN_TASK,
    linterTime,
  );
  return {
    taskMilliseconds,
    linterKotlinMilliseconds,
  };
}
