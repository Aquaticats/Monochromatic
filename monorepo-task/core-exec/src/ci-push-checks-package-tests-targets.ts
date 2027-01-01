/**
 Which packages the package tests check can type check and test, read from their `BUILD` files.

 A package is found by its own test, check and verify targets and by the target that runs the TypeScript compiler over
 it, so a package or a task added later is checked without anyone naming it. A package with TypeScript unit tests that
 also declares a `test.wayland` target, a window test that starts its own headless compositor, has that run here too: its
 build output is made here already, and a crate's window test runs in the Rust tests check. A target that runs `cargo` is
 Rust's and another check's. A task another check already runs is left to that check, and a task that cannot run on a
 hosted runner is left out only by an entry that says why. What a check of a package reads is what its targets and
 everything they run after declare, and what its `tsconfig.json` names outside the package.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import type { ImportGraph, } from './ci-push-checks-package-tests-import-graph.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';
import { CONTAINER_TEST_EXEMPTIONS, } from './ci-push-checks-container-tests.data.ts';
import {
  testableContainerTasksOf,
  type TestableContainerTasks,
} from './ci-push-checks-container-tests-targets.ts';
import { FUZZ_TASK_EXEMPTIONS, } from './ci-push-checks-fuzz.data.ts';
import {
  testableFuzzTasksOf,
  type TestableFuzzTasks,
} from './ci-push-checks-fuzz-targets.ts';
import {
  packageTasksOf,
} from './ci-push-checks-package-tests-tasks-of-a-package.ts';
import { toolsNeededBy, } from './ci-push-checks-package-tests-runner-needs.ts';
import { PACKAGE_TEST_RUNNER_NEEDS, } from './ci-push-checks-tested-package-runner-needs.data.ts';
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
} from './ci-push-checks-package-type-checks.ts';
import {
  isPackageFolder,
} from './ci-push-checks-per-package-record-state.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

export {
  PACKAGE_UNIT_TEST_TASK,
  packageTasksOf,
  packageUnitTestTaskOf,
  type PackageTasks,
} from './ci-push-checks-package-tests-tasks-of-a-package.ts';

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
   The task reference of its window test, or an empty string when it declares none or it is left out.
   */
  readonly windowTestTask?: string;
  /**
   The task references of its test, check and verify tasks beside the unit tests, ordered.
   */
  readonly testTasks: readonly string[];
  /**
   The task references of its other lint tasks, ordered.
   */
  readonly lintTasks: readonly string[];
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
  /**
   The path patterns outside the package's own folder that its test reads by name, leaving out the workspace-sources
   block every test is given from its dependencies.
   */
  readonly namedFileReads?: readonly string[];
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
  tools,
}: {
  readonly folder: string;
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly declared: RootDeclarations;
  readonly leftOutAddresses: ReadonlySet<string>;
  readonly tsconfigText: string;
  readonly tools?: readonly string[];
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
    tools: tools ?? [...toolsNeededBy({
      folder,
      needs: PACKAGE_TEST_RUNNER_NEEDS,
    },),],
  },);
  if (tasks.targetNames
    .length
    === 0) return NOTHING_FOUND;
  return present({
    folder,
    unitTestTask: tasks.unitTestTask,
    typeCheckTask: tasks.typeCheckTask,
    windowTestTask: tasks.windowTestTask,
    testTasks: tasks.testTasks,
    lintTasks: tasks.lintTasks,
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
    namedFileReads: inputsBeyondSharedBlockOf({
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
      skipWorkspaceSources: true,
    },),
  },);
}

//endregion Reading one package's targets

//region The tested packages

/**
 The Pants addresses of the tasks this check leaves alone.

 @param otherChecksTasks - the tasks other checks run

 @param exemptions - the tasks that cannot run on a hosted runner

 @param containerTasks - the tasks the container tests check runs, which this check leaves to that job

 @param fuzzTasks - the tasks the fuzz check runs, which this check leaves to that job

 @returns each address

 @example
 ```ts
 leftOutAddressesOf({ otherChecksTasks: ['//package/a/core:test:unit'], exemptions: [], containerTasks: { tested: new Map() } }); // new Set(['//package/a/core:test.unit'])
 ```
 */
export function leftOutAddressesOf({
  otherChecksTasks,
  exemptions,
  containerTasks = { tested: new Map(), },
  fuzzTasks = { tested: new Map(), },
}: {
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly PackageTestExemption[];
  readonly containerTasks?: TestableContainerTasks;
  readonly fuzzTasks?: TestableFuzzTasks;
},): ReadonlySet<string> {
  return new Set([
    ...otherChecksTasks,
    ...exemptions.map(function taskOfExemption(entry,): string {
      return entry.task;
    },),
    ...containerTasks.tested
      .keys(),
    ...fuzzTasks.tested
      .keys(),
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
 What a check knows of the ways its job treats packages, their costs and the packages to choose from.
 */
export type SampleProfile = {
  readonly allWays?: readonly string[];
  readonly waysOf?: (folder: string,) => readonly string[];
  readonly costOf?: (folder: string,) => number;
  readonly candidates?: Iterable<string>;
  readonly runs?: string;
  /**
   What a sample item is called in a reason line, `package` unless the check samples crates.
   */
  readonly counted?: string;
};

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
   The files the job itself runs and the files they import, directly or through other files, a change to which selects
   every package. Empty until the check chooser reads them from the commit.
   */
  readonly jobFiles: readonly string[];
  /**
   The test kinds of each package that holds suites.
   */
  readonly suiteKinds?: ReadonlyMap<string, readonly string[]>;
  /**
   What the check knows of its ways when a job program changes, or nothing to sample package tests.
   */
  readonly sampleProfile?: SampleProfile;
  /**
   Reads the file import graph of one commit, when the check chooser supplies it.
   */
  readonly importGraphAt?: (commit: string,) => Promise<ImportGraph>;
  /**
   The programs the packages' `BUILD` files start by path in another package, and the packages that start them.
   */
  readonly programStarts?: readonly {
    readonly program: string;
    readonly package: string
  }[];
};

/**
 The packages the package tests check runs: every package's TypeScript type check and unit tests except the tasks another
 check already runs and the exempt ones.

 @param buildFiles - each package folder's `BUILD` text

 @param tsconfigTexts - each package folder's `tsconfig.json` text

 @param rootBuildText - the root `BUILD` file's text, which declares the inputs outside the packages

 @param otherChecksTasks - the tasks other checks run

 @param exemptions - the tasks that cannot run on a hosted runner

 @param containerTasks - the tasks the container tests check runs, read from the same inputs when left out

 @param fuzzTasks - the tasks the fuzz check runs, read from the same inputs when left out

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
  containerTasks,
  fuzzTasks,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly tsconfigTexts: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly PackageTestExemption[];
  readonly containerTasks?: TestableContainerTasks;
  readonly fuzzTasks?: TestableFuzzTasks;
},): TestablePackages {
  /**
   The tasks the container tests check runs, which no job of this check runs.
   */
  const containerTasksUsed = containerTasks ?? testableContainerTasksOf({
    buildFiles,
    rootBuildText,
    otherChecksTasks,
    exemptions: CONTAINER_TEST_EXEMPTIONS,
  },);
  /**
   The tasks the fuzz check runs, which no job of this check runs.
   */
  const fuzzTasksUsed = fuzzTasks ?? testableFuzzTasksOf({
    buildFiles,
    rootBuildText,
    otherChecksTasks,
    exemptions: FUZZ_TASK_EXEMPTIONS,
  },);
  /**
   Every Pants address that is not this check's to run.
   */
  const leftOutAddresses = leftOutAddressesOf({
    otherChecksTasks,
    exemptions,
    containerTasks: containerTasksUsed,
    fuzzTasks: fuzzTasksUsed,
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
      tools: [...toolsNeededBy({
        folder,
        needs: PACKAGE_TEST_RUNNER_NEEDS,
      },),],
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
