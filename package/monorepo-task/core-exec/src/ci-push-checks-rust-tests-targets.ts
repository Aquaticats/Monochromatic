/**
 Which Rust crates the Rust tests check can test, read from their `BUILD` files.

 A crate is found by its own `test` target, so a crate added later is tested without anyone naming it. A crate whose test
 target another check of the catalogue already runs is left to that check, and so is one an entry of
 `ci-push-checks-rust-tests-exemptions.data.ts` names with its reason.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only and reads the
 generated `BUILD` layout line by line.

 @module
 */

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
import type {
  PackageTestTarget,
  TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type PushCheck,
} from './ci-push-checks-types.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

//region Constants

/**
 The name of a crate's test target in a generated `BUILD` file.
 */
export const CRATE_TEST_TARGET_NAME = 'test';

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
 What the Rust tests check can test, what it leaves alone and the crate graph a change spreads through.
 */
export type TestableCrates = TestablePackages & {
  /**
   The dependency graph of the crates alone, which `path =` entries of the `Cargo.toml` files make.
   */
  readonly cargoGraph: DependencyGraph;
};

/**
 The task reference of one crate's tests.

 @param folder - the package folder

 @returns the task reference

 @example
 ```ts
 crateTestTaskOf({ folder: 'package/a/core-rust' }); // '//package/a/core-rust:test'
 ```
 */
export function crateTestTaskOf({ folder, }: { readonly folder: string; },): string {
  return `//${folder}:${CRATE_TEST_TARGET_NAME}`;
}

//endregion What the check can test

//region What another check runs

/**
 Reads each folder's targets once, however many tasks run after them.

 @param buildFiles - each package folder's `BUILD` text

 @param rootBuildText - the root `BUILD` file's text

 @returns the targets of one folder's `BUILD` file, the root's under the empty folder

 @example
 ```ts
 targetsReaderOf({ buildFiles, rootBuildText: '' })('package/a/core');
 ```
 */
export function targetsReaderOf({
  buildFiles,
  rootBuildText,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
},): (folder: string,) => ReadonlyMap<string, BuildTarget> {
  /**
   The folders read so far.
   */
  const parsed = new Map<string, ReadonlyMap<string, BuildTarget>>();
  return function targetsOf(folder: string,): ReadonlyMap<string, BuildTarget> {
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
  };
}

/**
 Every target one task runs, as `folder:name`: its own, and through its execution dependencies the ones those run.

 @param task - a task reference, as `//package/a/core:test:unit`

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @returns every target the task runs, itself included

 @example
 ```ts
 targetsRunBy({ task: '//package/a/core:test:unit', targetsOf });
 ```
 */
export function targetsRunBy({
  task,
  targetsOf,
}: {
  readonly task: string;
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
},): ReadonlySet<string> {
  /**
   The targets reached so far.
   */
  const reached = new Set<string>();
  /**
   The targets still to follow.
   */
  const pending = [addressOf({
    from: '',
    address: pantsTargetAddressOf({ task, },),
  },),];
  while (pending.length > 0) {
    /**
     The next target to follow.
     */
    const next = pending.pop();
    if (next === undefined) break;
    /**
     The target's full name, which is how it is remembered as followed.
     */
    const key = `${next.folder}:${next.name}`;
    if (reached.has(key,)) continue;
    reached.add(key,);
    for (const dependency of targetsOf(next.folder,)
      .get(next.name,)
      ?.dependencies
      ?? []) {
      pending.push(addressOf({
        from: next.folder,
        address: dependency,
      },),);
    }
  }
  return reached;
}

/**
 Whether a check is started by a change in a folder, which the folder patterns it reads say.

 @param check - one check of the catalogue

 @param folder - the package folder

 @returns whether one of its folder patterns holds the folder

 @example
 ```ts
 isStartedByFolder({ check, folder: 'package/a/core' });
 ```
 */
function isStartedByFolder({
  check,
  folder,
}: {
  readonly check: PushCheck;
  readonly folder: string;
},): boolean {
  return check.reads
    .some(function holds(pattern: string,): boolean {
      return pattern.endsWith('/',) && `${folder}/`.startsWith(pattern,);
    },);
}

/**
 The crate folders whose test target another check runs and is started for: the check's task runs the target, and a change
 in the crate's folder starts that check.

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @param otherChecks - the catalogue's other checks

 @returns the folders another check already tests

 @example
 ```ts
 foldersTestedByOtherChecks({ targetsOf, otherChecks: CHECK_CATALOGUE });
 ```
 */
export function foldersTestedByOtherChecks({
  targetsOf,
  otherChecks,
}: {
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly otherChecks: readonly PushCheck[];
},): ReadonlySet<string> {
  /**
   The folders found so far.
   */
  const folders = new Set<string>();
  for (const check of otherChecks) {
    if (check.task === undefined) continue;
    for (const key of targetsRunBy({
      task: check.task,
      targetsOf,
    },)) {
      /**
       The folder and target name of one target the task runs.
       */
      const {
        folder,
        name,
      } = addressOf({
        from: '',
        address: `//${key}`,
      },);
      if (name !== CRATE_TEST_TARGET_NAME) continue;
      if (isStartedByFolder({
        check,
        folder,
      },)) folders.add(folder,);
    }
  }
  return folders;
}

//endregion What another check runs

//region The tested crates

/**
 The test target of one crate, or nothing when its `BUILD` file declares none: the package folders whose tasks run first
 and the paths outside its own folder that it, or a task it runs after, declares it reads.

 @param folder - the crate's package folder

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @param declared - what the root `BUILD` declares

 @returns the target, or nothing

 @example
 ```ts
 crateTargetOf({ folder: 'package/a/core-rust', targetsOf, declared });
 ```
 */
function crateTargetOf({
  folder,
  targetsOf,
  declared,
}: {
  readonly folder: string;
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly declared: RootDeclarations;
},): Absence<PackageTestTarget> {
  /**
   The crate's own test target.
   */
  const target = targetsOf(folder,)
    .get(CRATE_TEST_TARGET_NAME,);
  if (target === undefined) return NOTHING_FOUND;
  /**
   The folders of the other packages whose tasks the target runs first.
   */
  const dependencyFolders = target.dependencies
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
  return present({
    folder,
    taskDependencyFolders: [...new Set(dependencyFolders,),],
    outsideReads: inputsBeyondSharedBlockOf({
      folder,
      invalidationSources: closureInputsOf({
        starts: [
          {
            folder,
            name: CRATE_TEST_TARGET_NAME,
          },
        ],
        targetsOf,
      },),
      declared,
    },),
  },);
}

/**
 The crate test targets the Rust tests check runs: every crate's own `test` target except those another check runs and
 the named ones.

 @param buildFiles - each package folder's `BUILD` text

 @param rootBuildText - the root `BUILD` file's text, which declares the inputs outside the packages

 @param cargoFolders - every folder that holds a crate

 @param cargoGraph - the dependency graph of the crates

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
  otherChecks,
  exemptions,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
  readonly cargoFolders: ReadonlySet<string>;
  readonly cargoGraph: DependencyGraph;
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
    if (testedElsewhere.has(folder,) || named.has(pantsTargetAddressOf({ task: crateTestTaskOf({ folder, },), },),)) {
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
