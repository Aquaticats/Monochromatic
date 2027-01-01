/**
 Which of one package's tasks the package tests check runs: its TypeScript unit tests, its TypeScript type check, every
 other test, check and verify task and every other Node-only lint task, read from the targets of its `BUILD` file.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import { pantsTargetAddressOf, } from './pants-task-invocation.ts';
import type { BuildTarget, } from './ci-push-checks-build-targets.ts';
import {
  RUN_SHELL_COMMAND_SERIAL_REASON,
  SERIAL_TASK_REASONS,
} from './ci-push-checks-package-tests-serial-tasks.data.ts';
import { typeCheckTargetOf, } from './ci-push-checks-package-type-checks.ts';
import { isOnTheList, } from './ci-push-checks-test-tasks-no-job-runs.ts';
import { lintTaskNamesRunningTools, } from './ci-push-checks-lint-tasks-run-with-their-tools.ts';
import {
  isPackageJobTaskName,
  lintAndInspectTaskNamesOf,
  testTaskNamesOf,
} from './ci-push-checks-test-tasks.ts';
import {
  ownTargetsRunBy,
  runsNode,
  startsTheCompiler,
  runsOxlint,
  runsRepositoryLinter,
  runsRust,
} from './ci-push-checks-task-programs.ts';

//region Constants

/**
 The task name a package's unit tests are declared under, as a task reference spells it.
 */
export const PACKAGE_UNIT_TEST_TASK = 'test:unit';

/**
 The name of the target that runs a package's unit tests.
 */
export const UNIT_TEST_TARGET = 'test.unit';

/**
 The name of the target that runs a package's window test.
 */
const WINDOW_TEST_TARGET = 'test.wayland';

/**
 The runnable of a target that runs cargo, which is a Rust test and no TypeScript one.
 */
const CARGO_RUNNABLE = '//:cargo';

/**
 The name of a target that runs a package's whole suite: the Rust tests check runs a crate's, through Cargo or a program
 that starts it, and a TypeScript package's is its `test.unit`, so this check runs neither.
 */
const WHOLE_SUITE_TARGET = 'test';

//endregion Constants

//region The tasks of one package

/**
 The task reference of one package's unit tests.

 @param folder - the package folder

 @returns the task reference

 @example
 ```ts
 packageUnitTestTaskOf({ folder: 'package/a/core' }); // '//package/a/core:test:unit'
 ```
 */
export function packageUnitTestTaskOf({ folder, }: { readonly folder: string; },): string {
  return `//${folder}:${PACKAGE_UNIT_TEST_TASK}`;
}

/**
 The task reference of one of a package's Pants targets, as `lint.types` is `//package/a/b:lint:types`.

 @param folder - the package folder

 @param target - the target's name

 @returns the task reference

 @example
 ```ts
 taskReferenceOf({ folder: 'package/a/core', target: 'lint.types' }); // '//package/a/core:lint:types'
 ```
 */
function taskReferenceOf({
  folder,
  target,
}: {
  readonly folder: string;
  readonly target: string;
},): string {
  return `//${folder}:${target.replaceAll(
    '.',
    ':',
  )}`;
}

/**
 What of one package's tasks this check runs.
 */
export type PackageTasks = {
  /**
   The task reference of its unit tests, or an empty string.
   */
  readonly unitTestTask: string;
  /**
   The task reference of its type check, or an empty string.
   */
  readonly typeCheckTask: string;
  /**
   The task reference of its window test, or an empty string.
   */
  readonly windowTestTask: string;
  /**
   The task references of its other test, check and verify tasks, ordered.
   */
  readonly testTasks: readonly string[];
  /**
   The task references of its other lint tasks, ordered.
   */
  readonly lintTasks: readonly string[];
  /**
   The Pants targets all of them name.
   */
  readonly targetNames: readonly string[];
  /**
   Whether a task the package declares is left to another check, to an exemption or to the list of tasks no job runs.
   */
  readonly leftOut: boolean;
  /**
   Whether a passing type check prints a line of the compiler.
   */
  readonly typeCheckPrints: boolean;
  /**
   The tasks that must run alone rather than in the one Pants call of the package, by task reference, with why.
   */
  readonly serialTaskReasons: ReadonlyMap<string, string>;
  /**
   The normalized Pants addresses of each task and the targets of the same package it runs after, by task reference.
   */
  readonly taskReachedAddresses: ReadonlyMap<string, readonly string[]>;
};

/**
 The tasks of one package that are this check's to run: its TypeScript unit tests, its TypeScript type check, beside
 TypeScript unit tests its window test, every other test, check and verify task that does no work with Cargo, and its
 other lint tasks whose bodies all run Node and do no work with Cargo, Oxlint, the repository linter or Podman.

 A task is compared by the Pants address it names, so `test:unit` in one spelling and `test.unit` in the other are one
 task, and a package whose other task a check runs keeps the rest here.

 @param folder - the package folder

 @param targets - the targets of the package's `BUILD` file

 @param leftOutAddresses - the Pants addresses that are not this check's to run

 @param isListed - whether the list of tasks no job runs names an address

 @returns the tasks, each empty when the package has none for this check

 @example
 ```ts
 packageTasksOf({ folder: 'package/a/core', targets: targetsIn(buildText), leftOutAddresses: new Set() });
 ```
 */
export function packageTasksOf({
  folder,
  targets,
  leftOutAddresses,
  isListed = isOnTheList,
  tools = [],
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly leftOutAddresses: ReadonlySet<string>;
  readonly isListed?: (address: string,) => boolean;
  readonly tools?: readonly string[];
},): PackageTasks {
  /**
   The unit test target, when it runs TypeScript.
   */
  const unitTest = targets.get(UNIT_TEST_TARGET,);
  /**
   The target that type checks the package, when it declares one.
   */
  const typeCheck = typeCheckTargetOf({
    folder,
    targets,
  },);
  /**
   The type check's target name, or an empty string.
   */
  const declaredTypeCheck = typeCheck.present
    ? typeCheck.value
      .name
    : '';
  /**
   What a crate's whole suite runs, which the Rust tests check therefore runs too.
   */
  const runByCrateSuite = runsRust({
    targets,
    name: WHOLE_SUITE_TARGET,
  },)
    ? ownTargetsRunBy({
      targets,
      name: WHOLE_SUITE_TARGET,
      folder,
    },)
    : new Set<string>();
  /**
   The package's other test, check and verify targets that do no work with Cargo.
   */
  const declaredTests = testTaskNamesOf({ targets, },)
    .filter(function isThisJobs(name: string,): boolean {
      return (name !== UNIT_TEST_TARGET)
        && (name !== WHOLE_SUITE_TARGET)
        && (name !== WINDOW_TEST_TARGET)
        && (!runByCrateSuite.has(name,))
        && (name !== declaredTypeCheck)
        && isPackageJobTaskName(name,)
        && (!runsRust({
          targets,
          name,
        },));
    },);
  /**
   Whether the package's unit tests are TypeScript ones.
   */
  const testsTypeScript = (unitTest !== undefined) && (unitTest.runnable !== CARGO_RUNNABLE);
  /**
   The targets the package already runs as its type check, unit tests, window test and other test tasks.
   */
  const otherSelectedNames = [
    ...(testsTypeScript ? [UNIT_TEST_TARGET,] : []),
    ...(testsTypeScript && targets.has(WINDOW_TEST_TARGET,) ? [WINDOW_TEST_TARGET,] : []),
    ...(declaredTypeCheck === '' ? [] : [declaredTypeCheck,]),
    ...declaredTests,
  ];
  /**
   Every target of the package those tasks run after.
   */
  const runByOtherSelected = new Set(otherSelectedNames.flatMap(function targetsOf(name: string,): readonly string[] {
    return [...ownTargetsRunBy({
      targets,
      name,
      folder,
    },),];
  },),);
  /**
   The package's lint tasks whose every body runs one of the repository tools its runner needs.
   */
  const toolLints = lintTaskNamesRunningTools({
    targets,
    tools,
  },);
  /**
   The package's other lint targets whose work runs Node or one of those tools and neither Cargo nor Oxlint, which no
   selected task runs.
   */
  const declaredLints = lintAndInspectTaskNamesOf({ targets, },)
    .filter(function isThisJobsLint(name: string,): boolean {
      if ((name.split('.',)[0] ?? '') !== 'lint') return false;
      /**
       The targets this lint task runs after.
       */
      const reached = ownTargetsRunBy({
        targets,
        name,
        folder,
      },);
      if (
        (name === declaredTypeCheck)
          || (name === UNIT_TEST_TARGET)
          || (name === WINDOW_TEST_TARGET)
          || (name === WHOLE_SUITE_TARGET)
          || runByCrateSuite.has(name,)
          || runByOtherSelected.has(name,)
          || name.split('.',)
            .includes('container',)
          || [...reached,]
            .some(function needsPodman(reachedName: string,): boolean {
              return targets.get(reachedName,)
                ?.programs
                .includes('//:podman',)
                ?? false;
            },)
          || runsRust({
            targets,
            name,
          },)
          || runsOxlint({
            targets,
            name,
          },)
          || runsRepositoryLinter({
            targets,
            name,
          },)
          // A type check of a Rust package can run Cargo on its way to the TypeScript compiler. This job has no Rust
          // toolchain; the Rust lint job does that part, and the package's type check of its own does the rest.
          || (startsTheCompiler({
            targets,
            name,
          },)
            && [...reached,].some(function compilesRust(reachedName: string,): boolean {
              return runsRust({
                targets,
                name: reachedName,
              },);
            },))
          || ((!toolLints.includes(name,)) && (!runsNode({
            targets,
            name,
          },)))
      ) return false;
      return (!otherSelectedNames.some(function isAlsoSelected(selected: string,): boolean {
        return reached.has(selected,);
      },));
    },);
  /**
   The targets the package declares for this check, before any is left out.
   */
  const declaredNames = [
    ...otherSelectedNames,
    ...declaredLints,
  ];
  /**
   Those that are this check's to run.
   */
  const targetNames = declaredNames.filter(function isThisChecks(target: string,): boolean {
    /**
     The address the target is run by.
     */
    const address = pantsTargetAddressOf({ task: taskReferenceOf({
      folder,
      target,
    },), },);
    return (!leftOutAddresses.has(address,)) && (!isListed(address,));
  },);
  /**
   The type check's target name among them, or an empty string.
   */
  const typeCheckName = targetNames.includes(declaredTypeCheck,) ? declaredTypeCheck : '';
  /**
   The tasks that must run alone, with why.
   */
  const serialTaskReasons = new Map<string, string>();
  /**
   The normalized Pants addresses each task and its same-package dependencies name.
   */
  const taskReachedAddresses = new Map<string, readonly string[]>();
  for (const target of targetNames) {
    /**
     The task reference the target names.
     */
    const task = taskReferenceOf({
      folder,
      target,
    },);
    /**
     The target's kind, from the package's `BUILD` file.
     */
    const targetKind = targets.get(target,)
      ?.kind;
    /**
     Why the task must run alone, from the list or from its target kind.
     */
    const reason = SERIAL_TASK_REASONS.get(task,)
      ?? (targetKind === 'run_shell_command' ? RUN_SHELL_COMMAND_SERIAL_REASON : undefined);
    if (reason !== undefined) {
      serialTaskReasons.set(
        task,
        reason,
      );
    }
    taskReachedAddresses.set(
      task,
      [...ownTargetsRunBy({
        targets,
        name: target,
        folder,
      },),].map(function addressOfReached(name: string,): string {
        return `${folder}:${name}`;
      },),
    );
  }
  return {
    unitTestTask: targetNames.includes(UNIT_TEST_TARGET,) ? packageUnitTestTaskOf({ folder, },) : '',
    typeCheckTask: typeCheckName === '' ? '' : taskReferenceOf({
      folder,
      target: typeCheckName,
    },),
    windowTestTask: targetNames.includes(WINDOW_TEST_TARGET,)
      ? taskReferenceOf({
        folder,
        target: WINDOW_TEST_TARGET,
      },)
      : '',
    testTasks: targetNames.filter(function isAnotherTest(name: string,): boolean {
      return (name !== UNIT_TEST_TARGET)
        && (name !== WINDOW_TEST_TARGET)
        && (name !== typeCheckName)
        && (!declaredLints.includes(name,));
    },)
      .map(function referenceOf(target: string,): string {
        return taskReferenceOf({
          folder,
          target,
        },);
      },),
    lintTasks: targetNames.filter(function isAnotherLint(name: string,): boolean {
      return declaredLints.includes(name,);
    },)
      .map(function referenceOf(target: string,): string {
        return taskReferenceOf({
          folder,
          target,
        },);
      },),
    targetNames,
    leftOut: targetNames.length < declaredNames.length,
    typeCheckPrints: typeCheck.present
      && typeCheck.value
        .printsWhatItWrote,
    serialTaskReasons,
    taskReachedAddresses,
  };
}

//endregion The tasks of one package
