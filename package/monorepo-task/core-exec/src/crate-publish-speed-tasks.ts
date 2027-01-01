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
import {
  redReasonOf,
  runStreamed,
  TASK_ENDS_ITSELF,
} from './ci-push-checks-package-tests-task.ts';
import { crateRedReasonOf, } from './ci-push-checks-rust-tests-task.ts';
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
 Reads a crate's speed tasks from its `BUILD` file: every task whose name has a speed word, or every task of a package
 whose folder name has one.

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
      return (target.kind !== 'files') && (folderMeasuresSpeed || measuresSpeed(name,));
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
 Reads a crate's speed tasks from its `BUILD` file in the checkout.

 @param folder - the crate's package folder

 @param cwd - the checkout root

 @returns each speed task, in the order the file declares it, none when the crate has no `BUILD` file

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
   The crate's `BUILD` file.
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
