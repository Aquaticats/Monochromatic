/**
 The Rust package selection the closure rule check runs each push.

 A push checks the Rust packages it changed, the packages whose closure check reads a changed package or a shared input,
 and the packages that were red at the last run that looked at them. A package that passed and has not changed since is
 not checked again. A lost, unreadable or malformed record checks every Rust package.

 @module
 */

import { CLOSURE_RUST_SHARED_INPUT_PATTERNS, } from './ci-push-checks-closure-rust-inputs.data.ts';
import {
  isClosurePackageFolder,
} from './ci-push-checks-closure-record-state.ts';
import {
  sharedPatternsWithJobFiles,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import { isChangelogPath, } from './ci-push-checks-ignored-range-changes.ts';
import type { PackageListChanges, } from './ci-push-checks-package-list-changes.ts';
import {
  changedJobFilesOf,
  selectionWithSampleOf,
} from './ci-push-checks-package-tests-sample.ts';
import { closureSampleOf, } from './ci-push-checks-rust-sample.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  isAmongSharedPaths,
  sharedPathsAmong,
} from './ci-push-checks-per-package-selection.ts';
import {
  namedListOf,
  sharedInputsChangedOf,
} from './ci-push-checks-reason-lists.ts';
import { toolLockChangeMovesRows, } from './ci-push-checks-tool-lock-rows.ts';
import {
  orderedCrateFoldersOf,
  reachedCratesOf,
  type CrateReach,
} from './ci-push-checks-rust-crates.ts';
import type { ChangedPaths, } from './ci-push-checks-types.ts';
import { pathsForWorkflowJobOf, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import {
  pathsForSharedInputsOf,
  type RootBuildImpact,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

//region Constants

/**
 The check id the closure rule check carries.
 */
export { CLOSURE_RUST_CHECK_ID, } from './ci-push-checks-closure-record-state.ts';

//endregion Constants

//region The shared inputs the closure rule reads

/**
 The top-level paths whose change changes what every Rust package's closure check reads, which the catalogue and the
 check's own selection both read.
 */
export const CLOSURE_SHARED_READ_PATTERNS: readonly string[] = CLOSURE_RUST_SHARED_INPUT_PATTERNS;

/**
 Whether one changed path changes what every Rust package's closure check reads.

 @param path - repository-relative path from the check's range

 @returns whether every Rust package must be checked

 @example
 ```ts
 isClosureSharedReadPath('package/linter/monochromatic-lint-closure/src/lib.rs'); // true
 ```
 */
export function isClosureSharedReadPath(path: string,): boolean {
  return isAmongSharedPaths({
    path,
    patterns: CLOSURE_SHARED_READ_PATTERNS,
  },);
}

/**
 Whether one changed path is a Rust source or build input of a package folder.

 A change to a TypeScript file or a README inside a package folder that also holds a crate does not change what the
 closure rule compiles, so it selects no package.

 @param path - repository-relative path

 @returns whether the path is a Rust source or build input

 @example
 ```ts
 isClosureInputPath('package/wg/cli-quicker-exempt/src/main.rs'); // true
 isClosureInputPath('package/linter/monochromatic-lint/package.json'); // false
 ```
 */
function isClosureInputPath(path: string,): boolean {
  if (path.endsWith('.rs',)) return true;
  /**
   The path's own last part.
   */
  const name = path.slice(path.lastIndexOf('/',) + 1,);
  return (name === 'Cargo.toml')
    || (name === 'Cargo.lock')
    || (name === 'build.rs')
    || (name === 'monochromatic-lint.prerequisites.jsonc');
}

/**
 How far one changed path reaches for the closure rule: a Rust source or build input reaches the crates depending on its
 package, and anything else nowhere.

 @param path - repository-relative changed path

 @returns how far it reaches

 @example
 ```ts
 closureReachOf('package/logger/core/src/lib.rs'); // 'crate-and-dependents'
 ```
 */
function closureReachOf(path: string,): CrateReach {
  return isClosureInputPath(path,) ? 'crate-and-dependents' : 'none';
}

//endregion The shared inputs the closure rule reads

//region Selecting the packages one push checks

/**
 The result of selecting the Rust packages one run checks.
 */
export type ClosureSelection = {
  /**
   Whether every Rust package is selected.
   */
  readonly all: boolean;
  /**
   The selected package folders, ordered.
   */
  readonly packages: readonly string[];
  /**
   Why every package is selected, when it is not a changed shared input.
   */
  readonly reason?: string;
  /**
   The note a reason line carries when a changed job program added the crate sample.
   */
  readonly note?: string;
};

/**
 Every Rust package folder a selection covers, ordered.

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @returns the real Rust package folders, ordered

 @example
 ```ts
 allClosurePackages({ cargoFolders: new Set(['package/a/core']) }); // ['package/a/core']
 ```
 */
export function allClosurePackages({ cargoFolders, }: {
  readonly cargoFolders: ReadonlySet<string>;
},): readonly string[] {
  return [...cargoFolders,].filter(function isPackage(folder: string,): boolean {
    return isClosurePackageFolder(folder,);
  },)
    .toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

/**
 The Rust packages one push checks: the changed packages, every Rust package whose check reads a changed package or a
 shared input, and every package that was red at the last run that looked at it.

 @param changed - the check's range, or `start: whole-tree` for every package

 @param graph - the dependency graph of the commit under test

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @param redPackages - packages the last record said were red

 @param rootBuild - what the range's change of the root `BUILD` reaches, or nothing when it was not read by content, which
   leaves that file a shared input

 @param jobFiles - the files the check's job runs, or nothing when they were not read, which leaves all of the task folder
   a shared input

 @param listChanges - the changed list modules read by their entries, when they were read

 @param ignoredPaths - the range's version-only manifests and changelogs, when they were read

 @param workflowJobChanged - whether the workflow's part for this check's job changed, left out when it was not read,
   which leaves that file a shared input

 @param toolLockChange - what the tool lock change did to the rows the closure rule reads, or nothing when it was not
   read, which selects every package

 @param toolLockChanged - whether the tool lock changed a tool or the Rust toolchain the closure rule reads, for a
   caller that gives no row detail

 @returns every Rust package, or the selected package folders ordered

 @example
 ```ts
 selectClosurePackages({ changed, graph, cargoFolders, redPackages: [] });
 ```
 */
export function selectClosurePackages({
  changed,
  graph,
  cargoFolders,
  redPackages,
  rootBuild,
  jobFiles,
  workflowJobChanged,
  toolLockChange,
  toolLockChanged,
  listChanges,
  ignoredPaths,
  preparedFolders,
}: {
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
  readonly redPackages: readonly string[];
  readonly rootBuild?: RootBuildImpact;
  readonly jobFiles?: readonly string[];
  readonly workflowJobChanged?: boolean;
  readonly toolLockChange?: {
    readonly readable: boolean;
    readonly rows: readonly string[];
  };
  readonly toolLockChanged?: boolean;
  readonly listChanges?: PackageListChanges;
  readonly ignoredPaths?: ReadonlySet<string>;
  readonly preparedFolders?: ReadonlySet<string>;
},): ClosureSelection {
  if (changed.start === 'whole-tree') {
    return {
      all: true,
      packages: allClosurePackages({ cargoFolders, },),
    };
  }
  /**
   The changed paths, in the order the range listed them, without a changelog or an ignored path.
   */
  const paths = [...changed.paths,].filter(function isRead(path: string,): boolean {
    return (!isChangelogPath(path,)) && (ignoredPaths?.has(path,) !== true);
  },);
  /**
   The changed paths with a workflow ignored when its closure job lines did not change.
   */
  const workflowPaths = pathsForWorkflowJobOf({
    paths,
    ...(workflowJobChanged === undefined ? {} : { workflowJobChanged, }),
  },);
  /**
   The inputs that select every package.
   */
  const shared = jobFiles === undefined
    ? CLOSURE_SHARED_READ_PATTERNS
    : sharedPatternsWithJobFiles({
      patterns: CLOSURE_RUST_SHARED_INPUT_PATTERNS.filter(function isNoJobPath(pattern: string,): boolean {
        return (pattern !== '.github/workflows/push-checks.yml')
          && (pattern !== '.github/actions/repo-tools-setup/');
      },),
      jobFiles,
      includeJobFiles: false,
    },);
  /**
   The changed paths that matched the shared inputs of every Rust package's closure check.
   */
  const sharedChanged = sharedPathsAmong({
    paths: pathsForSharedInputsOf({
      paths: workflowPaths,
      rootBuildWasRead: rootBuild !== undefined,
    },),
    patterns: shared,
  },)
    .filter(function isStillShared(path: string,): boolean {
      // A list that was read by its entries no longer selects every package.
      return !(listChanges?.readPaths
        .has(path,)
        ?? false);
    },);
  if (sharedChanged.length > 0) {
    return {
      all: true,
      packages: allClosurePackages({ cargoFolders, },),
      reason: `${sharedInputsChangedOf(sharedChanged)}, so it checks every Rust package`,
    };
  }
  if ((toolLockChange !== undefined) && toolLockChangeMovesRows(toolLockChange,)) {
    return {
      all: true,
      packages: allClosurePackages({ cargoFolders, },),
      reason: toolLockChange.readable
        ? `chromapm.lock.json changed the row(s) ${namedListOf(toolLockChange.rows)} the closure rule reads, so it checks every Rust package`
        : 'chromapm.lock.json could not be read as a tool lock by the closure rule, so it checks every Rust package',
    };
  }
  if ((toolLockChange === undefined)
    && (paths.includes('chromapm.lock.json',)
      ? (toolLockChanged ?? true)
      : false)) {
    return {
      all: true,
      packages: allClosurePackages({ cargoFolders, },),
      reason: 'chromapm.lock.json changed the row(s) the closure rule reads, so it checks every Rust package',
    };
  }
  if (rootBuild?.all === true) return {
    all: true,
    packages: allClosurePackages({ cargoFolders, },),
    reason: `${rootBuild.reason}, so it checks every Rust package`,
  };
  /**
   The packages the changed files and the red ones select, a package whose run reaches a changed target of the root
   counted as one whose manifest changed.
   */
  const selected = reachedCratesOf({
    changed: {
      start: changed.start,
      paths: new Set([
        ...paths,
        ...(rootBuild?.reached ?? []).map(function manifestOf(folder: string,): string {
          return `${folder}/Cargo.toml`;
        },),
      ],),
    },
    graph,
    cargoFolders,
    // A red package the tree no longer holds a crate in is let go: there is nothing left to check, and the step could
    // only fail on it for ever.
    redPackages: redPackages.filter(function holdsACrate(folder: string,): boolean {
      return cargoFolders.has(folder,);
    },),
    isOwnCrate: isClosurePackageFolder,
    reachOf: closureReachOf,
  },);
  /**
   The packages a changed list of the root is for.
   */
  const listed = [
    ...(rootBuild?.listed ?? []),
    ...(listChanges?.listed ?? []),
  ].filter(function isOwn(folder: string,): boolean {
    return cargoFolders.has(folder,) && isClosurePackageFolder(folder,);
  },);
  /**
   The crates selected before the sample.
   */
  const beforeSample = orderedCrateFoldersOf([
    ...new Set([
      ...selected,
      ...listed,
    ],),
  ],);
  /**
   The changed job files of the closure job that are no list read by its entries.
   */
  const changedJobFiles = changedJobFilesOf({
    paths: workflowPaths,
    ...(jobFiles === undefined ? {} : { jobFiles, }),
    ...(workflowJobChanged === undefined ? {} : { workflowJobChanged, }),
  },)
    .filter(function isNoList(path: string,): boolean {
      return !(listChanges?.readPaths
        .has(path,)
        ?? false);
    },);
  return selectionWithSampleOf({
    reachedPackages: beforeSample,
    changedJobFiles,
    profile: closureSampleOf({
      folders: allClosurePackages({ cargoFolders, },),
      ...(preparedFolders === undefined ? {} : { preparedFolders, }),
    },),
  },);
}

//endregion Selecting the packages one push checks
