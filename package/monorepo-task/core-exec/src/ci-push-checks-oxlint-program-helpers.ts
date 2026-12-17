/**
 Path and task-file helpers the Oxlint package check's program runner reads before starting a program.

 @module
 */

import {
  delimiter,
  join,
  relative,
  sep,
} from 'node:path';

import { readTextIfPresent, } from './github-actions-step-support.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

/**
 The `PATH` one package's tools are found through: every `node_modules/.bin` from the package folder up to the root,
 then the inherited `PATH`.

 @param root - the checkout root

 @param cwd - the package folder

 @returns the `PATH` value

 @example
 ```ts
 pathWithPackageBins({ root: '/repo', cwd: '/repo/package/a/b' });
 ```
 */
export function pathWithPackageBins({
  root,
  cwd,
}: {
  readonly root: string;
  readonly cwd: string;
}): string {
  /**
   The path segments from the checkout root to the package folder.
   */
  const relativeParts = relative(
    root,
    cwd,
  )
    .split(sep,)
    .filter(function nonEmpty(part: string,): boolean {
      return part !== '';
    },);
  /**
   The package bin folders from deepest to the one under the checkout root.
   */
  const directories = relativeParts
    .map(function binFolderAtPart(
      _part: string,
      index: number,
    ): string {
      return join(
        root,
        ...relativeParts.slice(
          0,
          index + 1,
        ),
        'node_modules',
        '.bin',
      );
    },)
    .toReversed();
  /**
   The environment holding the inherited PATH.
   */
  const {
    PATH,
  } = process.env;
  /**
   The inherited PATH value, empty when it is unset.
   */
  const inheritedPath = PATH
    ?? '';
  directories.push(
    join(
      root,
      'node_modules',
      '.bin',
    ),
    inheritedPath,
  );
  return directories.join(delimiter,);
}

/**
 Whether the package's `task.ts` declares one task name, which the mise-free `task-run` loads its tasks from.

 @param folder - repository-relative package directory

 @param cwd - the checkout root

 @param taskName - the task the check wants to run

 @returns why the task cannot run there, or {@link NOTHING_FOUND} when it is declared

 @example
 ```ts
 await missingTaskFileReasonOf({ folder: 'package/a/b', cwd: process.cwd(), taskName: 'build', });
 ```
 */
export async function missingTaskFileReasonOf({
  folder,
  cwd,
  taskName,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly taskName: string;
},): Promise<Absence<string>> {
  /**
   The package's CI task file, empty when it is missing.
   */
  const text = await readTextIfPresent(join(
    cwd,
    folder,
    'task.ts',
  ),);
  if (text === '') {
    return present(`it needs a build and has no task.ts, which CI's mise-free task-run loads tasks from`,);
  }
  /**
   The quoted spellings a task key can take in the task file.
   */
  const quoted = [
    `'${taskName}'`,
    `"${taskName}"`,
    `\`${taskName}\``,
  ];
  if (!quoted.some(function isDeclared(spelling: string,): boolean {
    return text.includes(spelling,);
  },)) {
    return present(`it needs a build and its task.ts declares no ${taskName} task for CI's mise-free task-run`,);
  }
  return NOTHING_FOUND;
}
