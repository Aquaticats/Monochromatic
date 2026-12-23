/**
 The Rust package selection the closure rule check runs each push.

 A push checks the Rust packages it changed, the packages whose closure check reads a changed package or a shared input,
 and the packages that were red at the last run that looked at them. A package that passed and has not changed since is
 not checked again. A lost, unreadable or malformed record checks every Rust package.

 @module
 */

import { SHARED_INPUT_PATTERNS, } from './ci-push-checks-catalogue.data.ts';
import {
  CLOSURE_RUST_CHECK_ID,
  decodeClosureRecordState,
  isClosurePackageFolder,
} from './ci-push-checks-closure-record-state.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import { dependentFoldersOf, } from './ci-push-checks-oxlint-package-selection.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';

//region Constants

/**
 How many characters of a commit a reason line names.
 */
const SHORT_COMMIT_LENGTH = 7;

/**
 The check id the closure rule check carries.
 */
export { CLOSURE_RUST_CHECK_ID, } from './ci-push-checks-closure-record-state.ts';

//endregion Constants

//region The shared inputs the closure rule reads

/**
 The top-level paths whose change changes what every Rust package's closure check reads.

 The shared inputs of every check reach every job; the closure rule itself lives in its own library folder, and the
 linter configuration selects the rule, so a change to either selects every Rust package.
 */
export const CLOSURE_SHARED_READ_PATTERNS: readonly string[] = [
  ...SHARED_INPUT_PATTERNS,
  'monochromatic-lint.config.jsonc',
  'package/linter/monochromatic-lint-closure/',
];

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
  return CLOSURE_SHARED_READ_PATTERNS.some(function matches(pattern: string,): boolean {
    if (pattern.endsWith('/',)) return path.startsWith(pattern,);
    if (pattern.endsWith('*',)) {
      /**
       The path the wildcard pattern starts with, without its trailing star.
       */
      const prefix = pattern.slice(
        0,
        -1,
      );
      return path.startsWith(prefix,);
    }
    return path === pattern;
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
    .toSorted(function byPath(left: string, right: string,): number {
      return left.localeCompare(right,);
    },);
}

/**
 The Rust package folder one changed path sits in, when it sits in one.

 The longest matching folder wins, so a nested crate under a package folder is selected as itself.

 @param path - repository-relative changed path

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @returns the folder, or {@link NOTHING_FOUND}

 @example
 ```ts
 closureFolderOfPath({ path: 'package/music-player/android-app/rust/src/lib.rs', cargoFolders });
 // 'package/music-player/android-app/rust'
 ```
 */
function closureFolderOfPath({
  path,
  cargoFolders,
}: {
  readonly path: string;
  readonly cargoFolders: ReadonlySet<string>;
},): Absence<string> {
  /**
   The longest matching folder so far.
   */
  let best = '';
  for (const folder of cargoFolders) {
    if (!isClosurePackageFolder(folder,)) continue;
    if (!path.startsWith(`${folder}/`,)) continue;
    if (folder.length > best.length) best = folder;
  }
  return best === '' ? NOTHING_FOUND : present(best,);
}

/**
 Every folder whose closure check reads one changed folder, itself included.

 @param folder - the changed package folder

 @param dependents - reverse dependency map

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @returns the folder and every Rust package that depends on it, directly or transitively

 @example
 ```ts
 closureWithDependentsOf({ folder: 'package/logger/core', dependents, cargoFolders });
 ```
 */
function closureWithDependentsOf({
  folder,
  dependents,
  cargoFolders,
}: {
  readonly folder: string;
  readonly dependents: ReadonlyMap<string, readonly string[]>;
  readonly cargoFolders: ReadonlySet<string>;
},): readonly string[] {
  /**
   The folders seen so far, in the order they were reached.
   */
  const seen = new Set<string>([folder,],);
  /**
   The folders still to follow.
   */
  const stack = [folder,];
  while (stack.length > 0) {
    /**
     The folder at the top of the stack, taken off so it is never followed twice.
     */
    const current = stack.pop() ?? '';
    for (const dependent of dependents.get(current,) ?? []) {
      if (seen.has(dependent,)) continue;
      if (!cargoFolders.has(dependent,)) continue;
      seen.add(dependent,);
      stack.push(dependent,);
    }
  }
  return [...seen,];
}

/**
 The Rust packages one push checks: the changed packages, every Rust package whose check reads a changed package or a
 shared input, and every package that was red at the last run that looked at it.

 @param changed - the check's range, or `start: whole-tree` for every package

 @param graph - the dependency graph of the commit under test

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @param redPackages - packages the last record said were red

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
}: {
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
  readonly redPackages: readonly string[];
},): ClosureSelection {
  if (changed.start === 'whole-tree') {
    return {
      all: true,
      packages: allClosurePackages({ cargoFolders, },),
    };
  }
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,];
  if (paths.some(function isShared(path: string,): boolean {
    return isClosureSharedReadPath(path,);
  },)) {
    return {
      all: true,
      packages: allClosurePackages({ cargoFolders, },),
    };
  }
  /**
   The folders selected because something their check reads changed, or because they were still red.
   */
  const selected = new Set<string>();
  for (const folder of redPackages) {
    if (isClosurePackageFolder(folder,)) selected.add(folder,);
  }
  /**
   The reverse dependency map, read once for this selection.
   */
  const dependents = dependentFoldersOf(graph,);
  for (const path of paths) {
    if (!isClosureInputPath(path,)) continue;
    /**
     The package folder this changed path belongs to, when it belongs to one.
     */
    const folder = closureFolderOfPath({
      path,
      cargoFolders,
    },);
    if (!folder.present) continue;
    for (const affected of closureWithDependentsOf({
      folder: folder.value,
      dependents,
      cargoFolders,
    },)) selected.add(affected,);
  }
  return {
    all: false,
    packages: [...selected,].toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },),
  };
}

//endregion Selecting the packages one push checks

//region The plan's decision for this check

/**
 The plan's decision for the closure rule check on one run.

 The check runs when it has packages to check or every Rust package is selected. A push to main reads the state its own
 record carries; a run with no usable record, or one whose read failed, checks every Rust package, which is the
 coverage-safe answer.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decideClosureRustCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, graph, cargoFolders });
 ```
 */
export async function decideClosureRustCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  graph,
  cargoFolders,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
},): Promise<{
  readonly id: string;
  readonly run: boolean;
  readonly start: string;
  readonly reason: string;
  readonly record: 'never' | 'on-success' | 'always';
  readonly packages: string;
  readonly fail: false;
}> {
  /**
   The record instruction a run that writes records gives a check it starts, or `never` on a run that writes none.
   */
  const whenRunning = kind === 'push-main' ? 'on-success' : 'never';
  /**
   Every Rust package folder the tree holds, ordered.
   */
  const everyPackage = allClosurePackages({ cargoFolders, },);
  /**
   The every-package decision for a run that checks the whole tree.
   */
  const wholeTree = function wholeTreeDecision({
    reason,
    runRecord,
  }: {
    readonly reason: string;
    readonly runRecord: 'never' | 'on-success' | 'always';
  },) {
    return {
      id: CLOSURE_RUST_CHECK_ID,
      run: true,
      start: 'whole-tree',
      reason,
      record: runRecord,
      packages: everyPackage.join(' ',),
      fail: false,
    } as const;
  };
  if (kind === 'dispatch') {
    return wholeTree({
      reason: 'a manual dispatch runs every check over the whole tree',
      runRecord: 'never',
    },);
  }
  if (kind === 'schedule') {
    return wholeTree({
      reason: 'the daily run starts the whole Linux profile over the whole tree',
      runRecord: 'never',
    },);
  }
  if (kind === 'request') {
    /**
     The packages the request's cumulative range selects.
     */
    const selection = selectClosurePackages({
      changed: requestChanged,
      graph,
      cargoFolders,
      redPackages: [],
    },);
    if (selection.packages.length === 0) {
      return {
        id: CLOSURE_RUST_CHECK_ID,
        run: false,
        start: requestChanged.start,
        reason: 'nothing the Rust packages\' closure check reads changed in the request',
        record: 'never',
        packages: '',
        fail: false,
      };
    }
    return {
      id: CLOSURE_RUST_CHECK_ID,
      run: true,
      start: requestChanged.start,
      reason: `checks ${String(selection.packages.length,)} Rust package(s) the request changed`,
      record: 'never',
      packages: selection.packages.join(' ',),
      fail: false,
    };
  }
  if (kind === 'push-other') {
    return wholeTree({
      reason: 'a push to another branch reads the whole tree',
      runRecord: 'never',
    },);
  }
  if (record.kind !== 'found') {
    return wholeTree({
      reason: record.kind === 'unreadable'
        ? `its record could not be read, so it checks every Rust package: ${record.message}`
        : 'no record of a passed run, so it checks every Rust package',
      runRecord: whenRunning,
    },);
  }
  /**
   The state token the record step carried, or nothing when it carried none.
   */
  const recordState = record.state === undefined ? NOTHING_FOUND : present(record.state,);
  /**
   The red packages the record's state token holds, or why it cannot be read.
   */
  const decoded = decodeClosureRecordState(recordState,);
  if (!decoded.present) {
    return wholeTree({
      reason: `${decoded.reason}, so it checks every Rust package`,
      runRecord: whenRunning,
    },);
  }
  /**
   What changed since the commit the record names.
   */
  const changed = await changedPathsFrom(record.commit,);
  /**
   The packages this push checks.
   */
  const selection = selectClosurePackages({
    changed,
    graph,
    cargoFolders,
    redPackages: decoded.value,
  },);
  /**
   The commit in the short form a reason line names.
   */
  const shortCommit = record.commit
    .slice(
    0,
    SHORT_COMMIT_LENGTH,
    );
  if (selection.packages.length === 0) {
    return {
      id: CLOSURE_RUST_CHECK_ID,
      run: false,
      start: record.commit,
      reason: `nothing the Rust packages' closure check reads changed since ${shortCommit} and no package is red`,
      record: 'always',
      packages: '',
      fail: false,
    };
  }
  /**
   How many packages the record still carries as red.
   */
  const redCount = decoded.value.length;
  return {
    id: CLOSURE_RUST_CHECK_ID,
    run: true,
    start: record.commit,
    reason: selection.all
      ? 'a shared input changed, so it checks every Rust package'
      : redCount > 0
        ? `checks ${String(selection.packages.length,)} Rust package(s) since ${shortCommit}: the changed ones and ${String(redCount,)} still red`
        : `checks ${String(selection.packages.length,)} changed Rust package(s) since ${shortCommit}`,
    record: whenRunning,
    packages: selection.packages.join(' ',),
    fail: false,
  };
}

//endregion The plan's decision for this check
