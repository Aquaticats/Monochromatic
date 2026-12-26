/**
 What the package tests check brings to the shared per-package decision: which paths every package's type check and tests
 read, how a change of a lock file reaches only some packages, and which packages can be checked at all.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import { contentInputsImpactOfRange, } from './ci-push-checks-package-tests-content-inputs.ts';
import {
  lockImpactOfRange,
  movesAToolThatRunsTests,
} from './ci-push-checks-package-tests-lock-changes.ts';
import {
  PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
  PNPM_LOCK_PATH,
  sharedPatternsOfPackageTests,
  TOOL_LOCK_PATH,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import { graphWithTaskEdges, } from './ci-push-checks-package-tests-task-edges.ts';
import type { ImportGraph, } from './ci-push-checks-package-tests-import-graph.ts';
import {
  manifestFallbackFoldersOf,
  narrowedFoldersOf,
} from './ci-push-checks-package-tests-import-selection.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';
import { catalogueChangeOfRange, } from './ci-push-checks-what-a-catalogue-change-reaches.ts';
import type {
  PackageTestTarget,
  TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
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
import {
  pathsForSharedInputsOf,
  rootBuildOfRange,
  type RootBuildImpact,
  type RootBuildImpactReader,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

export { graphWithTaskEdges, } from './ci-push-checks-package-tests-task-edges.ts';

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
  named = false,
}: {
  readonly paths: readonly string[];
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  readonly named?: boolean;
},): readonly string[] {
  return [...tested.values(),]
    .filter(function readsAChange(target: PackageTestTarget,): boolean {
      return paths.some(function isRead(path: string,): boolean {
        return anyPathMatches({
          path,
          patterns: named ? target.namedFileReads ?? target.outsideReads : target.outsideReads,
        },);
      },);
    },)
    .map(function folderOfTarget(target: PackageTestTarget,): string {
      return target.folder;
    },);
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

 @param rootBuild - what the range's change of the root `BUILD` reaches, or nothing when it was not read by content, which
   leaves that file a shared input

 @param rootInputsShared - whether the inputs the root `BUILD` gives every test select every package, which the browser
   tests check keeps and this check no longer does

 @param importGraph - the file import graph of the commit, which narrows the changed packages to their importers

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
  rootBuild,
  sharedInputPatterns = PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
  rootInputsShared = false,
  importGraph,
}: {
  readonly changed: ChangedPaths;
  readonly redPackages: readonly string[];
  readonly graph: DependencyGraph;
  readonly testable: TestablePackages;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly rootBuild?: RootBuildImpact;
  readonly sharedInputPatterns?: readonly string[];
  readonly rootInputsShared?: boolean;
  readonly importGraph?: ImportGraph;
},): Promise<PackageSelection> {
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,];
  /**
   What a change of the check catalogue reaches, when the range changed it and it was read by content.
   */
  const catalogue = await catalogueChangeOfRange({
    changed,
    headCommit,
    textAt,
  },);
  /**
   The inputs that select every package's tests.
   */
  const shared = sharedPatternsOfPackageTests({
    sharedInputPatterns,
    testable,
    catalogueWasRead: catalogue.retasked !== undefined,
    rootInputsShared,
  },);
  if ((changed.start === WHOLE_TREE_START)
    || pathsForSharedInputsOf({
      paths,
      rootBuildWasRead: rootBuild !== undefined,
    },)
      .some(function isShared(path: string,): boolean {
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
  if (rootBuild?.all === true) {
    return {
      all: true,
      packages: [],
      reason: `${rootBuild.reason}, so it tests every package`,
    };
  }
  if (paths.includes(TOOL_LOCK_PATH,) && (await movesAToolThatRunsTests({
    start: changed.start,
    headCommit,
    textAt,
  },))) {
    return {
      all: true,
      packages: [],
      reason: 'the tool lock changed a tool that runs the tests, so it tests every package',
    };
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
   What the check's content-read inputs reach in this range.
   */
  const content = await contentInputsImpactOfRange({
    changed,
    headCommit,
    textAt,
    rootInputsShared,
  },);
  if (content.all) {
    return {
      all: true,
      packages: [],
      reason: `${content.reason}, so it tests every package`,
    };
  }
  /**
   The changed package folders themselves.
   */
  const changedFolders = changedFoldersOf(paths,);
  /**
   The graph with the edges the package targets declare beyond their manifests.
   */
  const presentGraph = graphWithTaskEdges({
    graph,
    tested: testable.tested,
  },);
  /**
   Every folder a change of the lock, a content input or the root BUILD reaches under the present rule.
   */
  const nonFileReached = withDependentsOf({
    folders: [
      ...impact.folders,
      ...content.reached,
      ...(rootBuild?.reached ?? []),
    ],
    graph: presentGraph,
  },);
  /**
   Every folder a change reaches, the testable ones among them or not.
   */
  const reached = importGraph === undefined
    ? withDependentsOf({
      folders: [
        ...changedFolders,
        ...impact.folders,
        ...content.reached,
        ...(rootBuild?.reached ?? []),
      ],
      graph: presentGraph,
    },)
    : narrowedFoldersOf({
      changedPaths: paths,
      changedFolders,
      importGraph,
      graph: presentGraph,
      tested: testable.tested,
      readers: readersOf({
        paths,
        tested: testable.tested,
        named: true,
      },),
      nonFileReached,
      manifestFallback: await manifestFallbackFoldersOf({
        paths,
        textAt,
        startCommit: changed.start,
        headCommit,
      },),
      ...(testable.programStarts === undefined ? {} : { programStarts: testable.programStarts, }),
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
        ...(rootBuild?.listed ?? []),
        ...content.listed,
        ...(catalogue.retasked ?? []),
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

 @param rootImpactFrom - reads what the root `BUILD`'s change reaches from one commit, or nothing to keep that file a
   shared input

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
  rootImpactFrom,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly testable: TestablePackages;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly rootImpactFrom?: RootBuildImpactReader;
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
        /**
         The file import graph of the commit, when the plan supplies one.
         */
        const importGraph = testable.importGraphAt === undefined
          ? undefined
          : await testable.importGraphAt(headCommit,);
        return await selectTestedPackages({
          changed,
          redPackages,
          graph,
          testable,
          headCommit,
          textAt,
          ...(importGraph === undefined ? {} : { importGraph, }),
          ...(await rootBuildOfRange({
            changed,
            ...(rootImpactFrom === undefined ? {} : { impactFrom: rootImpactFrom, }),
          },)),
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
