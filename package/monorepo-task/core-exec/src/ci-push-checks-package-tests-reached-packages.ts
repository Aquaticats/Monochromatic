/**
 The package folders that reach some files, and the packages that reach a changed documentation page or read pages in
 a form the scan cannot place.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { ImportGraph, } from './ci-push-checks-package-tests-import-graph.ts';
import { isDocumentationPagePath, } from './ci-push-checks-package-tests-documentation-page-readers.ts';
import { testFileReachOf, } from './ci-push-checks-package-tests-file-selection.ts';
import { workspaceFolderOf, } from './ci-push-checks-package-tests-import-paths.ts';

//region The folders of files

/**
 The package folders of some files, each once.

 @param files - repository-relative file paths

 @returns each package folder holding one of them

 @example
 ```ts
 foldersOfFiles(['package/a/core/src/index.ts']); // ['package/a/core']
 ```
 */
export function foldersOfFiles(files: Iterable<string>,): ReadonlySet<string> {
  /**
   The folders found so far.
   */
  const folders = new Set<string>();
  for (const file of files) {
    /**
     The folder the file sits in, when it sits in a package.
     */
    const folder = workspaceFolderOf(file,);
    if (folder.present) folders.add(folder.value,);
  }
  return folders;
}

//endregion The folders of files

//region The packages that reach a changed page

/**
 The package folders that reach a changed documentation page, or whose files read pages in a form the scan cannot place.

 @param changedPaths - the changed paths of the range

 @param importGraph - the import graph of the commit

 @returns each reached package folder, once

 @example
 ```ts
 documentationPageReachedPackagesOf({ changedPaths: ['package/a/core/README.md'], importGraph });
 ```
 */
export function documentationPageReachedPackagesOf({
  changedPaths,
  importGraph,
}: {
  readonly changedPaths: readonly string[];
  readonly importGraph: ImportGraph;
},): readonly string[] {
  /**
   The changed paths that are documentation pages.
   */
  const pageChangedFiles = changedPaths.filter(function isPage(path: string,): boolean {
    return isDocumentationPagePath(path,);
  },);
  if (pageChangedFiles.length === 0) return [];
  /**
   The paths and files that reach a changed page.
   */
  const reach = testFileReachOf({
    changedFiles: pageChangedFiles,
    graph: importGraph,
  },);
  /**
   The paths and files that reach a changed page.
   */
  const { reached, } = reach;
  /**
   The paths that reach a changed page.
   */
  const reachedPaths = reached.keys();
  /**
   The package folders reached so far.
   */
  const folders = new Set<string>(foldersOfFiles(reachedPaths,),);
  for (const folder of importGraph.documentationPageReaderFallbackFolders
    .keys()) folders.add(folder,);
  return [...folders,];
}

//endregion The packages that reach a changed page
