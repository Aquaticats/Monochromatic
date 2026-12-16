/**
 The per-package state the Oxlint package check writes into its record step name, and the package selection that
 state feeds.

 The plan reads the record step of the newest run whose head this head descends from. For this check the step name
 carries one state token after the marker, `state=0` when no package is red and `state=<count>:<folder>,...` when some
 are. The state names the packages that were red when the last completed run looked at them: every other package that was
 already green stays green without its name in the record, because a package is only ever decided by the changes since
 the run the record comes from. A state token whose count does not match its list, whose folders are not package
 folders, or whose run could not be read is unreadable, and the check then lints every package.

 @module
 */

import {
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';

//region The check this state belongs to

/**
 The id of the Oxlint package check in the catalogue.
 */
export const OXLINT_PACKAGES_CHECK_ID = 'oxlint-packages';

//endregion The check this state belongs to

//region The paths every package's lint reads

/**
 The top-level files and folders whose change changes what every package's lint reads.

 The root Oxlint configuration and its shared configuration package decide the rules and plugins; the plugin packages
 hold the rule implementations the shared configuration resolves at configuration time; the wrapper and its guidance
 decide how a run is started and read; the lock and workspace files decide the linter version and its plugins; and the
 TypeScript configuration packages decide what type-aware lint sees.
 */
export const OXLINT_SHARED_READ_PATTERNS: readonly string[] = [
  'oxlint.config.ts',
  'package/config/oxlint/',
  'package/config/typescript/',
  'package/oxlint-plugin/',
  'package/monorepo-task/core-exec/src/oxlint-*',
  'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-*',
  'package/monorepo-task/core-exec/src/tool-failure.ts',
  'pnpm-lock.yaml',
  'pnpm-workspace.yaml',
  'tsconfig.json',
];

/**
 Whether one changed path changes what every package's lint reads.

 @param path - repository-relative path from the check's range

 @returns whether every package must be linted

 @example
 ```ts
 isOxlintSharedReadPath('oxlint.config.ts'); // true
 ```
 */
export function isOxlintSharedReadPath(path: string,): boolean {
  return OXLINT_SHARED_READ_PATTERNS.some(function matches(pattern: string,): boolean {
    if (pattern.endsWith('/',)) return path.startsWith(pattern,);
    if (pattern.endsWith('*',)) return path.startsWith(pattern.slice(0, -1,),);
    return path === pattern;
  },);
}

/**
 Whether one path names a package folder this repository can lint: `package/<category>/<name>`.

 @param folder - the candidate folder

 @returns whether it is a package folder

 @example
 ```ts
 isPackageFolder('package/logger/core'); // true
 ```
 */
export function isPackageFolder(folder: string,): boolean {
  const parts = folder.split('/',);
  return (parts.length === 3)
    && (parts[0] === 'package')
    && ((parts[1] ?? '') !== '')
    && ((parts[2] ?? '') !== '');
}

//endregion The paths every package's lint reads

//region Encoding and decoding the record's state token

/**
 The prefix every Oxlint record state token starts with.
 */
export const OXLINT_RECORD_STATE_PREFIX = 'state=';

/**
 The red package list as the state token a record step name carries.

 An empty list is `state=0`; a non-empty one is `state=<count>:<folder>,<folder>,...`, with the count letting a
 truncated name be told from a complete one.

 @param redPackages - package folders that were red when the run ended

 @returns the state token, with no whitespace

 @example
 ```ts
 encodeOxlintRecordState(['package/logger/core']); // 'state=1:package/logger/core'
 ```
 */
export function encodeOxlintRecordState(redPackages: readonly string[],): string {
  /**
   The distinct folders, ordered so one state always spells the same way.
   */
  const folders = [...new Set(redPackages,),].toSorted(function byPath(left: string, right: string,): number {
    return left.localeCompare(right,);
  },);
  if (folders.length === 0) return `${OXLINT_RECORD_STATE_PREFIX}0`;
  return `${OXLINT_RECORD_STATE_PREFIX}${String(folders.length,)}:${folders.join(',',)}`;
}

export type OxlintRecordStateRead =
  | {
    /**
     Whether the state token was read.
     */
    readonly present: true;
    /**
     The red package folders the token named.
     */
    readonly value: readonly string[];
  }
  | {
    /**
     Whether the state token was read.
     */
    readonly present: false;
    /**
     What was wrong with the token, for the reason line.
     */
    readonly reason: string;
  };

/**
 The red packages a state token holds, or why the token is unreadable.

 @param state - the token a record step name carried after its marker, or nothing when it carried none

 @returns the red package list, or an unreadable answer naming what was wrong

 @example
 ```ts
 decodeOxlintRecordState('state=0'); // { present: true, value: [] }
 ```
 */
export function decodeOxlintRecordState(state: string | undefined,): OxlintRecordStateRead {
  if (state === undefined) {
    return {
      present: false,
      reason: `its record step carries no ${OXLINT_RECORD_STATE_PREFIX} token`,
    };
  }
  if (!state.startsWith(OXLINT_RECORD_STATE_PREFIX,)) {
    return {
      present: false,
      reason: `its record state does not start with ${OXLINT_RECORD_STATE_PREFIX}`,
    };
  }
  const body = state.slice(OXLINT_RECORD_STATE_PREFIX.length,);
  if (body === '0') return {
    present: true,
    value: [],
  };
  const colonAt = body.indexOf(':',);
  if (colonAt <= 0) {
    return {
      present: false,
      reason: 'its record state holds no count and package list',
    };
  }
  const countText = body.slice(0, colonAt,);
  const listText = body.slice(colonAt + 1,);
  if (!/^[0-9]+$/u.test(countText,)) {
    return {
      present: false,
      reason: 'its record state count is not a whole number',
    };
  }
  const count = Number(countText,);
  if (!Number.isSafeInteger(count,) || count < 1) {
    return {
      present: false,
      reason: 'its record state count is not a positive whole number',
    };
  }
  const folders = listText.split(',',);
  if (folders.length !== count) {
    return {
      present: false,
      reason: `its record state names ${String(folders.length,)} package(s) where its count says ${String(count,)}`,
    };
  }
  const seen = new Set<string>();
  for (const folder of folders) {
    if (!isPackageFolder(folder,)) {
      return {
        present: false,
        reason: `its record state names ${folder === '' ? 'an empty folder' : `a path outside a package folder: ${folder}`}`,
      };
    }
    if (seen.has(folder,)) {
      return {
        present: false,
        reason: `its record state names ${folder} twice`,
      };
    }
    seen.add(folder,);
  }
  return {
    present: true,
    value: folders.toSorted(function byPath(left: string, right: string,): number {
      return left.localeCompare(right,);
    },),
  };
}

//endregion Encoding and decoding the record's state token

//region Selecting the packages one push lints

/**
 The value a decision's package list carries when every package is selected.
 */
export const OXLINT_ALL_PACKAGES = '*';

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
  const stack = [folder,];
  while (stack.length > 0) {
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
 selectOxlintPackages({ changed, graph, redPackages: [] });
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
  if (changed.start === 'whole-tree') return {
    all: true,
    packages: [],
  };
  /**
   The folders selected because something they lint reads changed.
   */
  const selected = new Set<string>(redPackages,);
  const dependents = dependentFoldersOf(graph,);
  let all = false;
  for (const path of changed.paths) {
    if (isOxlintSharedReadPath(path,)) {
      all = true;
      break;
    }
    /**
     The package folder that holds this path, when the path is inside a package folder.
     */
    const folder = folderOfChangedPath(path,);
    if (folder === undefined) continue;
    if (!isPackageFolder(folder,)) continue;
    for (const affected of withDependentsOf({
      folder,
      dependents,
    },)) selected.add(affected,);
  }
  if (all) return {
    all: true,
    packages: [],
  };
  return {
    all: false,
    packages: [...selected,].toSorted(function byPath(left: string, right: string,): number {
      return left.localeCompare(right,);
    },),
  };
}

/**
 The package folder one changed path sits in, or nothing when it sits outside every package folder.

 @param path - repository-relative path

 @returns `package/<category>/<name>`, or nothing

 @example
 ```ts
 folderOfChangedPath('package/logger/core/src/wait.ts'); // 'package/logger/core'
 ```
 */
function folderOfChangedPath(path: string,): string | undefined {
  const parts = path.split('/',);
  if ((parts.length < 4) || (parts[0] !== 'package')) return undefined;
  const folder = parts.slice(
    0,
    3,
  )
    .join('/',);
  return isPackageFolder(folder,) ? folder : undefined;
}

/**
 The plan's decision for the Oxlint package check on one run.

 The check runs when it has packages to lint or every package is selected. A push to main reads the state its own record
 carries; a run with no usable record, or one whose read failed, lints every package, which is the coverage-safe answer.

 @param options - the check's record, the run kind, the range reader, the graph, and whether the record writes

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decideOxlintCheck({ record, kind: 'push-main', changedPathsFrom, graph, recordOnSuccess });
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
     The packages the cumulative range selects.
     */
    const selection = selectOxlintPackages({
      changed: requestChanged,
      graph,
      redPackages: [],
    },);
    if (selection.all) {
      return {
        run: true,
        start: requestChanged.start,
        reason: 'the request changes what every package\'s lint reads',
        record: 'never',
        packages: OXLINT_ALL_PACKAGES,
        fail: false,
      };
    }
    if (selection.packages.length === 0) {
      return {
        run: false,
        start: requestChanged.start,
        reason: 'nothing the TypeScript packages\' lint reads changed in the request',
        record: 'never',
        packages: '',
        fail: false,
      };
    }
    return {
      run: true,
      start: requestChanged.start,
      reason: `lints ${String(selection.packages.length,)} package(s) the request changed`,
      record: 'never',
      packages: selection.packages.join(' ',),
      fail: false,
    };
  }
  if (kind === 'push-other') {
    return {
      run: true,
      start: 'whole-tree',
      reason: 'a push to another branch reads the whole tree',
      record: 'never',
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  if (record.kind === 'unreadable') {
    return {
      run: true,
      start: 'whole-tree',
      reason: `its record could not be read, so it lints every package: ${record.message}`,
      record: whenRunning,
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  if (record.kind === 'absent') {
    return {
      run: true,
      start: 'whole-tree',
      reason: 'no record of a passed run, so it lints every package',
      record: whenRunning,
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  /**
   The red packages the record's state token holds, or why it cannot be read.
   */
  const decoded = decodeOxlintRecordState(record.state,);
  if (!decoded.present) {
    return {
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
      run: true,
      start: record.commit,
      reason: 'a change to what every package\'s lint reads selects every package',
      record: whenRunning,
      packages: OXLINT_ALL_PACKAGES,
      fail: false,
    };
  }
  if (selection.packages.length === 0) {
    return {
      run: false,
      start: record.commit,
      reason: `nothing the packages' lint reads changed since ${record.commit.slice(0, 7,)} and no package is red`,
      record: 'always',
      packages: '',
      fail: false,
    };
  }
  /**
   The red packages still carried in the selection.
   */
  const redCount = decoded.value.length;
  return {
    run: true,
    start: record.commit,
    reason: redCount > 0
      ? `lints ${String(selection.packages.length,)} package(s) since ${record.commit.slice(0, 7,)}: the changed ones and ${String(redCount,)} still red`
      : `lints ${String(selection.packages.length,)} changed package(s) since ${record.commit.slice(0, 7,)}`,
    record: whenRunning,
    packages: selection.packages.join(' ',),
    fail: false,
  };
}

//endregion Selecting the packages one push lints
