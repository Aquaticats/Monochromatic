/**
 Which lint tasks another check covers without running them by name.

 A package's `lint.oxlint` task runs the Oxlint wrapper over the whole package, so another lint task of the same package
 whose every body only runs that wrapper over files of that package checks no more than it does. The plugin and package
 checks run `lint.oxlint` for every package whose `BUILD` file declares one.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import type { BuildTarget, } from './ci-push-checks-build-targets.ts';
import { givenByBlock, } from './package-test-kinds-tasks.ts';
import {
  bodiesOf,
  isLintOrInspectTaskName,
} from './ci-push-checks-test-tasks.ts';

//region Constants

/**
 The first word of the names of lint tasks.
 */
const LINT_FAMILY = 'lint';

/**
 The runnable a whole-package Oxlint task starts the linter with.
 */
const OXLINT_RUNNABLE = '//:oxlint';

/**
 The program name an Oxlint task starts directly in a shell line.
 */
const OXLINT_PROGRAM = 'oxlint';

//endregion Constants

//region The covered tasks

/**
 Whether one body runs Oxlint directly.

 @param body - the target that does the work

 @returns whether it runs oxlint

 @example
 ```ts
 bodyRunsOxlintWrapper({ body });
 ```
 */
function bodyRunsOxlintWrapper(body: BuildTarget,): boolean {
  if (body.runnable === OXLINT_RUNNABLE) return true;
  /**
   What the body is given.
   */
  const given = givenByBlock({ block: body.text, },);
  return given.groups
    .flat()
    .some(function wordNames(word: string,): boolean {
      /** Last path segment of the word. */
      const base = word.slice(Math.max(0, word.lastIndexOf('/',),) + 1,);
      return base === OXLINT_PROGRAM;
    },);
}

/**
 The lint tasks of one package that its `lint.oxlint` task covers.

 @param folder - the package folder

 @param targets - the targets of its `BUILD` file

 @param run - every address the jobs run

 @returns each covered address

 @example
 ```ts
 oxlintWrapperCoversPackage({ folder, targets, run }); // new Set(['//package/a/b:lint.scope'])
 ```
 */
function oxlintWrapperCoversPackage({
  folder,
  targets,
  run,
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly run: ReadonlySet<string>;
},): ReadonlySet<string> {
  /**
   The covered addresses found.
   */
  const covered = new Set<string>();
  /**
   The address of the whole-package Oxlint task.
   */
  const wholePackage = `//${folder}:lint.oxlint`;
  if (!run.has(wholePackage,)) return covered;
  /**
   What the whole-package task's own work is.
   */
  const wholeBodies = bodiesOf({
    targets,
    name: 'lint.oxlint',
  },);
  if (!wholeBodies.every(bodyRunsOxlintWrapper,)) return covered;
  for (const name of targets.keys()) {
    if ((name === 'lint.oxlint') || (!isLintOrInspectTaskName(name,))) continue;
    if ((name.split('.',)[0] ?? '') !== LINT_FAMILY) continue;
    /**
     What does this task's own work.
     */
    const bodies = bodiesOf({
      targets,
      name,
    },);
    if ((bodies.length > 0) && bodies.every(bodyRunsOxlintWrapper,)) covered.add(`//${folder}:${name}`,);
  }
  return covered;
}

/**
 Every lint task the Oxlint wrapper run of its package covers.

 @param folders - each package folder

 @param targetsOf - reads one folder's `BUILD` targets

 @param run - every address the jobs run

 @returns each covered address

 @example
 ```ts
 lintTasksOxlintWrapperCovers({ folders: ['package/a/b'], targetsOf, run });
 ```
 */
export function lintTasksOxlintWrapperCovers({
  folders,
  targetsOf,
  run,
}: {
  readonly folders: readonly string[];
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly run: ReadonlySet<string>;
},): ReadonlySet<string> {
  /**
   The covered addresses found.
   */
  const covered = new Set<string>();
  for (const folder of folders) {
    for (const address of oxlintWrapperCoversPackage({
      folder,
      targets: targetsOf(folder,),
      run,
    },)) covered.add(address,);
  }
  return covered;
}

//endregion The covered tasks
