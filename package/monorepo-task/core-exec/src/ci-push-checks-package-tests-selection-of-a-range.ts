/**
 Selecting the packages one range tests from the changed files, the file import graph, the declared reads, the package
 edges the graph cannot see, and the sample of ways the tests run when a program that runs them changed.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import { packageListChangesAmongShared, } from './ci-push-checks-package-list-changes.ts';
import { contentInputsImpactOfRange, } from './ci-push-checks-package-tests-content-inputs.ts';
import {
  manifestFallbackFoldersOf,
  narrowedFoldersOf,
} from './ci-push-checks-package-tests-import-selection.ts';
import { versionOnlyPackageManifestPathsOfRange, } from './ci-push-checks-package-manifests-version-only.ts';
import { isChangelogPath, } from './ci-push-checks-ignored-range-changes.ts';
import { importersClosureOf, type ImportGraph, } from './ci-push-checks-package-tests-import-graph.ts';
import {
  isInSourceFolderOfPackage,
  packageFolderOf,
  testFilesReachingChanged,
  unitTestFilesAmongPaths,
  type PackageTestFileSelection,
  type PackageTestFileSelections,
} from './ci-push-checks-package-tests-file-selection.ts';
import { lockImpactOfRange, } from './ci-push-checks-package-tests-lock-changes.ts';
import {
  keptRedPackagesOf,
  readersOf,
} from './ci-push-checks-package-tests-readers.ts';
import {
  PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
  PNPM_LOCK_PATH,
  sharedPatternsOfPackageTests,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import { selectionWithSampleOf, } from './ci-push-checks-package-tests-sample.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
import { reasonForEveryPackageOf, } from './ci-push-checks-package-tests-what-calls-for-every-package.ts';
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
import { catalogueChangeOfRange, } from './ci-push-checks-what-a-catalogue-change-reaches.ts';
import type { RootBuildImpact, } from './ci-push-checks-what-a-root-build-change-reaches.ts';

/**
 The packages one range tests: the changed ones, those whose resolved dependencies changed, every package that depends on
 one of those, every package whose test declares it reads a changed path, and the red ones.

 @param changed - the check's range, or `start: whole-tree` for every package

 @param redPackages - packages the last record said were red

 @param graph - the dependency graph of the commit under test

 @param testable - what can be tested

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files at one commit at once, when the check chooser supplies one

 @param sharedInputPatterns - the paths that select every package, beside the files the root `BUILD` gives every test

 @param rootBuild - what the range's change of the root `BUILD` reaches, or nothing when it was not read by content, which
   leaves that file a shared input

 @param rootInputsShared - whether the inputs the root `BUILD` gives every test select every package, which the browser
   tests check keeps and this check no longer does

 @param importGraph - the file import graph of the commit, which narrows the changed packages to their importers

 @param everyPackageAction - what the check does when every package is selected, for the reason line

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
  everyPackageAction = 'tests every package',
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
  readonly everyPackageAction?: string;
},): Promise<PackageSelection> {
  /**
   The changed paths, in the order the range listed them, without a changelog no test reads.
   */
  const paths = [...changed.paths,].filter(function isRead(path: string,): boolean {
    return !isChangelogPath(path,);
  },);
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
  const changedJobFiles = orderedFoldersOf(testable.jobFiles
    .filter(function isChanged(path: string,): boolean {
      return paths.includes(path,);
    },),);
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
  /**
   Why the range calls for every package, or nothing.
   */
  const everyPackageReason = await reasonForEveryPackageOf({
    changed,
    catalogueWasRead: catalogue.retasked !== undefined,
    changedJobFiles,
    followedLists: listChanges.readPaths,
    shared,
    ...(rootBuild === undefined ? {} : { rootBuild, }),
    headCommit,
    textAt,
    everyPackageAction,
  },);
  if (everyPackageReason !== '') {
    return {
      all: true,
      packages: [],
      reason: everyPackageReason,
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
      reason: `${impact.reason}, so it ${everyPackageAction}`,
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
      reason: `${content.reason}, so it ${everyPackageAction}`,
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
   The changed package folders whose manifest changed beyond its version line.
   */
  const manifestFallbackForSelection = await manifestFallbackFoldersOf({
    paths: relevantPaths,
    textAt,
    startCommit: changed.start,
    headCommit,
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
      manifestFallback: manifestFallbackForSelection,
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
  const redKept = keptRedPackagesOf({
    redPackages,
    testable,
    graph,
  },);
  /**
   The packages whose tests declare they read a changed path, including through the shared block.
   */
  const allReaders = readersOf({
    paths: relevantPaths,
    tested: testable.tested,
    named: importGraph !== undefined,
  },);
  /**
   The packages the push reaches and keeps red before a sample, each once.
   */
  const reachedPackages = orderedFoldersOf([
    ...[
      ...reached,
      ...allReaders,
      ...(rootBuild?.listed ?? []),
      ...content.listed,
      ...listChanges.listed,
      ...(catalogue.retasked ?? []),
    ].filter(function isTested(folder: string,): boolean {
      return testable.tested
        .has(folder,);
    },),
    ...redKept,
  ],);
  /**
   The selection including the sample of ways the tests run.
   */
  const selection = selectionWithSampleOf({
    reachedPackages,
    changedJobFiles,
    tested: testable.tested,
    ...(testable.sampleProfile === undefined ? {} : { profile: testable.sampleProfile, }),
  },);
  if ((importGraph === undefined) || selection.all || (selection.packages.length === 0)) return selection;
  /**
   The package folders whose every unit test file runs, with why.
   */
  const allReasons = new Map<string, string>();
  /**
   Records why every test file of one package runs, keeping the first reason recorded.

   @param folders - the folders whose every file runs

   @param reason - why every file runs
   */
  function markAll(folders: Iterable<string>, reason: string,): void {
    for (const folder of folders) {
      if (!allReasons.has(folder,)) allReasons.set(
        folder,
        reason,
      );
    }
  }
  markAll(redKept, 'its record is red',);
  markAll(nonFileReached, 'a lock, content input or root build change reached it',);
  markAll(allReaders, 'a test of the package declares it reads a changed path',);
  markAll(rootBuild?.listed ?? [], 'the root build listed it',);
  markAll(content.listed, 'a content-read input listed it',);
  markAll(listChanges.listed, 'a changed list listed it',);
  markAll(catalogue.retasked ?? [], 'the check catalogue change listed it',);
  if (manifestFallbackForSelection.length > 0) {
    markAll(manifestFallbackForSelection, 'its manifest changed beyond its version',);
    markAll(withDependentsOf({
      folders: manifestFallbackForSelection,
      graph: presentGraph,
    },), 'the manifest of a package it reads changed',);
  }
  /**
   The package folders whose imports or manifest the graph cannot trust.
   */
  const untrusted = [
    ...importGraph.unparseablePackages,
    ...importGraph.unresolvedPackages,
    ...importGraph.unreadableManifestFolders,
  ];
  if (untrusted.length > 0) {
    markAll(untrusted, 'its imports or manifest the graph cannot trust',);
    markAll(withDependentsOf({
      folders: untrusted,
      graph: presentGraph,
    },), 'a package it reads has imports or a manifest the graph cannot trust',);
  }
  /**
   The packages whose changed file lies outside their source folder, or is no longer held by the commit.
   */
  const outsideReason = new Map<string, string>();
  for (const path of relevantPaths) {
    /**
     The package folder holding the changed path, empty outside every package.
     */
    const folder = packageFolderOf(path,);
    if (folder === '') continue;
    if (!isInSourceFolderOfPackage(path,)) {
      if (!outsideReason.has(folder,)) outsideReason.set(
        folder,
        `changed outside its source folder: ${path}`,
      );
      continue;
    }
    if (!importGraph.paths.has(path,)) {
      if (!outsideReason.has(folder,)) outsideReason.set(
        folder,
        `changed file the commit does not hold: ${path}`,
      );
    }
  }
  if (outsideReason.size > 0) {
    for (const [folder, reason,] of outsideReason) markAll([folder,], reason,);
    markAll(withDependentsOf({
      folders: [...outsideReason.keys(),],
      graph: presentGraph,
    },), 'a package it reads changed outside its source folder',);
  }
  if (testable.programStarts !== undefined) {
    /**
     The changed files and the files that import them.
     */
    const reachedFiles = new Set([
      ...relevantPaths,
      ...importersClosureOf({
        files: relevantPaths,
        graph: importGraph,
      },),
    ],);
    markAll(testable.programStarts
      .filter(function startsChangedProgram(start) {
        return reachedFiles.has(start.program,);
      },)
      .map(function packageOfStart(start) {
        return start.package;
      },), 'a task of the package starts a changed program',);
  }
  /**
   The packages the sample added beyond the push's reached packages.
   */
  const reachedSet = new Set(reachedPackages,);
  /**
   Each selected package's unit test file selection.
   */
  const testFiles = new Map<string, PackageTestFileSelection>();
  for (const folder of selection.packages) {
    /**
     The all-files reason for this package, when one applies.
     */
    const allReason = allReasons.get(folder,);
    if (allReason !== undefined) {
      testFiles.set(
        folder,
        {
          all: true,
          reason: allReason,
        },
      );
      continue;
    }
    if (!reachedSet.has(folder,)) {
      testFiles.set(
        folder,
        {
          all: true,
          reason: 'the sample of test ways after a job program changed',
        },
      );
      continue;
    }
    /**
     Every active unit test file of this package in the commit's tree.
     */
    const packageTestFiles = unitTestFilesAmongPaths({
      folder,
      paths: importGraph.paths,
    },);
    /**
     The files that reach the changed paths.
     */
    const choice = testFilesReachingChanged({
      folder,
      changedFiles: relevantPaths,
      graph: importGraph,
      testFiles: packageTestFiles,
    },);
    if (choice.all) {
      testFiles.set(
        folder,
        choice,
      );
      continue;
    }
    if ((choice.total > 0) && (choice.files.length === choice.total)) {
      testFiles.set(
        folder,
        {
          all: true,
          reason: 'every unit test file reaches the changed files in the range',
        },
      );
      continue;
    }
    testFiles.set(
      folder,
      choice,
    );
  }
  return {
    ...selection,
    testFiles: testFiles as PackageTestFileSelections,
  };
}

//endregion Selecting the packages one range tests
