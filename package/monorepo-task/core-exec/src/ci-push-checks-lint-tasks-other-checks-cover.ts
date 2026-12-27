/**
 Which lint tasks another check covers without running them by name.

 A package's `lint.oxlint` task runs the Oxlint wrapper over the whole package, so another lint task of the same
 package whose every body only runs that wrapper over files of that package checks no more than it does. The plugin and
 package checks run `lint.oxlint` for every package whose `BUILD` file declares one. A package's `lint` task whose own
 bodies only compile through the Gradle wrapper and whose every lint task it runs after runs is covered too, when the
 package's test task runs Gradle: the compile tasks are Gradle prerequisites of the test task.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  addressOf,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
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
 The name the Oxlint wrapper is run by.
 */
const OXLINT_WRAPPER = 'oxlint-wrapper';

//endregion Constants

//region The covered tasks

/**
 Whether one body runs the Oxlint wrapper.

 @param body - the target that does the work

 @returns whether it runs the wrapper

 @example
 ```ts
 bodyRunsOxlintWrapper({ body });
 ```
 */
function bodyRunsOxlintWrapper(body: BuildTarget,): boolean {
  /**
   What the body is given.
   */
  const given = givenByBlock({ block: body.text, },);
  return given.scripts
    .some(function scriptNames(script: string,): boolean {
      return script.includes(OXLINT_WRAPPER,);
    },)
    || given.groups
      .flat()
      .some(function wordNames(word: string,): boolean {
        return word.includes(OXLINT_WRAPPER,);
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

/**
 Whether one body only compiles with the Gradle wrapper.

 @param body - the target that does the work

 @returns whether it does

 @example
 ```ts
 bodyOnlyCompilesWithGradle({ body });
 ```
 */
function bodyOnlyCompilesWithGradle(body: BuildTarget,): boolean {
  if (body.runnable !== '//:sh') return false;
  /**
   The shell commands the body runs, without the shell itself.
   */
  const commands = givenByBlock({ block: body.text, },)
    .groups
    .filter(function isNotShell(words: readonly string[],): boolean {
      return words[0] !== 'sh';
    },);
  return (commands.length > 0)
    && commands.every(function isGradleCompile(words: readonly string[],): boolean {
      /**
       The Gradle tasks named, ignoring flags.
       */
      const tasks = words.slice(1,)
        .filter(function isTask(word: string,): boolean {
          return !word.startsWith('-',);
        },);
      return (words[0] === './gradlew')
        && (tasks.length > 0)
        && tasks.every(function compiles(task: string,): boolean {
          return task.startsWith('compile',);
        },);
    },);
}

/**
 Whether one body runs the Gradle wrapper with at least one task.

 @param body - the target that does the work

 @returns whether it runs Gradle

 @example
 ```ts
 bodyRunsGradle({ body });
 ```
 */
function bodyRunsGradle(body: BuildTarget,): boolean {
  if (body.runnable !== '//:sh') return false;
  return givenByBlock({ block: body.text, },)
    .groups
    .some(function runsGradle(words: readonly string[],): boolean {
      return (words[0] === './gradlew')
        && words.slice(1,)
          .some(function isTask(word: string,): boolean {
            return !word.startsWith('-',);
          },);
    },);
}

/**
 The lint tasks whose compile-only bodies and run lint tasks a package's Gradle-running test task covers.

 @param folders - each package folder

 @param targetsOf - reads one folder's `BUILD` targets

 @param run - every address the jobs run

 @returns each covered address

 @example
 ```ts
 lintTasksGradleCompileCovers({ folders: ['package/linter/kotlin'], targetsOf, run });
 ```
 */
export function lintTasksGradleCompileCovers({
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
    if (!run.has(`//${folder}:test`,)) continue;
    /**
     The folder's targets.
     */
    const targets = targetsOf(folder,);
    /**
     What does the package's test task's own work.
     */
    const testBodies = bodiesOf({
      targets,
      name: 'test',
    },);
    if ((testBodies.length === 0) || (!testBodies.every(bodyRunsGradle,))) continue;
    for (const [name, target,] of targets) {
      if ((name.split('.',)[0] ?? '') !== LINT_FAMILY) continue;
      /**
       The task's address.
       */
      const address = `//${folder}:${name}`;
      if (run.has(address,)) continue;
      /**
       What does the task's own work.
       */
      const bodies = bodiesOf({
        targets,
        name,
      },);
      if ((bodies.length === 0) || (!bodies.every(bodyOnlyCompilesWithGradle,))) continue;
      /**
       The lint tasks it runs after.
       */
      const starts = target.dependencies
        .map(function startedBy(dependency: string,): string {
          /**
           The dependency as a folder and a name.
           */
          const at = addressOf({
            from: folder,
            address: dependency,
          },);
          return `//${at.folder}:${at.name}`;
        },)
        .filter(function isLintTaskOfFolder(started: string,): boolean {
          return started.startsWith(`//${folder}:lint`,);
        },);
      if ((starts.length === 0) || (!starts.every(function isRun(started: string,): boolean {
        return run.has(started,);
      },))) continue;
      covered.add(address,);
    }
  }
  return covered;
}

//endregion The covered tasks
