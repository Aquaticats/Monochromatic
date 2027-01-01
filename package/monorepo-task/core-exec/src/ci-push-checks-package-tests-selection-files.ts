/**
 The unit test files each selected package runs for one range, from the package edges the range selected and the files
 that reach the changed paths.

 A package that must run every file is marked by its reason first; the rest run only the files that reach the changed
 paths in the range, or every file when all of them do.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  isInSourceFolderOfPackage,
  packageFolderOf,
  testFilesReachingChanged,
  unitTestFilesAmongPaths,
  type PackageTestFileSelection,
  type PackageTestFileSelections,
} from './ci-push-checks-package-tests-file-selection.ts';
import { isDocumentationPagePath, } from './ci-push-checks-package-tests-documentation-page-readers.ts';
import {
  importersClosureOf,
  type ImportGraph,
} from './ci-push-checks-package-tests-import-graph.ts';
import {
  withDependentsOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';

//region Choosing the files of each selected package

/**
 The folders and reason of each package-level selection that runs every test file of the package.
 */
type AllFilesReason = readonly [
  readonly string[],
  string,
];

/**
 The unit test file selection of each selected package for one range.

 @param selection - the selected packages, with any sample already added

 @param reachedPackages - the packages the push reached before the sample

 @param relevantPaths - the changed paths the range reads

 @param redKept - the packages the record marks red

 @param nonFileReached - the packages a lock, content input or root build change reached

 @param allReaders - the packages whose tests declare they read a changed path

 @param listed - the packages each additional package-level change listed, with its reason

 @param manifestFallback - the changed package folders whose manifest changed beyond its version

 @param presentGraph - the package graph with its task and tsconfig edges

 @param importGraph - the file import graph of the commit

 @param programStarts - the programs packages start by path in another package, when known

 @returns each selected package's test file choice

 @example
 ```ts
 testFileSelectionsOfRange({ selection, reachedPackages, relevantPaths, redKept, nonFileReached, allReaders, listed, manifestFallback, presentGraph, importGraph });
 ```
 */
export function testFileSelectionsOfRange({
  selection,
  reachedPackages,
  relevantPaths,
  redKept,
  nonFileReached,
  allReaders,
  listed,
  manifestFallback,
  presentGraph,
  importGraph,
  programStarts = [],
}: {
  readonly selection: PackageSelection;
  readonly reachedPackages: readonly string[];
  readonly relevantPaths: readonly string[];
  readonly redKept: readonly string[];
  readonly nonFileReached: Iterable<string>;
  readonly allReaders: readonly string[];
  readonly listed: readonly AllFilesReason[];
  readonly manifestFallback: readonly string[];
  readonly presentGraph: DependencyGraph;
  readonly importGraph: ImportGraph;
  readonly programStarts?: readonly {
    readonly program: string;
    readonly package: string
  }[];
}): PackageTestFileSelections {
  /**
   The package folders whose every unit test file runs, with why.
   */
  const allReasons = new Map<string, string>();
  /**
   Records why every test file of one package runs, keeping the first reason recorded.

   @param folders - the folders whose every file runs

   @param reason - why every file runs

   @example
   ```ts
   markAll({ folders: [A], reason: 'its record is red' });
   ```
   */
  function markAll({
    folders,
    reason,
  }: {
    readonly folders: Iterable<string>;
    readonly reason: string;
  },): void {
    for (const folder of folders) {
      if (!allReasons.has(folder,)) allReasons.set(
        folder,
        reason,
      );
    }
  }
  markAll({
    folders: redKept,
    reason: 'its record is red',
  },);
  markAll({
    folders: nonFileReached,
    reason: 'a lock, content input or root build change reached it',
  },);
  markAll({
    folders: allReaders,
    reason: 'a test of the package declares it reads a changed path',
  },);
  for (const [folders, reason,] of listed) markAll({
    folders,
    reason,
  },);
  if (manifestFallback.length > 0) {
    markAll({
      folders: manifestFallback,
      reason: 'its manifest changed beyond its version',
    },);
    markAll({
      folders: withDependentsOf({
        folders: manifestFallback,
        graph: presentGraph,
      },),
      reason: 'the manifest of a package it reads changed',
    },);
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
    markAll({
      folders: untrusted,
      reason: 'its imports or manifest the graph cannot trust',
    },);
    markAll({
      folders: withDependentsOf({
        folders: untrusted,
        graph: presentGraph,
      },),
      reason: 'a package it reads has imports or a manifest the graph cannot trust',
    },);
  }
  /**
   The packages whose changed file lies outside their source folder, or is no longer held by the commit.
   */
  const outsideReason = new Map<string, string>();
  /**
   The paths the commit's tree holds.
   */
  const treePaths = importGraph.paths;
  /**
   Whether any changed path is a documentation page of a package.
   */
  const pageChanged = relevantPaths.some(function isPage(path: string,): boolean {
    return isDocumentationPagePath(path,);
  },);
  for (const path of relevantPaths) {
    /**
     The package folder holding the changed path, empty outside every package.
     */
    const folder = packageFolderOf(path,);
    if (folder === '') continue;
    // A page the tree holds is judged by the mention rule, not by the rule for other files outside `src`.
    if (isDocumentationPagePath(path,) && treePaths.has(path,)) continue;
    if (!isInSourceFolderOfPackage(path,)) {
      if (!outsideReason.has(folder,)) outsideReason.set(
        folder,
        `changed outside its source folder: ${path}`,
      );
      continue;
    }
    if (treePaths.has(path,)) continue;
    if (outsideReason.has(folder,)) continue;
    outsideReason.set(
      folder,
      `changed file the commit does not hold: ${path}`,
    );
  }
  if (outsideReason.size > 0) {
    for (const [folder, reason,] of outsideReason) markAll({
      folders: [folder,],
      reason,
    },);
    markAll({
      folders: withDependentsOf({
        folders: [...outsideReason.keys(),],
        graph: presentGraph,
      },),
      reason: 'a package it reads changed outside its source folder',
    },);
  }
  if (pageChanged) {
    for (const [folder, file,] of importGraph.documentationPageReaderFallbackFolders) {
      markAll({
        folders: [folder,],
        reason: `reads documentation pages in a form the selection cannot place: ${file}`,
      },);
    }
  }
  if (programStarts.length > 0) {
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
    markAll({
      folders: programStarts
        .filter(function startsChangedProgram(start) {
          return reachedFiles.has(start.program,);
        },)
        .map(function packageOfStart(start) {
          return start.package;
        },),
      reason: 'a task of the package starts a changed program',
    },);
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
    if ((choice.total > 0) && (choice.files
      .length
      === choice.total)) {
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
  return testFiles;
}

//endregion Choosing the files of each selected package
