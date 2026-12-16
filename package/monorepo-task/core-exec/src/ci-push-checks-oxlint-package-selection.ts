/**
 The package selection the Oxlint package check runs each push.

 A push lints the packages it changed, the packages whose lint reads a changed package or a shared lint input, and the
 packages that were red at the last run that looked at them. A package that passed and has not changed since is not
 looked at again. A lost, unreadable or malformed record lints every package.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  decodeOxlintRecordState,
  isOxlintSharedReadPath,
  isPackageFolder,
  OXLINT_ALL_PACKAGES,
  OXLINT_PACKAGES_CHECK_ID,
  PACKAGE_FILE_PATH_MIN_PARTS,
  PACKAGE_FOLDER_PART_COUNT,
} from './ci-push-checks-oxlint-record-state.ts';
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

//endregion Constants

//region The package folder of one changed path

/**
 The package folder one changed path sits in, or {@link NOTHING_FOUND} when it sits outside every package folder.

 @param path - repository-relative path

 @returns `package/<category>/<name>`, or nothing

 @example
 ```ts
 folderOfChangedPath('package/logger/core/src/wait.ts'); // 'package/logger/core'
 ```
 */
function folderOfChangedPath(path: string,): Absence<string> {
  /**
   The path's own parts.
   */
  const parts = path.split('/',);
  if ((parts.length < PACKAGE_FILE_PATH_MIN_PARTS) || (parts[0] !== 'package')) return NOTHING_FOUND;
  /**
   The three leading parts, which name the package folder.
   */
  const folder = parts.slice(
    0,
    PACKAGE_FOLDER_PART_COUNT,
  )
    .join('/',);
  return isPackageFolder(folder,) ? present(folder,) : NOTHING_FOUND;
}

//endregion The package folder of one changed path

//region Selecting the packages one push lints

/**
 The result of selecting the packages one run lints.
 */
export type OxlintSelection = {
  /**
   Whether every package is selected, in which case {@link packages} is empty.
   */
  readonly all: boolean;
  /**
   The selected package folders, ordered, when {@link all} is false.
   */
  readonly packages: readonly string[];
};

/**
 Every package folder that declares one folder as a dependency, directly or through another folder.

 @param graph - the dependency graph of the commit under test

 @returns a map from a folder to the folders whose lint reads it

 @example
 ```ts
 dependentFoldersOf(graph).get('package/logger/core'); // ['package/consumer/core']
 ```
 */
export function dependentFoldersOf(graph: DependencyGraph,): ReadonlyMap<string, readonly string[]> {
  /**
   Every folder that declares another, in the order the graph lists them.
   */
  const dependents = new Map<string, string[]>();
  for (const [folder, declares,] of graph.declares) {
    for (const dependency of declares) {
      /**
       The list of folders that already depend on this one.
       */
      const list = dependents.get(dependency,);
      if (list === undefined) dependents.set(
        dependency,
        [folder,],
      );
      else if (!list.includes(folder,)) list.push(folder,);
    }
  }
  return dependents;
}

/**
 Every folder whose lint reads one changed folder, itself included.

 @param folder - the changed package folder

 @param dependents - reverse dependency map

 @returns the folder and every folder that depends on it, directly or transitively

 @example
 ```ts
 foldersReadingChangedPackage({ folder: 'package/logger/core', dependents: dependentFoldersOf(graph) });
 ```
 */
function withDependentsOf({
  folder,
  dependents,
}: {
  readonly folder: string;
  readonly dependents: ReadonlyMap<string, readonly string[]>;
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
      seen.add(dependent,);
      stack.push(dependent,);
    }
  }
  return [...seen,];
}

/**
 The packages one push lints: the changed packages, every package whose lint reads a changed package or a shared lint
 input, and every package that was red at the last run that looked at it.

 @param changed - the check's range, or `start: whole-tree` for every package

 @param graph - the dependency graph of the commit under test

 @param redPackages - packages the last record said were red

 @returns all packages, or the selected package folders ordered

 @example
 ```ts
 selectOxlintPackages({ changed, graph, redPackages: [], });
 ```
 */
export function selectOxlintPackages({
  changed,
  graph,
  redPackages,
}: {
  readonly changed: ChangedPaths;
  readonly graph: DependencyGraph;
  readonly redPackages: readonly string[];
},): OxlintSelection {
  if (changed.start === 'whole-tree') {
    return {
      all: true,
      packages: [],
    };
  }
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,];
  if (paths.some(function isShared(path: string,): boolean {
    return isOxlintSharedReadPath(path,);
  },)) {
    return {
      all: true,
      packages: [],
    };
  }
  /**
   The folders selected because something they lint reads changed.
   */
  const selected = new Set<string>(redPackages,);
  /**
   The reverse dependency map, read once for this selection.
   */
  const dependents = dependentFoldersOf(graph,);
  for (const path of paths) {
    /**
     The package folder this changed path belongs to, when it belongs to one.
     */
    const folder = folderOfChangedPath(path,);
    if (!folder.present) continue;
    for (const affected of withDependentsOf({
      folder: folder.value,
      dependents,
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

//endregion Selecting the packages one push lints

//region The plan's decision for this check

/**
 The plan's decision for the Oxlint package check on one run.

 The check runs when it has packages to lint or every package is selected. A push to main reads the state its own record
 carries; a run with no usable record, or one whose read failed, lints every package, which is the coverage-safe answer.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decideOxlintCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, graph });
 ```
 */
export async function decideOxlintCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  graph,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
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
  if (kind === 'dispatch') {
    return {
      id: OXLINT_PACKAGES_CHECK_ID,
      run: true,
      start: 'whole-tree',
      reason: 'a manual dispatch runs every check over the whole tree',
      record: 'never',
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  if (kind === 'schedule') {
    return {
      id: OXLINT_PACKAGES_CHECK_ID,
      run: true,
      start: 'whole-tree',
      reason: 'the daily run starts the whole Linux profile over the whole tree',
      record: 'never',
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  if (kind === 'request') {
    /**
     The packages the request's cumulative range selects.
     */
    const selection = selectOxlintPackages({
      changed: requestChanged,
      graph,
      redPackages: [],
    },);
    if (selection.all) {
      return {
        id: OXLINT_PACKAGES_CHECK_ID,
        run: true,
        start: requestChanged.start,
        reason: 'the request changes what every package\'s lint reads',
        record: 'never',
        packages: OXLINT_ALL_PACKAGES,
        fail: false,
      };
    }
    if (selection.packages
      .length
      === 0) {
      return {
        id: OXLINT_PACKAGES_CHECK_ID,
        run: false,
        start: requestChanged.start,
        reason: 'nothing the TypeScript packages\' lint reads changed in the request',
        record: 'never',
        packages: '',
        fail: false,
      };
    }
    return {
      id: OXLINT_PACKAGES_CHECK_ID,
      run: true,
      start: requestChanged.start,
      reason: `lints ${String(selection.packages
        .length,)} package(s) the request changed`,
      record: 'never',
      packages: selection.packages
        .join(' ',),
      fail: false,
    };
  }
  if (kind === 'push-other') {
    return {
      id: OXLINT_PACKAGES_CHECK_ID,
      run: true,
      start: 'whole-tree',
      reason: 'a push to another branch reads the whole tree',
      record: 'never',
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  if (record.kind !== 'found') {
    return {
      id: OXLINT_PACKAGES_CHECK_ID,
      run: true,
      start: 'whole-tree',
      reason: record.kind === 'unreadable'
        ? `its record could not be read, so it lints every package: ${record.message}`
        : 'no record of a passed run, so it lints every package',
      record: whenRunning,
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  /**
   The state token the record step carried, or nothing when it carried none.
   */
  const recordState = record.state === undefined ? NOTHING_FOUND : present(record.state,);
  /**
   The red packages the record's state token holds, or why it cannot be read.
   */
  const decoded = decodeOxlintRecordState(recordState,);
  if (!decoded.present) {
    return {
      id: OXLINT_PACKAGES_CHECK_ID,
      run: true,
      start: 'whole-tree',
      reason: `${decoded.reason}, so it lints every package`,
      record: whenRunning,
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  /**
   What changed since the commit the record names.
   */
  const changed = await changedPathsFrom(record.commit,);
  /**
   The packages this push lints.
   */
  const selection = selectOxlintPackages({
    changed,
    graph,
    redPackages: decoded.value,
  },);
  if (selection.all) {
    return {
      id: OXLINT_PACKAGES_CHECK_ID,
      run: true,
      start: record.commit,
      reason: 'a change to what every package\'s lint reads selects every package',
      record: whenRunning,
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  /**
   The commit in the short form a reason line names.
   */
  const shortCommit = record.commit
    .slice(
    0,
    SHORT_COMMIT_LENGTH,
    );
  if (selection.packages
    .length
    === 0) {
    return {
      id: OXLINT_PACKAGES_CHECK_ID,
      run: false,
      start: record.commit,
      reason: `nothing the packages' lint reads changed since ${shortCommit} and no package is red`,
      record: 'always',
      packages: '',
      fail: false,
    };
  }
  /**
   How many packages the record still carries as red.
   */
  const redCount = decoded.value
    .length;
  return {
    id: OXLINT_PACKAGES_CHECK_ID,
    run: true,
    start: record.commit,
    reason: redCount > 0
      ? `lints ${String(selection.packages
        .length,)} package(s) since ${shortCommit}: the changed ones and ${String(redCount,)} still red`
      : `lints ${String(selection.packages
        .length,)} changed package(s) since ${shortCommit}`,
    record: whenRunning,
    packages: selection.packages
      .join(' ',),
    fail: false,
  };
}

//endregion The plan's decision for this check
