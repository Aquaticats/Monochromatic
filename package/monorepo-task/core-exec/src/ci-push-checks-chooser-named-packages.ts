/**
 A manual run that names packages: each named check that decides package by package looks at the named packages it can check
 and at no other, and a named check that cannot be narrowed to packages runs whole. It is how a mend is proven without
 checking every package.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { BROWSER_TESTS_CHECK_ID, } from './ci-push-checks-browser-tests-check.ts';
import { allClosurePackages, } from './ci-push-checks-closure-package-selection.ts';
import { CLOSURE_RUST_CHECK_ID, } from './ci-push-checks-closure-record-state.ts';
import {
  CONTAINER_TESTS_CHECK_ID,
  nameableContainerTestsOf,
} from './ci-push-checks-container-tests-check.ts';
import type { TestableContainerTasks, } from './ci-push-checks-container-tests-targets.ts';
import {
  FUZZ_CHECK_ID,
  nameableFuzzTasksOf,
} from './ci-push-checks-fuzz-check.ts';
import type { TestableFuzzTasks, } from './ci-push-checks-fuzz-targets.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import { OXLINT_PACKAGES_CHECK_ID, } from './ci-push-checks-oxlint-record-state.ts';
import { PACKAGE_TESTS_CHECK_ID, } from './ci-push-checks-package-tests-check.ts';
import {
  RUST_LINT_CHECK_ID,
  rustLintCratesOf,
} from './ci-push-checks-rust-lint-check.ts';
import { RUST_TESTS_CHECK_ID, } from './ci-push-checks-rust-tests-check.ts';
import type { PackageDecision, } from './ci-push-checks-per-package-decision.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';
import { WINDOWS_CRATE_TEST_GROUPS, } from './ci-push-checks-windows-crate-tests-groups.data.ts';
import { WHOLE_TREE_START, } from './ci-push-checks-types.ts';

//region What can be named

/**
 The folders each check that decides package by package can check, by the check's id.

 @param testedFolders - the folders the package tests check can test

 @param browserFolders - the folders that hold browser tests

 @param cargoFolders - every folder that holds a crate

 @param lintedFolders - the folders whose `BUILD` file declares an Oxlint task

 @param testedCrateFolders - the folders the Rust tests check can test

 @param containerTasks - what the container tests check can run

 @param fuzzTasks - what the fuzz check can run

 @returns the folders a manual run may name for each of those checks

 @example
 ```ts
 nameablePackagesOf({ testedFolders: ['package/a/core'], browserFolders: [], cargoFolders: new Set(), lintedFolders: new Set() });
 ```
 */
export function nameablePackagesOf({
  testedFolders,
  browserFolders,
  cargoFolders,
  lintedFolders,
  testedCrateFolders = [],
  containerTasks = { tested: new Map(), },
  fuzzTasks = { tested: new Map(), },
}: {
  readonly containerTasks?: TestableContainerTasks;
  readonly fuzzTasks?: TestableFuzzTasks;
  readonly testedCrateFolders?: Iterable<string>;
  readonly testedFolders: Iterable<string>;
  readonly browserFolders: Iterable<string>;
  readonly cargoFolders: ReadonlySet<string>;
  readonly lintedFolders: ReadonlySet<string>;
},): ReadonlyMap<string, ReadonlySet<string>> {
  return new Map([
    [
      PACKAGE_TESTS_CHECK_ID,
      new Set(testedFolders,),
    ],
    [
      BROWSER_TESTS_CHECK_ID,
      new Set(browserFolders,),
    ],
    [
      OXLINT_PACKAGES_CHECK_ID,
      lintedFolders,
    ],
    [
      CLOSURE_RUST_CHECK_ID,
      new Set(allClosurePackages({ cargoFolders, },),),
    ],
    [
      RUST_TESTS_CHECK_ID,
      new Set(testedCrateFolders,),
    ],
    [
      CONTAINER_TESTS_CHECK_ID,
      nameableContainerTestsOf(containerTasks,),
    ],
    [
      FUZZ_CHECK_ID,
      nameableFuzzTasksOf(fuzzTasks,),
    ],
    [
      RUST_LINT_CHECK_ID,
      new Set(rustLintCratesOf({ cargoFolders, },),),
    ],
    ...WINDOWS_CRATE_TEST_GROUPS.map(function windowsCrateGroupOf(
      group,
    ): readonly [
      string,
      ReadonlySet<string>,
    ] {
      return [
        group.id,
        new Set(group.crates,),
      ];
    },),
  ],);
}

//endregion What can be named

//region Refusing names no check could act on

/**
 Refuses a manual run's package names that the checks it names could not act on, so a misspelt folder never passes as a run
 that found nothing wrong.

 @param namedPackages - the folders the run names

 @param namedChecks - the checks the run names

 @param nameable - the folders each package-by-package check can check

 @throws {@link SelectionError} when no check is named, none of the named checks looks at packages one by one, or no
   named check can check a named folder

 @example
 ```ts
 requireNameablePackages({ namedPackages: ['package/a/core'], namedChecks: ['package-tests'], nameable });
 ```
 */
export function requireNameablePackages({
  namedPackages,
  namedChecks,
  nameable,
}: {
  readonly namedPackages: readonly string[];
  readonly namedChecks: readonly string[];
  readonly nameable: ReadonlyMap<string, ReadonlySet<string>>;
},): void {
  if (namedPackages.length === 0) return;
  /**
   The checks that look at packages one by one, in words.
   */
  const byPackage = [...nameable.keys(),].join(', ',);
  if (namedChecks.length === 0) {
    throw new SelectionError(`the manual run names packages and no check; name the checks that should look at them in the checks input, from: ${byPackage}`,);
  }
  if (!namedChecks.some(function looksByPackage(id: string,): boolean {
    return nameable.has(id,);
  },)) {
    throw new SelectionError(`the manual run names packages, and none of the checks it names (${namedChecks.join(', ',)}) looks at packages one by one; name at least one from: ${byPackage}`,);
  }
  /**
   The named folders that no named check can check.
   */
  const unknown = namedPackages.filter(function isUnknown(folder: string,): boolean {
    return !namedChecks.some(function canCheck(id: string,): boolean {
      return nameable.get(id,)
        ?.has(folder,)
        ?? false;
    },);
  },);
  if (unknown.length > 0) {
    throw new SelectionError(`the manual run names folders that none of the named checks can check: ${unknown.join(' ',)}. Name a package folder, as package/<category>/<name>, that declares a test or type check task for ${PACKAGE_TESTS_CHECK_ID}, holds a browser test file for ${BROWSER_TESTS_CHECK_ID}, an Oxlint task for ${OXLINT_PACKAGES_CHECK_ID}, a Cargo.toml for ${CLOSURE_RUST_CHECK_ID} or ${RUST_LINT_CHECK_ID}, a test target for ${RUST_TESTS_CHECK_ID}, a container test task for ${CONTAINER_TESTS_CHECK_ID}, a fuzz task for ${FUZZ_CHECK_ID}, which may be named by its address too, or a crate a Windows crate test check tests`,);
  }
}

//endregion Refusing names no check could act on

//region The decision

/**
 The decision of one named check of a run that names packages: it looks at the named folders it can check, and records
 nothing.

 @param id - the check's id

 @param namedPackages - the folders the run names

 @param checkable - the folders this check can check

 @returns the decision, which does not run the check when none of the folders is one of its own

 @example
 ```ts
 namedPackagesDecisionOf({ id: 'package-tests', namedPackages: ['package/a/core'], checkable: new Set(['package/a/core']) });
 ```
 */
export function namedPackagesDecisionOf({
  id,
  namedPackages,
  checkable,
}: {
  readonly id: string;
  readonly namedPackages: readonly string[];
  readonly checkable: ReadonlySet<string>;
},): PackageDecision {
  /**
   The named folders this check looks at, each once.
   */
  const folders = orderedFoldersOf(namedPackages.filter(function isItsOwn(folder: string,): boolean {
    return checkable.has(folder,);
  },),);
  return {
    id,
    run: folders.length > 0,
    start: WHOLE_TREE_START,
    reason: folders.length > 0
      ? `the manual run names ${String(folders.length,)} package(s) for it`
      : 'the manual run names no package this check looks at',
    record: 'never',
    packages: folders.join(' ',),
    fail: false,
  };
}

//endregion The decision
