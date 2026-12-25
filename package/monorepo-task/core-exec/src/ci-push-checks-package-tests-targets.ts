/**
 Which packages the package tests check can type check and test, read from their `BUILD` files.

 A package is found by its own test, check and verify targets and by the target that runs the TypeScript compiler over
 it, so a package or a task added later is checked without anyone naming it. A target that runs `cargo` is Rust's and
 another check's. A task another check already runs is left to that check, and a task that cannot run on a hosted runner
 is left out only by an entry that says why. What a check of a package reads is what its targets and everything they run
 after declare, and what its `tsconfig.json` names outside the package.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import { pantsTargetAddressOf, } from './pants-task-invocation.ts';
import {
  isPackageJobTaskName,
  ownTargetsRunBy,
  runsRust,
  testTaskNamesOf,
} from './ci-push-checks-test-tasks.ts';
import { isOnTheList, } from './ci-push-checks-test-tasks-no-job-runs.ts';
import {
  addressOf,
  closureInputsOf,
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import {
  inputsBeyondSharedBlockOf,
  rootDeclarationsOf,
  type RootDeclarations,
} from './ci-push-checks-package-tests-declared-inputs.ts';
import {
  tsconfigReadsOf,
  typeCheckTargetOf,
} from './ci-push-checks-package-type-checks.ts';
import {
  isPackageFolder,
} from './ci-push-checks-per-package-record-state.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The task name a package's unit tests are declared under, as a task reference spells it.
 */
export const PACKAGE_UNIT_TEST_TASK = 'test:unit';

/**
 The name of the target that runs a package's unit tests.
 */
const UNIT_TEST_TARGET = 'test.unit';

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

//region Reading one package's targets

/**
 One package, as far as the check needs it.
 */
export type PackageTestTarget = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   The task reference of its unit tests, or an empty string when it declares none that runs TypeScript or they are left
   out.
   */
  readonly unitTestTask: string;
  /**
   The task reference of its TypeScript type check, or an empty string when it declares none or it is left out.
   */
  readonly typeCheckTask: string;
  /**
   The task references of its test, check and verify tasks beside the unit tests, ordered.
   */
  readonly testTasks: readonly string[];
  /**
   The other package folders whose tasks those targets run first, so a change to them changes what the package reads.
   */
  readonly taskDependencyFolders: readonly string[];
  /**
   The other package folders its `tsconfig.json` names by a relative path, which its manifest does not declare.
   */
  readonly tsconfigFolders: readonly string[];
  /**
   The path patterns outside the package's own folder that those targets, or tasks they run after, declare they read.
   */
  readonly outsideReads: readonly string[];
};

/**
 The package folders the task addresses of one list name, without the package's own.

 @param addresses - execution dependency addresses

 @param folder - the package that declares them

 @returns each other package folder, once

 @example
 ```ts
 dependencyFoldersOfAddresses({ addresses: ['//package/a/core:build'], folder: 'package/b/core' }); // ['package/a/core']
 ```
 */
function dependencyFoldersOfAddresses({
  addresses,
  folder,
}: {
  readonly addresses: readonly string[];
  readonly folder: string;
},): readonly string[] {
  return [
    ...new Set(addresses.map(function folderOfDependency(address: string,): string {
      return addressOf({
        from: folder,
        address,
      },)
        .folder;
    },)
      .filter(function isOtherPackage(named: string,): boolean {
        return (named !== folder) && isPackageFolder(named,);
      },),),
  ];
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
   The task references of its other test, check and verify tasks, ordered.
   */
  readonly testTasks: readonly string[];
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
};

/**
 The tasks of one package that are this check's to run: its TypeScript unit tests, its TypeScript type check, and every
 other test, check and verify task that does no work with Cargo.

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
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly leftOutAddresses: ReadonlySet<string>;
  readonly isListed?: (address: string,) => boolean;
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
    },)
    : new Set<string>();
  /**
   The package's other test, check and verify targets that do no work with Cargo.
   */
  const declaredTests = testTaskNamesOf({ targets, },)
    .filter(function isThisJobs(name: string,): boolean {
      return (name !== UNIT_TEST_TARGET)
        && (name !== WHOLE_SUITE_TARGET)
        && (!runByCrateSuite.has(name,))
        && (name !== declaredTypeCheck)
        && isPackageJobTaskName(name,)
        && (!runsRust({
          targets,
          name,
        },));
    },);
  /**
   The targets the package declares for this check, before any is left out.
   */
  const declaredNames = [
    ...((unitTest === undefined) || (unitTest.runnable === CARGO_RUNNABLE) ? [] : [UNIT_TEST_TARGET,]),
    ...(declaredTypeCheck === '' ? [] : [declaredTypeCheck,]),
    ...declaredTests,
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
  return {
    unitTestTask: targetNames.includes(UNIT_TEST_TARGET,) ? packageUnitTestTaskOf({ folder, },) : '',
    typeCheckTask: typeCheckName === '' ? '' : taskReferenceOf({
      folder,
      target: typeCheckName,
    },),
    testTasks: targetNames.filter(function isAnotherTest(name: string,): boolean {
      return (name !== UNIT_TEST_TARGET) && (name !== typeCheckName);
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
  };
}

/**
 One package as the check runs it, or nothing when it has no task for this check.

 @param folder - the package folder

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @param declared - what the root `BUILD` declares

 @param leftOutAddresses - the Pants addresses that are not this check's to run

 @param tsconfigText - the text of the package's `tsconfig.json`, empty when it has none

 @returns the package, or nothing

 @throws When a target that one of its targets runs after is declared nowhere

 @example
 ```ts
 packageTestTargetOf({ folder: 'package/a/core', targetsOf, declared, leftOutAddresses: new Set(), tsconfigText: '' });
 ```
 */
export function packageTestTargetOf({
  folder,
  targetsOf,
  declared,
  leftOutAddresses,
  tsconfigText,
}: {
  readonly folder: string;
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly declared: RootDeclarations;
  readonly leftOutAddresses: ReadonlySet<string>;
  readonly tsconfigText: string;
},): Absence<PackageTestTarget> {
  /**
   The package's own targets.
   */
  const targets = targetsOf(folder,);
  /**
   What of them this check runs.
   */
  const tasks = packageTasksOf({
    folder,
    targets,
    leftOutAddresses,
  },);
  if (tasks.targetNames
    .length
    === 0) return NOTHING_FOUND;
  return present({
    folder,
    unitTestTask: tasks.unitTestTask,
    typeCheckTask: tasks.typeCheckTask,
    testTasks: tasks.testTasks,
    taskDependencyFolders: dependencyFoldersOfAddresses({
      addresses: tasks.targetNames
        .flatMap(function dependenciesOfTarget(name: string,): readonly string[] {
          return targets.get(name,)
            ?.dependencies
            ?? [];
        },),
      folder,
    },),
    tsconfigFolders: tsconfigReadsOf({
      folder,
      text: tsconfigText,
    },),
    outsideReads: inputsBeyondSharedBlockOf({
      folder,
      invalidationSources: closureInputsOf({
        starts: tasks.targetNames
          .map(function startOf(name: string,) {
            return {
              folder,
              name,
            };
          },),
        targetsOf,
      },),
      declared,
    },),
  },);
}

//endregion Reading one package's targets

//region The tested packages

/**
 The Pants addresses of the tasks this check leaves alone.

 @param otherChecksTasks - the tasks other checks run

 @param exemptions - the tasks that cannot run on a hosted runner

 @returns each address

 @example
 ```ts
 leftOutAddressesOf({ otherChecksTasks: ['//package/a/core:test:unit'], exemptions: [] }); // new Set(['//package/a/core:test.unit'])
 ```
 */
export function leftOutAddressesOf({
  otherChecksTasks,
  exemptions,
}: {
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly PackageTestExemption[];
},): ReadonlySet<string> {
  return new Set([
    ...otherChecksTasks,
    ...exemptions.map(function taskOfExemption(entry,): string {
      return entry.task;
    },),
  ].map(function addressOfTask(task: string,): string {
    return pantsTargetAddressOf({ task, },);
  },),);
}

/**
 One task that cannot run on a hosted runner, and why.
 */
export type PackageTestExemption = {
  /**
   The task reference, as `//package/a/b:test:unit`.
   */
  readonly task: string;
  /**
   What on a hosted runner keeps it from running.
   */
  readonly reason: string;
};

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
 What the package tests check can type check and test, what it leaves alone and what every package's test declares.
 */
export type TestablePackages = {
  /**
   The packages the check runs, by package folder.
   */
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  /**
   The package folders with nothing for this check to run because another check runs it or a hosted runner cannot.
   */
  readonly leftOut: ReadonlySet<string>;
  /**
   The package folders that hold a `BUILD` file.
   */
  readonly present: ReadonlySet<string>;
  /**
   The path patterns the root `BUILD` declares as inputs of every package's test.
   */
  readonly sharedInputs: readonly string[];
  /**
   The files the job itself runs, and the source folders of the workspace packages they import, a change to which selects
   every package. Empty until the plan reads them from the commit.
   */
  readonly jobFiles: readonly string[];
};

/**
 The packages the package tests check runs: every package's TypeScript type check and unit tests except the tasks another
 check already runs and the exempt ones.

 @param buildFiles - each package folder's `BUILD` text

 @param tsconfigTexts - each package folder's `tsconfig.json` text

 @param rootBuildText - the root `BUILD` file's text, which declares the inputs outside the packages

 @param otherChecksTasks - the tasks other checks run

 @param exemptions - the tasks that cannot run on a hosted runner

 @returns the targets by package folder, the folders left out and the shared inputs

 @example
 ```ts
 testedPackagesOf({ buildFiles, tsconfigTexts, rootBuildText, otherChecksTasks: [], exemptions: [] });
 ```
 */
export function testedPackagesOf({
  buildFiles,
  tsconfigTexts,
  rootBuildText,
  otherChecksTasks,
  exemptions,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly tsconfigTexts: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly PackageTestExemption[];
},): TestablePackages {
  /**
   Every Pants address that is not this check's to run.
   */
  const leftOutAddresses = leftOutAddressesOf({
    otherChecksTasks,
    exemptions,
  },);
  /**
   What the root `BUILD` declares.
   */
  const declared = rootDeclarationsOf({ rootBuildText, },);
  /**
   Each `BUILD` file's targets, read once however many tests run after them.
   */
  const parsed = new Map<string, ReadonlyMap<string, BuildTarget>>();
  /**
   The targets of one folder's `BUILD` file, the root's under the empty folder.

   @param folder - the folder

   @returns its targets, none for a folder with no `BUILD` file

   @example
   ```ts
   targetsOf('package/a/core');
   ```
   */
  function targetsOf(folder: string,): ReadonlyMap<string, BuildTarget> {
    /**
     The targets an earlier read of this folder gave.
     */
    const held = parsed.get(folder,);
    if (held !== undefined) return held;
    /**
     This folder's targets.
     */
    const targets = targetsIn(folder === '' ? rootBuildText : buildFiles.get(folder,) ?? '',);
    parsed.set(
      folder,
      targets,
    );
    return targets;
  }
  /**
   The targets this check runs, ordered by folder.
   */
  const tested = new Map<string, PackageTestTarget>();
  /**
   The folders with nothing for this check to run because something was left out.
   */
  const leftOut = new Set<string>();
  for (const folder of [...buildFiles.keys(),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },)) {
    /**
     The package as the check runs it, when it has something to run.
     */
    const target = packageTestTargetOf({
      folder,
      targetsOf,
      declared,
      leftOutAddresses,
      tsconfigText: tsconfigTexts.get(folder,) ?? '',
    },);
    if (target.present) {
      tested.set(
        folder,
        target.value,
      );
      continue;
    }
    if (packageTasksOf({
      folder,
      targets: targetsOf(folder,),
      leftOutAddresses,
    },)
      .leftOut) leftOut.add(folder,);
  }
  return {
    tested,
    leftOut,
    present: new Set(buildFiles.keys(),),
    sharedInputs: declared.rootInputs,
    jobFiles: [],
  };
}

//endregion The tested packages
