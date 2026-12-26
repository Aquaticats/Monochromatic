/**
 Which Rust crates the Rust tests check can test, read from their `BUILD` files.

 A crate is found by its own `test` target, so a crate added later is tested without anyone naming it. A crate whose test
 target another check of the catalogue already runs is left to that check, and so is one an entry of
 `ci-push-checks-rust-tests-exemptions.data.ts` names with its reason.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import {
  addressOf,
  closureInputsOf,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import { CRATE_TEST_EXTRA_READS, } from './ci-push-checks-rust-tests-extra-reads.data.ts';
import {
  CARGO_RUNNABLE,
  CRATE_TEST_TARGET_NAME,
  CRATE_WINDOW_TEST_TARGET_NAME,
  crateTestTargetNameOf,
  foldersTestedByOtherChecks,
  targetsReaderOf,
} from './ci-push-checks-rust-tests-other-checks.ts';
import {
  inputsBeyondSharedBlockOf,
  rootDeclarationsOf,
  type RootDeclarations,
} from './ci-push-checks-package-tests-declared-inputs.ts';
import type {
  PackageTestTarget,
  TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  isPackageFolder,
  PACKAGE_FOLDER_PART_COUNT,
} from './ci-push-checks-per-package-record-state.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type PushCheck,
} from './ci-push-checks-types.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

//region Constants

//endregion Constants

//region What the check can test

/**
 One crate test task that the Rust tests check leaves out, and why.
 */
export type CrateTestExemption = {
  /**
   The task reference, as `//package/a/b:test`.
   */
  readonly task: string;
  /**
   What keeps it from running here, or which other check runs it.
   */
  readonly reason: string;
  /**
   The id of the catalogue check that runs the same tests under another task name, when that is why it is left out.
   */
  readonly coveredBy?: string;
};

/**
 What the Rust tests check can test, what it leaves alone and the crate graph a change spreads through. It has no job
 files: the package tests job alone reads those.
 */
export type TestableCrates = Omit<TestablePackages, 'jobFiles'> & {
  /**
   The dependency graph of the crates alone, which `path =` entries of the `Cargo.toml` files make.
   */
  readonly cargoGraph: DependencyGraph;
};

/**
 The task reference of one crate's tests.

 @param folder - the package folder

 @param name - the name of the target that tests the crate

 @returns the task reference

 @example
 ```ts
 crateTestTaskOf({ folder: 'package/a/core-rust' }); // '//package/a/core-rust:test'
 ```
 */
export function crateTestTaskOf({
  folder,
  name = CRATE_TEST_TARGET_NAME,
}: {
  readonly folder: string;
  readonly name?: string;
},): string {
  return `//${folder}:${name}`;
}

//endregion What the check can test

//region The tested crates

/**
 The package folders one folder reaches through the manifests' entries, directly or through other packages.

 @param folder - the package folder

 @param graph - the dependency graph of the manifests

 @returns every folder reached

 @example
 ```ts
 reachedByManifests({ folder: 'package/a/core-rust', graph });
 ```
 */
function reachedByManifests({
  folder,
  graph,
}: {
  readonly folder: string;
  readonly graph: DependencyGraph;
},): ReadonlySet<string> {
  /**
   The folders reached so far.
   */
  const reached = new Set<string>();
  /**
   The folders still to follow.
   */
  const pending = [folder,];
  while (pending.length > 0) {
    /**
     The next folder to follow.
     */
    const next = pending.pop() ?? '';
    for (const dependency of graph.declares
      .get(next,)
      ?? []) {
      if (reached.has(dependency,)) continue;
      reached.add(dependency,);
      pending.push(dependency,);
    }
  }
  return reached;
}

/**
 What the check reads of the paths a crate's test declares outside its folder. A test that runs Cargo alone reads no
 TypeScript package, yet its declared inputs hold the closure of the crate's `package.json` entries, which name tooling:
 the paths in a package that holds no crate and that the manifests reach are left out.

 @param folder - the crate's package folder

 @param runnable - what runs the test target

 @param reads - the declared path patterns

 @param graph - the dependency graph of every manifest

 @param cargoFolders - every folder that holds a crate

 @returns the patterns the check follows

 @example
 ```ts
 readsOfCrate({ folder: 'package/a/core-rust', runnable: '//:cargo', reads: [], graph, cargoFolders });
 ```
 */
function readsOfCrate({
  folder,
  runnable,
  reads,
  graph,
  cargoFolders,
}: {
  readonly folder: string;
  readonly runnable: string;
  readonly reads: readonly string[];
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
},): readonly string[] {
  if (runnable !== CARGO_RUNNABLE) return reads;
  /**
   The packages the manifests reach from the crate.
   */
  const reached = reachedByManifests({
    folder,
    graph,
  },);
  return reads.filter(function isRead(pattern: string,): boolean {
    /**
     The package folder the pattern starts with.
     */
    const named = pattern.split('/',)
      .slice(
      0,
      PACKAGE_FOLDER_PART_COUNT,
      )
      .join('/',);
    return (!reached.has(named,)) || cargoFolders.has(named,);
  },);
}

/**
 The test target of one crate, or nothing when its `BUILD` file declares none: the package folders whose tasks run first
 and the paths outside its own folder that it, or a task it runs after, declares it reads. A crate with a window test
 reads what that target does too, the nested compositor it starts among it.

 @param folder - the crate's package folder

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @param declared - what the root `BUILD` declares

 @param graph - the dependency graph of every manifest

 @param cargoFolders - every folder that holds a crate

 @returns the target, or nothing

 @example
 ```ts
 crateTargetOf({ folder: 'package/a/core-rust', targetsOf, declared, graph, cargoFolders });
 ```
 */
function crateTargetOf({
  folder,
  targetsOf,
  declared,
  graph,
  cargoFolders,
}: {
  readonly folder: string;
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly declared: RootDeclarations;
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
},): Absence<PackageTestTarget> {
  /**
   The targets of the crate's own `BUILD` file.
   */
  const targets = targetsOf(folder,);
  /**
   The name of the one that tests the crate.
   */
  const name = crateTestTargetNameOf({ targets, },);
  if (!name.present) return NOTHING_FOUND;
  /**
   The crate's own test target.
   */
  const target = targets.get(name.value,);
  if (target === undefined) return NOTHING_FOUND;
  /**
   The targets the check runs for this crate: its tests and, when it declares one, its window test.
   */
  const run = targets.has(CRATE_WINDOW_TEST_TARGET_NAME,)
    ? [
      name.value,
      CRATE_WINDOW_TEST_TARGET_NAME,
    ]
    : [name.value,];
  /**
   The folders of the other packages whose tasks those targets run first.
   */
  const dependencyFolders = run
    .flatMap(function dependenciesOfTarget(started: string,): readonly string[] {
      return targets.get(started,)
        ?.dependencies
        ?? [];
    },)
    .map(function folderOfDependency(address: string,): string {
      return addressOf({
        from: folder,
        address,
      },)
        .folder;
    },)
    .filter(function isOtherPackage(named: string,): boolean {
      return (named !== folder) && isPackageFolder(named,);
    },);
  /**
   Every path outside its folder that the test and the tasks before it declare.
   */
  const declaredReads = inputsBeyondSharedBlockOf({
    folder,
    invalidationSources: closureInputsOf({
      starts: run.map(function addressOfRun(started: string,): {
        readonly folder: string;
        readonly name: string;
      } {
        return {
          folder,
          name: started,
        };
      },),
      targetsOf,
    },),
    declared,
  },);
  return present({
    folder,
    // A crate's test runs Cargo, so it has no TypeScript unit test, type check or tsconfig of the package kind.
    unitTestTask: '',
    typeCheckTask: '',
    windowTestTask: targets.has(CRATE_WINDOW_TEST_TARGET_NAME,)
      ? `//${folder}:${CRATE_WINDOW_TEST_TARGET_NAME}`
      : '',
    testTasks: [],
    lintTasks: [],
    tsconfigFolders: [],
    taskDependencyFolders: [...new Set(dependencyFolders,),],
    outsideReads: [
      ...readsOfCrate({
        folder,
        runnable: target.runnable,
        reads: declaredReads,
        graph,
        cargoFolders,
      },),
      ...CRATE_TEST_EXTRA_READS[folder] ?? [],
    ],
  },);
}

/**
 The crate test targets the Rust tests check runs: every crate's own `test` target except those another check runs and
 the named ones.

 @param buildFiles - each package folder's `BUILD` text

 @param rootBuildText - the root `BUILD` file's text, which declares the inputs outside the packages

 @param cargoFolders - every folder that holds a crate

 @param cargoGraph - the dependency graph of the crates

 @param graph - the dependency graph of every manifest

 @param otherChecks - the catalogue's other checks

 @param exemptions - the named test tasks left out

 @returns the targets by package folder, the folders left out and the crate graph

 @example
 ```ts
 testedCratesOf({ buildFiles, rootBuildText: '', cargoFolders, cargoGraph, otherChecks: [], exemptions: [] });
 ```
 */
export function testedCratesOf({
  buildFiles,
  rootBuildText,
  cargoFolders,
  cargoGraph,
  graph,
  otherChecks,
  exemptions,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
  readonly cargoFolders: ReadonlySet<string>;
  readonly cargoGraph: DependencyGraph;
  readonly graph: DependencyGraph;
  readonly otherChecks: readonly PushCheck[];
  readonly exemptions: readonly CrateTestExemption[];
},): TestableCrates {
  /**
   Each `BUILD` file's targets, read once.
   */
  const targetsOf = targetsReaderOf({
    buildFiles,
    rootBuildText,
  },);
  /**
   What the root `BUILD` declares.
   */
  const declared = rootDeclarationsOf({ rootBuildText, },);
  /**
   The test addresses the named entries leave out.
   */
  const named = new Set(exemptions.map(function addressOfEntry(entry: CrateTestExemption,): string {
    return pantsTargetAddressOf({ task: entry.task, },);
  },),);
  /**
   The crates another check tests.
   */
  const testedElsewhere = foldersTestedByOtherChecks({
    targetsOf,
    otherChecks,
  },);
  /**
   The targets this check runs, ordered by folder.
   */
  const tested = new Map<string, PackageTestTarget>();
  /**
   The crate folders whose tests are not this check's.
   */
  const leftOut = new Set<string>();
  for (const folder of [...cargoFolders,].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },)) {
    /**
     The name of the target that tests the crate, or the usual one for a folder that declares none.
     */
    const testTarget = crateTestTargetNameOf({ targets: targetsOf(folder,), },);
    /**
     The crate's test task.
     */
    const task = crateTestTaskOf({
      folder,
      ...(testTarget.present ? { name: testTarget.value, } : {}),
    },);
    if (testedElsewhere.has(folder,) || named.has(pantsTargetAddressOf({ task, },),)) {
      leftOut.add(folder,);
      continue;
    }
    /**
     The crate's own test target, when it declares one.
     */
    const target = crateTargetOf({
      folder,
      targetsOf,
      declared,
      graph,
      cargoFolders,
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
    sharedInputs: [],
    cargoGraph,
  };
}

/**
 Nothing to test, for a plan that was given no crate.

 @returns no target, no folder and an empty graph

 @example
 ```ts
 noTestableCrates();
 ```
 */
export function noTestableCrates(): TestableCrates {
  return {
    tested: new Map(),
    leftOut: new Set(),
    present: new Set(),
    sharedInputs: [],
    cargoGraph: {
      folderOfName: new Map(),
      declares: new Map(),
    },
  };
}

//endregion The tested crates
