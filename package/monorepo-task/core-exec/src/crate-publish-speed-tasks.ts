/**
 The speed tasks of one crate, read from its `BUILD` file with the repository's one definition of the words that name a
 speed test, `measuresSpeed` of `package-test-kinds-rust-test-profile.ts`.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

import {
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import { redReasonOf, } from './ci-push-checks-package-tests-judge.ts';
import {
  runStreamed,
  TASK_ENDS_ITSELF,
} from './ci-push-checks-package-tests-task.ts';
import { crateRedReasonOf, } from './ci-push-checks-rust-tests-task.ts';
import { isListedTestTask, } from './ci-push-checks-test-tasks-no-job-runs.ts';
import {
  RELEASE_SPEED_STEPS,
  TEST_TASKS_RUN_AS_A_PROGRAM,
} from './ci-push-checks-test-tasks-run-as-program.data.ts';
import { isTestTaskName, } from './ci-push-checks-test-tasks.ts';
import {
  pathFacts,
  say,
} from './github-actions-step-support.ts';
import { measuresSpeed, } from './package-test-kinds-rust-test-profile.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

/**
 One speed task of a crate and how its output is judged.
 */
export type SpeedTask = {
  /**
   The Pants task reference, as `//package/a/cli:test.speed`.
   */
  readonly task: string;
  /**
   Whether the task runs nextest and must print a nextest summary that ran a test.
   */
  readonly nextest: boolean;
};

/**
 The option that compiles a test with optimizations. A sidecar's tests without it check the measuring program and
 measure nothing.
 */
const OPTIMIZED_OPTION = '--release';

/**
 The listed tasks that another job runs. The list also names the tasks a release's own speed step runs; those have to be
 found here, or nothing runs them.
 */
const RUN_BY_ANOTHER_JOB = TEST_TASKS_RUN_AS_A_PROGRAM.filter(function isOfAnotherJob({ text, },): boolean {
  return !RELEASE_SPEED_STEPS.includes(text,);
},);

/**
 Names the folder of the package that measures a crate's speed, which stands beside the crate.

 @param folder - the crate's package folder

 @returns the folder of its `.bench` sidecar, whether or not it exists

 @example
 ```ts
 speedSidecarOf('package/a/core-rust'); // 'package/a/core-rust.bench'
 ```
 */
export function speedSidecarOf(folder: string,): string {
  return `${folder}.bench`;
}

/**
 Reads a package's speed tasks from its `BUILD` file: every test task whose name has a speed word, and in a package
 whose folder name has one every test task that is compiled with optimizations. A task on the list of those no job runs
 is none.

 @param folder - the crate's package folder

 @param buildText - the text of its `BUILD` file

 @returns each speed task, in the order the file declares it

 @example
 ```ts
 speedTasksIn({ folder: 'package/a/cli', buildText: '' }); // []
 ```
 */
export function speedTasksIn({
  folder,
  buildText,
}: {
  readonly folder: string;
  readonly buildText: string;
}): readonly SpeedTask[] {
  /**
   Whether the package folder's last word says its tasks measure speed, as a `.bench` sidecar does.
   */
  const folderMeasuresSpeed = measuresSpeed(posix.basename(folder,),);
  /**
   The targets of the `BUILD` file, by name.
   */
  const byName = targetsIn(buildText,);
  /**
   The target entries in the file's order.
   */
  const entries = Array.from(byName.entries(),);
  return entries
    .filter(function isSpeedTask(
      [
        name,
        target,
      ]: readonly [
        string,
        BuildTarget,
      ],
    ): boolean {
      /**
       What the target is and its own text.
       */
      const {
        kind,
        text,
      } = target;
      // A task named `measure.…` or `bench.…` prints numbers for a person and judges nothing.
      if ((kind === 'files') || (!isTestTaskName(name,))) return false;
      // A listed task needs something no job has, such as this computer's own screen, or repeats another task.
      if (isListedTestTask({
        address: `//${folder}:${name}`,
        programs: RUN_BY_ANOTHER_JOB,
      },)) return false;
      return measuresSpeed(name,) || (folderMeasuresSpeed && text.includes(OPTIMIZED_OPTION,));
    },)
    .map(function taskOf(
      [
        name,
        target,
      ]: readonly [
        string,
        BuildTarget,
      ],
    ): SpeedTask {
      /**
       The target's own text.
       */
      const { text, } = target;
      return {
        task: `//${folder}:${name}`,
        nextest: text.includes('nextest',),
      };
    },);
}

/**
 Reads one package's speed tasks from its `BUILD` file in the checkout.

 @param folder - the package's folder

 @param cwd - the checkout root

 @returns each speed task, in the order the file declares it, none when the folder has no `BUILD` file

 @example
 ```ts
 await speedTasksOfOneFolder({ folder: 'package/a/cli.bench', cwd: process.cwd() }); // []
 ```
 */
async function speedTasksOfOneFolder({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
}): Promise<readonly SpeedTask[]> {
  /**
   The package's `BUILD` file.
   */
  const path = join(
    cwd,
    folder,
    'BUILD',
  );
  if (!(await pathFacts(path,)).isFile) return [];
  return speedTasksIn({
    folder,
    buildText: await readFile(
      path,
      'utf8',
    ),
  },);
}

/**
 Reads a crate's speed tasks from its own `BUILD` file and from the one of its `.bench` sidecar.

 @param folder - the crate's package folder

 @param cwd - the checkout root

 @returns the crate's own speed tasks, then its sidecar's, none when neither declares one

 @example
 ```ts
 await speedTasksOf({ folder: 'package/a/cli', cwd: process.cwd() }); // []
 ```
 */
export async function speedTasksOf({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
}): Promise<readonly SpeedTask[]> {
  /**
   The speed tasks of each of the two folders.
   */
  const ofEachFolder = await Promise.all([
    folder,
    speedSidecarOf(folder,),
  ].map(async function tasksOf(one: string,): Promise<readonly SpeedTask[]> {
    return await speedTasksOfOneFolder({
      folder: one,
      cwd,
    },);
  },),);
  return ofEachFolder.flat();
}

/**
 Runs a crate's speed tasks one after another and says which task is red and why, or an empty text when all passed.

 @param folder - the crate's package folder

 @param cwd - the checkout root

 @returns the red task and its reason, or an empty text

 @example
 ```ts
 await speedTasksRedReasonOf({ folder: 'package/a/cli', cwd: process.cwd() }); // ''
 ```
 */
export async function speedTasksRedReasonOf({
  folder,
  cwd = process.cwd(),
}: {
  readonly folder: string;
  readonly cwd?: string;
}): Promise<string> {
  /* oxlint-disable eslint/no-await-in-loop -- the speed tasks run one after another so no two heavy steps share the machine. */
  for (const {
    task,
    nextest,
  } of await speedTasksOf({
    folder,
    cwd,
  },)) {
    /**
     What the speed task left.
     */
    const run = await runStreamed({
      file: PANTS_PROGRAM,
      args: pantsExportCodegenArgsOf({ task, },),
      cwd,
      limitMilliseconds: TASK_ENDS_ITSELF,
    },);
    /**
     Why the speed task is red, or an empty string.
     */
    const reason = nextest ? crateRedReasonOf({ run, },) : redReasonOf({ run, },);
    if (reason !== '') return `the speed task ${task} of ${folder} is red: ${reason}`;
    say(`The speed task ${task} of ${folder} passed.`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return '';
}
