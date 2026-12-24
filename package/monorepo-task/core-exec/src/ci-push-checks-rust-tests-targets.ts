/**
 Which Rust crates the Rust tests check can test, read from their `BUILD` files.

 A crate is found by its own `test` target, so a crate added later is tested without anyone naming it. A crate whose test
 target another check of the catalogue already runs is left to that check, and so is one an entry of
 `ci-push-checks-rust-tests-exemptions.data.ts` names with its reason.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only and reads the
 generated `BUILD` layout line by line.

 @module
 */

import { declaredInputsOf, } from './ci-push-checks-package-tests-declared-inputs.ts';
import {
  executionDependenciesOf,
  namedTargetLinesOf,
  testTargetOfLines,
  type PackageTestTarget,
  type TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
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

/**
 What a package folder's address starts with.
 */
const PACKAGE_ADDRESS_PREFIX = '//package/';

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
 The package folder and target name one address names, or nothing for an address outside the packages.

 @param address - a target address, as `//package/a/core:test`

 @returns the folder and target name, or nothing

 @example
 ```ts
 partsOfAddress('//package/a/core:test'); // present({ folder: 'package/a/core', targetName: 'test' })
 ```
 */
function partsOfAddress(address: string,): Absence<{
  readonly folder: string;
  readonly targetName: string;
}> {
  if (!address.startsWith(PACKAGE_ADDRESS_PREFIX,)) return NOTHING_FOUND;
  /**
   Where the folder ends and the target name begins.
   */
  const colonAt = address.indexOf(':',);
  if (colonAt === (-1)) return NOTHING_FOUND;
  return present({
    folder: address.slice(
      2,
      colonAt,
    ),
    targetName: address.slice(colonAt + 1,),
  },);
}

/**
 Every target address one task runs: its own, and through its execution dependencies the addresses those run.

 @param task - a task reference, as `//package/a/core:test:unit`

 @param buildFiles - each package folder's `BUILD` text

 @returns every address the task runs, itself included

 @example
 ```ts
 addressesRunBy({ task: '//package/a/core:test:unit', buildFiles });
 ```
 */
export function addressesRunBy({
  task,
  buildFiles,
}: {
  readonly task: string;
  readonly buildFiles: ReadonlyMap<string, string>;
},): ReadonlySet<string> {
  /**
   The addresses reached so far.
   */
  const reached = new Set<string>();
  /**
   The addresses still to follow.
   */
  const stack = [pantsTargetAddressOf({ task, },),];
  while (stack.length > 0) {
    /**
     The address at the top of the stack.
     */
    const address = stack.pop() ?? '';
    if (reached.has(address,)) continue;
    reached.add(address,);
    /**
     The folder and target the address names, when it names a package's.
     */
    const parts = partsOfAddress(address,);
    if (!parts.present) continue;
    /**
     The target's own lines, when the folder's `BUILD` declares it.
     */
    const target = namedTargetLinesOf({
      buildText: buildFiles.get(parts.value
        .folder,) ?? '',
      targetName: parts.value
        .targetName,
    },);
    if (!target.present) continue;
    for (const dependency of executionDependenciesOf({ target: target.value, },)) {
      stack.push(dependency.startsWith(':',) ? `//${parts.value
        .folder}${dependency}` : dependency,);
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
 The crate folders whose test target another check runs and is started for: the check's task runs the address, and a
 change in the crate's folder starts that check.

 @param buildFiles - each package folder's `BUILD` text

 @param otherChecks - the catalogue's other checks

 @returns the folders another check already tests

 @example
 ```ts
 foldersTestedByOtherChecks({ buildFiles, otherChecks: CHECK_CATALOGUE });
 ```
 */
export function foldersTestedByOtherChecks({
  buildFiles,
  otherChecks,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly otherChecks: readonly PushCheck[];
},): ReadonlySet<string> {
  /**
   The folders found so far.
   */
  const folders = new Set<string>();
  for (const check of otherChecks) {
    if (check.task === undefined) continue;
    for (const address of addressesRunBy({
      task: check.task,
      buildFiles,
    },)) {
      /**
       The folder and target the address names.
       */
      const parts = partsOfAddress(address,);
      if ((!parts.present) || (parts.value
        .targetName
        !== CRATE_TEST_TARGET_NAME)) continue;
      if (isStartedByFolder({
        check,
        folder: parts.value
          .folder,
      },)) folders.add(parts.value
        .folder,);
    }
  }
  return folders;
}

//endregion What another check runs

//region The tested crates

/**
 The test target of one crate, or nothing when its `BUILD` file declares none.

 @param folder - the crate's package folder

 @param buildFiles - each package folder's `BUILD` text

 @param rootBuildText - the root `BUILD` file's text

 @returns the target, or nothing

 @example
 ```ts
 crateTargetOf({ folder: 'package/a/core-rust', buildFiles, rootBuildText: '' });
 ```
 */
function crateTargetOf({
  folder,
  buildFiles,
  rootBuildText,
}: {
  readonly folder: string;
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
},): Absence<PackageTestTarget> {
  /**
   The crate's own test target lines.
   */
  const target = namedTargetLinesOf({
    buildText: buildFiles.get(folder,) ?? '',
    targetName: CRATE_TEST_TARGET_NAME,
  },);
  if (!target.present) return NOTHING_FOUND;
  return present(testTargetOfLines({
    folder,
    target: target.value,
    declared: declaredInputsOf({ rootBuildText, },),
  },),);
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
   The test addresses the named entries leave out.
   */
  const named = new Set(exemptions.map(function addressOfEntry(entry: CrateTestExemption,): string {
    return pantsTargetAddressOf({ task: entry.task, },);
  },),);
  /**
   The crates another check tests.
   */
  const testedElsewhere = foldersTestedByOtherChecks({
    buildFiles,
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
      buildFiles,
      rootBuildText,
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
