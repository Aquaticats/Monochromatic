/**
 The root's own linted source files, which the Oxlint package check lints as one more folder, and the mark that names
 them among the check's packages.

 A push changes no package folder when it changes only a root source file such as `.changeset/changelog.ts`,
 `.pnpmfile.mjs` or `oxlint.config.ts`. The set is derived from the tracked files with the extensions Oxlint reads,
 leaving out the package trees and `doc/`, so no list of them is kept.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { OxlintProgramRunner, } from './ci-push-checks-oxlint-program.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';

//region The root's own lintable files

/**
 The folder mark that stands for the root's own files in the plan's package list and in the record state.
 */
export const OXLINT_ROOT_FOLDER = '.';

/**
 The extensions of source files Oxlint reads.
 */
const ROOT_LINT_EXTENSIONS: readonly string[] = [
  '.ts',
  '.tsx',
  '.mts',
  '.cts',
  '.js',
  '.mjs',
  '.cjs',
  '.jsx',
];

/**
 The Git pathspecs that select the root's own lintable files.
 */
const ROOT_LINT_PATHSPECS: readonly string[] = ROOT_LINT_EXTENSIONS.map(function pathspecOf(extension: string,): string {
  return `*${extension}`;
},);

/**
 The folders whose files another package or the documentation holds, not the root's own.
 */
const NOT_ROOT_FOLDERS: readonly string[] = [
  'package/',
  'package-paused/',
  'package-deprecated/',
  'doc/',
];

/**
 Whether one repository path is one of the root's own lintable files.

 @param path - repository-relative path

 @returns whether the path is a root source file Oxlint reads

 @example
 ```ts
 isRootLintFilePath('.changeset/changelog.ts'); // true
 ```
 */
export function isRootLintFilePath(path: string,): boolean {
  if (NOT_ROOT_FOLDERS.some(function isInside(pathPrefix: string,): boolean {
    return path.startsWith(pathPrefix,);
  },)) return false;
  return ROOT_LINT_EXTENSIONS.some(function hasExtension(extension: string,): boolean {
    return path.endsWith(extension,);
  },);
}

/**
 The display name of one folder the check lints, naming the root's own files in words.

 @param folder - a package folder or {@link OXLINT_ROOT_FOLDER}

 @returns the folder, or the words for the root's own files

 @example
 ```ts
 rootFolderLabelOf(OXLINT_ROOT_FOLDER); // "the root's own files"
 ```
 */
export function rootFolderLabelOf(folder: string,): string {
  return folder === OXLINT_ROOT_FOLDER ? 'the root\'s own files' : folder;
}

/**
 Lists the root's own lintable files the commit tracks.

 @param cwd - the checkout root

 @param run - what runs the `git` the listing reads

 @returns each repository-relative path, ordered

 @throws {@link Error} When Git cannot list the files, because a lint that read none would lint the whole tree

 @example
 ```ts
 await rootLintFilesOf({ cwd, run });
 ```
 */
export async function rootLintFilesOf({
  cwd,
  run,
}: {
  readonly cwd: string;
  readonly run: OxlintProgramRunner;
},): Promise<readonly string[]> {
  /**
   The Git arguments listing the tracked source files.
   */
  const args = [
    'ls-files',
    '-z',
    '--',
    ...ROOT_LINT_PATHSPECS,
  ];
  /**
   What Git answered.
   */
  const answer = await run({
    file: 'git',
    args,
    cwd,
  },);
  if (answer.status !== 0) {
    throw new Error(`git ls-files ended with status ${String(answer.status,)}, so the Oxlint check would have read no root file`,);
  }
  /**
   The root's own files found so far.
   */
  const files = new Set<string>();
  for (const path of answer
    .stdout
    .split('\0',)) {
    if (isRootLintFilePath(path,)) {
      files.add(path,);
    }
  }
  return [...files,].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

/**
 Whether one folder can stand in the Oxlint check's record: a package folder or the root's own files.

 @param folder - the folder read from the record state

 @returns whether the check can record that folder

 @example
 ```ts
 isOxlintRecordedFolder('.'); // true
 ```
 */
export function isOxlintRecordedFolder(folder: string,): boolean {
  return (folder === OXLINT_ROOT_FOLDER) || isPackageFolder(folder,);
}

//endregion The root's own lintable files
