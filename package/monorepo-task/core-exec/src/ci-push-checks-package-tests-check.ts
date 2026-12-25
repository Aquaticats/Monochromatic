/**
 What the package tests check brings to the shared per-package decision: which paths every package's type check and tests
 read, how a change of a lock file reaches only some packages, and which packages can be checked at all.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  INPUTS_READ_BY_CONTENT,
  PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
  PNPM_LOCK_PATH,
  testToolsOf,
  TOOL_LOCK_PATH,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';
import type {
  PackageTestTarget,
  TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import {
  lockImpactOf,
  type LockImpact,
} from './ci-push-checks-per-package-lock-impact.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import {
  changedFoldersOf,
  isAmongSharedPaths,
  orderedFoldersOf,
  withDependentsOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The id of the package tests check in the catalogue.
 */
export const PACKAGE_TESTS_CHECK_ID = 'package-tests';

/**
 The marker the package tests check's record step carries.
 */
export const PACKAGE_TESTS_MARKER = 'ci-push-checks-package-tests-v2';

//endregion Constants

//region Reading the lock files of a range

/**
 Reads one file's text at one commit, or an empty string when the commit holds no such file.
 */
export type CommitTextReader = (request: {
  readonly commit: string;
  readonly path: string;
},) => Promise<string>;

//endregion Reading the lock files of a range

//region Selecting the packages one range tests

/**
 The dependency graph with the edges the packages' own declarations add: a package that runs another package's task reads
 it, and so does one whose `tsconfig.json` names a file of it.

 @param graph - the manifests' own graph

 @param tested - the packages the check runs

 @returns the graph with both kinds of edges

 @example
 ```ts
 graphWithTaskEdges({ graph, tested });
 ```
 */
export function graphWithTaskEdges({
  graph,
  tested,
}: {
  readonly graph: DependencyGraph;
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
},): DependencyGraph {
  /**
   Each folder's declarations, the test targets' included.
   */
  const declares = new Map(graph.declares,);
  for (const target of tested.values()) {
    /**
     The packages this one reads that its manifest need not declare.
     */
    const added = [
      ...target.taskDependencyFolders,
      ...target.tsconfigFolders,
    ];
    if (added.length === 0) continue;
    declares.set(
      target.folder,
      orderedFoldersOf([
        ...(declares.get(target.folder,) ?? []),
        ...added,
      ],),
    );
  }
  return {
    folderOfName: graph.folderOfName,
    declares,
  };
}

/**
 What the change of the workspace's lock between two commits reaches.

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns every package, or the folders whose resolved dependencies changed

 @example
 ```ts
 await lockImpactOfRange({ start, headCommit, textAt });
 ```
 */
async function lockImpactOfRange({
  start,
  headCommit,
  textAt,
}: {
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<LockImpact> {
  /**
   The lock at each end of the range.
   */
  const [before, after,] = await Promise.all([
    textAt({
      commit: start,
      path: PNPM_LOCK_PATH,
    },),
    textAt({
      commit: headCommit,
      path: PNPM_LOCK_PATH,
    },),
  ],);
  return lockImpactOf({
    before,
    after,
  },);
}

/**
 The red packages a selection must keep: one that no longer declares a unit test target stays red until its tests run
 again, so a lost target cannot turn a red package green. A package that another check now runs, that an exemption names,
 or that the tree no longer holds is let go.

 @param redPackages - packages the last record said were red

 @param testable - what can be tested

 @param graph - the dependency graph, whose folders hold a manifest

 @returns the red packages to keep selected

 @example
 ```ts
 keptRedPackagesOf({ redPackages: ['package/a/core'], testable, graph });
 ```
 */
export function keptRedPackagesOf({
  redPackages,
  testable,
  graph,
}: {
  readonly redPackages: readonly string[];
  readonly testable: Pick<TestablePackages, 'present' | 'leftOut'>;
  readonly graph: DependencyGraph;
},): readonly string[] {
  /**
   The folders the commit still holds a package in.
   */
  const present = new Set([
    ...testable.present,
    ...graph.folderOfName
      .values(),
  ],);
  return redPackages.filter(function isKept(folder: string,): boolean {
    return present.has(folder,) && (!testable.leftOut
      .has(folder,));
  },);
}

/**
 The packages whose tests declare they read one of the changed paths.

 @param paths - the changed paths

 @param tested - the test targets

 @returns those packages

 @example
 ```ts
 readersOf({ paths: ['.github/workflows/push-checks.yml'], tested });
 ```
 */
export function readersOf({
  paths,
  tested,
}: {
  readonly paths: readonly string[];
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
},): readonly string[] {
  return [...tested.values(),]
    .filter(function readsAChange(target: PackageTestTarget,): boolean {
      return paths.some(function isRead(path: string,): boolean {
        return anyPathMatches({
          path,
          patterns: target.outsideReads,
        },);
      },);
    },)
    .map(function folderOfTarget(target: PackageTestTarget,): string {
      return target.folder;
    },);
}

/**
 Whether one input the root `BUILD` declares for every test selects every package, rather than being read by its content.

 @param input - one declared input

 @returns whether the check does not read it by content

 @example
 ```ts
 isNotReadByContent('pants.toml'); // true
 ```
 */
function isNotReadByContent(input: string,): boolean {
  return !INPUTS_READ_BY_CONTENT.has(input,);
}

/**
 The packages one range tests: the changed ones, those whose resolved dependencies changed, every package that depends on
 one of those, every package whose test declares it reads a changed path, and the red ones.

 @param changed - the check's range, or `start: whole-tree` for every package

 @param redPackages - packages the last record said were red

 @param graph - the dependency graph of the commit under test

 @param testable - what can be tested

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param sharedInputPatterns - the paths that select every package, beside the files the root `BUILD` gives every test

 @returns all packages, or the selected package folders ordered

 @example
 ```ts
 await selectTestedPackages({ changed, redPackages: [], graph, testable, headCommit, textAt });
 ```
 */
export async function selectTestedPackages({
  changed,
  redPackages,
  graph,
  testable,
  headCommit,
  textAt,
  sharedInputPatterns = PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
}: {
  readonly changed: ChangedPaths;
  readonly redPackages: readonly string[];
  readonly graph: DependencyGraph;
  readonly testable: TestablePackages;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly sharedInputPatterns?: readonly string[];
},): Promise<PackageSelection> {
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,];
  /**
   The inputs that select every package's tests.
   */
  const shared = [
    ...sharedInputPatterns,
    ...testable.sharedInputs
      .filter(isNotReadByContent,),
    ...testable.jobFiles,
  ];
  if ((changed.start === WHOLE_TREE_START)
    || paths.some(function isShared(path: string,): boolean {
      return isAmongSharedPaths({
        path,
        patterns: shared,
      },);
    },)) {
    return {
      all: true,
      packages: [],
    };
  }
  if (paths.includes(TOOL_LOCK_PATH,)) {
    /**
     The tools that run a test at each end of the range.
     */
    const [before, after,] = await Promise.all([
      textAt({
        commit: changed.start,
        path: TOOL_LOCK_PATH,
      },),
      textAt({
        commit: headCommit,
        path: TOOL_LOCK_PATH,
      },),
    ],);
    if ((testToolsOf(before,) === '') || ((testToolsOf(before,)) !== (testToolsOf(after,)))) {
      return {
        all: true,
        packages: [],
        reason: 'the tool lock changed a tool that runs the tests, so it tests every package',
      };
    }
  }
  /**
   What the range's change of the workspace's lock reaches, when it changed the lock.
   */
  const impact = paths.includes(PNPM_LOCK_PATH,)
    ? await lockImpactOfRange({
      start: changed.start,
      headCommit,
      textAt,
    },)
    : {
      all: false,
      folders: [],
    } as const;
  if (impact.all) {
    return {
      all: true,
      packages: [],
      reason: `${impact.reason}, so it tests every package`,
    };
  }
  /**
   Every folder a change reaches through the dependency graph, the testable ones among them or not.
   */
  const reached = withDependentsOf({
    folders: [
      ...changedFoldersOf(paths,),
      ...impact.folders,
    ],
    graph: graphWithTaskEdges({
      graph,
      tested: testable.tested,
    },),
  },);
  return {
    all: false,
    packages: orderedFoldersOf([
      ...[
        ...reached,
        ...readersOf({
          paths,
          tested: testable.tested,
        },),
      ].filter(function isTested(folder: string,): boolean {
        return testable.tested
          .has(folder,);
      },),
      ...keptRedPackagesOf({
        redPackages,
        testable,
        graph,
      },),
    ],),
  };
}

//endregion Selecting the packages one range tests

//region The plan's decision for this check

/**
 The plan's decision for the package tests check on one run.

 The check is heavy, so a record store that cannot be read fails it without running anything.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param testable - what can be tested

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decidePackageTestsCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, graph, testable, headCommit, textAt });
 ```
 */
export async function decidePackageTestsCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  graph,
  testable,
  headCommit,
  textAt,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly testable: TestablePackages;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageDecision> {
  return await decidePackageCheck({
    check: {
      id: PACKAGE_TESTS_CHECK_ID,
      words: {
        does: 'type checks and tests',
        reads: 'type checks and tests read',
      },
      everyPackage: function everyTestedPackage(redPackages: readonly string[],): string {
        return orderedFoldersOf([
          ...testable.tested
            .keys(),
          ...keptRedPackagesOf({
            redPackages,
            testable,
            graph,
          },),
        ],)
          .join(' ',);
      },
      unreadableStore: 'fails',
      select: async function selectForTests({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<PackageSelection> {
        return await selectTestedPackages({
          changed,
          redPackages,
          graph,
          testable,
          headCommit,
          textAt,
        },);
      },
    },
    record,
    kind,
    requestChanged,
    changedPathsFrom,
  },);
}

//endregion The plan's decision for this check
