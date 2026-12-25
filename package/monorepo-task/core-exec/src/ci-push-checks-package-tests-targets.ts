/**
 Which packages have TypeScript unit tests the package tests check can run, read from their `BUILD` files.

 A package is found by its own `test.unit` target, so a package added later is tested without anyone naming it. A target
 that runs `cargo` is Rust's and another check's. A task a catalogue check already runs is left to that check, and a task
 that cannot run on a hosted runner is left out only by an exemption that says why. What a test reads is what its target
 and everything that target runs after declare.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import { pantsTargetAddressOf, } from './pants-task-invocation.ts';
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

//endregion Constants

//region Reading one package's target

/**
 One package's unit test target, as far as the check needs it.
 */
export type PackageTestTarget = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   The other package folders whose tasks the test target runs first, so a change to them changes what the test reads.
   */
  readonly taskDependencyFolders: readonly string[];
  /**
   The path patterns outside the package's own folder that the test, or a task it runs after, declares it reads.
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
 The unit test target one package declares, or nothing when it declares none that runs TypeScript.

 @param folder - the package folder

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @param declared - what the root `BUILD` declares

 @returns the target, or nothing

 @throws When a target the test runs after is declared nowhere

 @example
 ```ts
 packageTestTargetOf({ folder: 'package/a/core', targetsOf, declared });
 ```
 */
export function packageTestTargetOf({
  folder,
  targetsOf,
  declared,
}: {
  readonly folder: string;
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly declared: RootDeclarations;
},): Absence<PackageTestTarget> {
  /**
   The package's own unit test target.
   */
  const target = targetsOf(folder,)
    .get(UNIT_TEST_TARGET,);
  if ((target === undefined) || (target.runnable === CARGO_RUNNABLE)) return NOTHING_FOUND;
  return present({
    folder,
    taskDependencyFolders: dependencyFoldersOfAddresses({
      addresses: target.dependencies,
      folder,
    },),
    outsideReads: inputsBeyondSharedBlockOf({
      folder,
      invalidationSources: closureInputsOf({
        starts: [
          {
            folder,
            name: UNIT_TEST_TARGET,
          },
        ],
        targetsOf,
      },),
      declared,
    },),
  },);
}

//endregion Reading one package's target

//region The tested packages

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
 What the package tests check can test, what it leaves alone and what every package's test declares.
 */
export type TestablePackages = {
  /**
   The unit test targets the check runs, by package folder.
   */
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  /**
   The package folders whose unit tests another check runs or a hosted runner cannot run.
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
};

/**
 The unit test targets the package tests check runs: every package's TypeScript target except the tasks another check
 already runs and the exempt ones.

 A task is compared by the Pants address it names, so `test:unit` in one spelling and `test.unit` in the other are one
 task, and a package whose other task a check runs keeps its unit tests here.

 @param buildFiles - each package folder's `BUILD` text

 @param rootBuildText - the root `BUILD` file's text, which declares the inputs outside the packages

 @param otherChecksTasks - the tasks other checks run

 @param exemptions - the tasks that cannot run on a hosted runner

 @returns the targets by package folder, the folders left out and the shared inputs

 @example
 ```ts
 testedPackagesOf({ buildFiles, rootBuildText, otherChecksTasks: [], exemptions: [] });
 ```
 */
export function testedPackagesOf({
  buildFiles,
  rootBuildText,
  otherChecksTasks,
  exemptions,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly PackageTestExemption[];
},): TestablePackages {
  /**
   Every Pants address that is not this check's to run.
   */
  const leftOutAddresses = new Set([
    ...otherChecksTasks,
    ...exemptions.map(function taskOfExemption(entry,): string {
      return entry.task;
    },),
  ].map(function addressOfTask(task: string,): string {
    return pantsTargetAddressOf({ task, },);
  },),);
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
   The folders whose unit tests are not this check's.
   */
  const leftOut = new Set<string>();
  for (const folder of [...buildFiles.keys(),].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },)) {
    if (leftOutAddresses.has(pantsTargetAddressOf({ task: packageUnitTestTaskOf({ folder, },), },),)) {
      leftOut.add(folder,);
      continue;
    }
    /**
     The package's own target, when it declares a TypeScript one.
     */
    const target = packageTestTargetOf({
      folder,
      targetsOf,
      declared,
    },);
    if (target.present) tested.set(
      folder,
      target.value,
    );
  }
  return {
    tested,
    leftOut,
    present: new Set(buildFiles.keys(),),
    sharedInputs: declared.rootInputs,
  };
}

//endregion The tested packages
