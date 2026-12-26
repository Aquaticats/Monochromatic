/**
 Selecting the packages one range tests from the changed files, the file import graph, the declared reads, the package
 edges the graph cannot see, and the sample of ways the tests run when a program that runs them changed.

 Imports only `node:` builtins and sibling modules that do, because the plan runs with the runner's own Node.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  isReadList,
  packageListChangesAmongShared,
} from './ci-push-checks-package-list-changes.ts';
import { contentInputsImpactOfRange, } from './ci-push-checks-package-tests-content-inputs.ts';
import {
  manifestFallbackFoldersOf,
  narrowedFoldersOf,
} from './ci-push-checks-package-tests-import-selection.ts';
import { versionOnlyPackageManifestPathsOfRange, } from './ci-push-checks-package-manifests-version-only.ts';
import type { ImportGraph, } from './ci-push-checks-package-tests-import-graph.ts';
import {
  lockImpactOfRange,
  movesAToolThatRunsTests,
} from './ci-push-checks-package-tests-lock-changes.ts';
import {
  keptRedPackagesOf,
  readersOf,
} from './ci-push-checks-package-tests-readers.ts';
import {
  PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
  PNPM_LOCK_PATH,
  sharedPatternsOfPackageTests,
  TOOL_LOCK_PATH,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import {
  selectionWithTestSampleOf,
  withJobProgramNoteOf,
} from './ci-push-checks-package-tests-sample.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
import { graphWithTaskEdges, } from './ci-push-checks-package-tests-task-edges.ts';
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
  type CommitTextReader,
  type CommitTextsReader,
} from './ci-push-checks-types.ts';
import {
  catalogueChangeOfRange,
  CHECK_CATALOGUE_DATA_PATH,
} from './ci-push-checks-what-a-catalogue-change-reaches.ts';
import {
  pathsForSharedInputsOf,
  type RootBuildImpact,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

/**
 The packages one range tests: the changed ones, those whose resolved dependencies changed, every package that depends on
 one of those, every package whose test declares it reads a changed path, and the red ones.

 @param changed - the check's range, or `start: whole-tree` for every package

 @param redPackages - packages the last record said were red

 @param graph - the dependency graph of the commit under test

 @param testable - what can be tested

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files at one commit at once, when the plan supplies one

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
  textsAt,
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
  readonly textsAt?: CommitTextsReader;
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
   The changed files the job itself runs, ordered.
   */
  const changedJobFiles = testable.jobFiles
    .filter(function isChanged(path: string,): boolean {
      return paths.includes(path,);
    },)
    .toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
  /**
   A reason with the job program note added when one changed.

   @param reason - the reason already found

   @returns the reason, with the note when a job program changed

   @example
   ```ts
   withJobProgramNote('a shared input changed, so it tests every package');
   ```
   */
  function withJobProgramNote(reason: string,): string {
    return withJobProgramNoteOf({
      reason,
      changedJobFiles,
    },);
  }
  /**
   The inputs that select every package's tests.
   */
  const shared = sharedPatternsOfPackageTests({
    sharedInputPatterns,
    testable,
    rootInputsShared,
  },);
  /**
   The changed lists this check loaded, read by their entries.
   */
  const listChanges = await packageListChangesAmongShared({
    paths,
    sharedPatterns: shared,
    jobFiles: testable.jobFiles,
    start: changed.start,
    headCommit,
    textAt,
  },);
  if (changed.start === WHOLE_TREE_START) {
    return {
      all: true,
      packages: [],
    };
  }
  if (paths.includes(CHECK_CATALOGUE_DATA_PATH,) && (catalogue.retasked === undefined)) {
    return {
      all: true,
      packages: [],
      reason: withJobProgramNote(`${CHECK_CATALOGUE_DATA_PATH} could not be read, so it tests every package`),
    };
  }
  /**
   The lists this check followed.
   */
  const { readPaths: followedPaths, } = listChanges;
  /**
   A changed list the job loaded that could not be read.
   */
  const unreadJobList = changedJobFiles.find(function isUnread(path: string,): boolean {
    return isReadList(path,) && (!followedPaths.has(path,));
  },);
  if (unreadJobList !== undefined) {
    return {
      all: true,
      packages: [],
      reason: withJobProgramNote(`${unreadJobList} could not be read, so it tests every package`),
    };
  }
  if (pathsForSharedInputsOf({
    paths,
    rootBuildWasRead: rootBuild !== undefined,
  },)
    .some(function isShared(path: string,): boolean {
      /**
       The lists that were read, which no longer select every package.
       */
      const { readPaths, } = listChanges;
      return (!readPaths.has(path,)) && isAmongSharedPaths({
        path,
        patterns: shared,
      },);
    },)) {
    return {
      all: true,
      packages: [],
      ...(changedJobFiles.length === 0 ? {} : { reason: withJobProgramNote('a shared input of the tests changed, so it tests every package'), }),
    };
  }
  if (rootBuild?.all === true) {
    return {
      all: true,
      packages: [],
      reason: withJobProgramNote(`${rootBuild.reason}, so it tests every package`),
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
      reason: withJobProgramNote('the tool lock changed a tool that runs the tests, so it tests every package'),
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
      reason: withJobProgramNote(`${impact.reason}, so it tests every package`),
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
      reason: withJobProgramNote(`${content.reason}, so it tests every package`),
    };
  }
  /**
   The changed `package.json` paths whose only change is the version line, which is no change for this check.
   */
  const versionOnly = await versionOnlyPackageManifestPathsOfRange({
    changed: {
      start: changed.start,
      paths: new Set(paths,),
    },
    headCommit,
    textAt,
    ...(textsAt === undefined ? {} : { textsAt, }),
  },);
  /**
   The changed paths that matter to this check, without a manifest that changed only its version.
   */
  const relevantPaths = paths.filter(function isNotVersionOnly(path: string,): boolean {
    return !versionOnly.has(path,);
  },);
  /**
   The changed package folders themselves.
   */
  const changedFolders = changedFoldersOf(relevantPaths,);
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
      changedPaths: relevantPaths,
      changedFolders,
      importGraph,
      graph: presentGraph,
      tested: testable.tested,
      readers: readersOf({
        paths: relevantPaths,
        tested: testable.tested,
        named: true,
      },),
      nonFileReached,
      manifestFallback: await manifestFallbackFoldersOf({
        paths: relevantPaths,
        textAt,
        startCommit: changed.start,
        headCommit,
      },),
      ...(testable.programStarts === undefined ? {} : {
        programStarts: testable.programStarts
          .filter(function isNotJobFile(start: {
            readonly program: string;
            readonly package: string
          },): boolean {
            return !isAmongSharedPaths({
              path: start.program,
              patterns: testable.jobFiles,
            },);
          },),
      }),
    },);
  /**
   The packages the push reaches and keeps red, before the sample.
   */
  const reachedPackages = orderedFoldersOf([
    ...[
      ...reached,
      ...readersOf({
        paths: relevantPaths,
        tested: testable.tested,
        named: importGraph !== undefined,
      },),
      ...(rootBuild?.listed ?? []),
      ...content.listed,
      ...listChanges.listed,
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
  ],);
  if (changedJobFiles.length === 0) return {
    all: false,
    packages: reachedPackages,
  };
  return {
    all: false,
    ...selectionWithTestSampleOf({
      reachedPackages,
      changedJobFiles,
      tested: testable.tested,
    },),
  };
}

//endregion Selecting the packages one range tests
