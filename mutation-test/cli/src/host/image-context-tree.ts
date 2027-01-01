/**
 Source-file snapshot and tree walk for the staged runtime image context.
 */

import type { Dirent, } from 'node:fs';
import {
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import spawn from 'nano-spawn';

import { matchesAnyPattern, } from './image-context-excludes.ts';

//region Errors

/**
 Reports whether a caught value is a missing-path error.

 @param error - Caught value

 @returns True for a real error carrying `ENOENT`

 @example
 ```ts
 expect(isMissingPathError(Object.assign(new Error('missing'), { code: 'ENOENT' }))).toBe(true);
 ```
 */
export function isMissingPathError(error: unknown,): boolean {
  return hasErrorCode({
    error,
    code: 'ENOENT',
  },);
}

/**
 Builds the error for a repository source file that vanished during staging.

 @param relativePath - Source path that vanished

 @param cause - Copy or read failure that showed it gone

 @returns Error naming the vanished source file

 @example
 ```ts
 throw vanishedSourceError({ relativePath: 'src/a.ts', cause: error });
 ```
 */
export function vanishedSourceError({
  relativePath,
  cause,
}: {
  readonly relativePath: string;
  readonly cause: unknown;
},): Error {
  return new Error(
    `source file ${relativePath} vanished while staging the image build context`,
    { cause, },
  );
}

//endregion Errors

//region Source files

/**
 Status tag `git ls-files -t` gives a tracked path that sparse checkout leaves out of the working tree.
 */
const SKIP_WORKTREE_STATUS = 'S';

/**
 Separator between a `git ls-files -t` status tag and the path.
 */
const STATUS_TAG_SEPARATOR = ' ';

/**
 Reads the repository's source file list and removes tracked files already deleted
 or left out of the working tree by a sparse checkout.

 Tracked files plus untracked files that are not ignored are the repository's
 sources, except tracked paths outside the sparse checkout, which are absent
 before staging starts and stay out of the context. A tracked file deleted in
 the working tree was already absent before staging and keeps the existing
 skipped-file behaviour; a source file that disappears after this snapshot is a
 staging failure.

 @param repoRoot - Repository root to list

 @returns Repository-relative source paths present at the snapshot

 @example
 ```ts
 const sources = await sourceFilesInRepository(repoRoot);
 ```
 */
export async function sourceFilesInRepository(repoRoot: string,): Promise<ReadonlySet<string>> {
  /**
   Source list and deleted tracked list, collected together.
   */
  const [listed, deleted] = await Promise.all([
    spawn(
      'git',
      [
        '-C',
        repoRoot,
        'ls-files',
        '-t',
        '-z',
        '--cached',
        '--others',
        '--exclude-standard',
      ],
      { cwd: repoRoot, },
    ),
    spawn(
      'git',
      [
        '-C',
        repoRoot,
        'ls-files',
        '-z',
        '--deleted',
      ],
      { cwd: repoRoot, },
    ),
  ],);
  /**
   Tracked paths deleted before staging began.
   */
  const deletedPaths = new Set(deleted.stdout
    .split('\0',)
    .filter(function nonEmpty(path: string,): boolean {
      return path !== '';
    },),);
  /**
   Source paths present at the snapshot.
   */
  const sourcePaths = new Set<string>();
  /**
   Split source records from the listed output.
   */
  const listedEntries = listed.stdout
    .split('\0',);
  for (const entry of listedEntries) {
    if (entry === '')
      continue;
    /**
     Separator between the status tag and the path in one listed record.
     */
    const separator = entry.indexOf(STATUS_TAG_SEPARATOR,);
    /**
     Status tag of the listed record.
     */
    const status = entry.slice(
      0,
      separator,
    );
    /**
     Repository-relative path of the listed record.
     */
    const path = entry.slice(separator + STATUS_TAG_SEPARATOR.length,);
    if (status === SKIP_WORKTREE_STATUS)
      continue;
    if (!deletedPaths.has(path,))
      sourcePaths.add(path,);
  }
  return sourcePaths;
}

//endregion Source files

//region Context tree

/**
 One collected staging tree.

 The leaves are regular files and symlinks relative to the repository root;
 the directories are their parent directories in walk order.
 */
export type ContextTree = {
  readonly leaves: string[];
  readonly directories: string[];
};

/**
 Finds the first source file under a vanished directory.

 @param sourceFiles - Repository source paths from the snapshot

 @param relativeDirectory - Directory whose read failed

 @returns A source path under the directory, or an empty string when none was there

 @example
 ```ts
 const vanished = firstSourceUnder({ sourceFiles, relativeDirectory: 'package/a' });
 ```
 */
export function firstSourceUnder({
  sourceFiles,
  relativeDirectory,
}: {
  readonly sourceFiles: ReadonlySet<string>;
  readonly relativeDirectory: string;
},): string {
  /**
   Prefix that names paths under the directory.
   */
  const prefix = relativeDirectory === '' ? '' : `${relativeDirectory}/`;
  for (const path of sourceFiles) {
    if (path.startsWith(prefix,))
      return path;
  }
  return '';
}

/**
 Reads one directory, treating a vanished directory as empty when no source file was under it.

 @param repoRoot - Repository root

 @param relativeDirectory - Directory to read

 @param sourceFiles - Repository source paths from the snapshot

 @returns Entries of the directory, or an empty list when a non-source directory vanished

 @throws Error when a repository source file vanished with its directory

 @example
 ```ts
 const entries = await readContextDirectory({ repoRoot, relativeDirectory: '', sourceFiles });
 ```
 */
async function readContextDirectory({
  repoRoot,
  relativeDirectory,
  sourceFiles,
}: {
  readonly repoRoot: string;
  readonly relativeDirectory: string;
  readonly sourceFiles: ReadonlySet<string>;
},): Promise<Dirent[]> {
  try {
    return await readdir(
      join(
        repoRoot,
        relativeDirectory,
      ),
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (!isMissingPathError(error,))
      throw error;
    /**
     Source file under the directory that vanished before its listing.
     */
    const vanished = firstSourceUnder({
      sourceFiles,
      relativeDirectory,
    },);
    if (vanished !== '')
      throw vanishedSourceError({
        relativePath: vanished,
        cause: error,
      },);
    return [];
  }
}

/**
 Walks one entry list in order, recursing into each directory.

 @param options - Repository root, entry list, current index, exclusions, source snapshot and collection output

 @example
 ```ts
 await collectEntry({ repoRoot, entries, index: 0, excludePatterns, sourceFiles, tree });
 ```
 */
async function collectEntry(options: {
  readonly repoRoot: string;
  readonly entries: readonly Dirent[];
  readonly index: number;
  readonly relativeDirectory: string;
  readonly excludePatterns: readonly (readonly string[])[];
  readonly sourceFiles: ReadonlySet<string>;
  readonly tree: ContextTree;
},): Promise<void> {
  /**
   Entry at the current index.
   */
  const entry = options.entries[options.index];
  if (entry === undefined)
    return;
  if (!matchesAnyPattern({
    name: entry.name,
    patterns: options.excludePatterns,
  },)) {
    /**
     Path of this entry relative to the repository root.
     */
    const relativePath = options.relativeDirectory === ''
      ? entry.name
      : `${options.relativeDirectory}/${entry.name}`;
    if (entry.isDirectory()) {
      /**
       Collected directory list.
       */
      const { directories, } = options.tree;
      directories.push(relativePath,);
      /**
       Entries of the child directory.
       */
      const childEntries = await readContextDirectory({
        repoRoot: options.repoRoot,
        relativeDirectory: relativePath,
        sourceFiles: options.sourceFiles,
      },);
      await collectEntry({
        ...options,
        entries: childEntries,
        index: 0,
        relativeDirectory: relativePath,
      },);
    }
    else if (entry.isFile() || entry.isSymbolicLink()) {
      /**
       Collected leaf list.
       */
      const { leaves, } = options.tree;
      leaves.push(relativePath,);
    }
  }
  await collectEntry({
    ...options,
    index: options.index + 1,
  },);
}

/**
 Walks the checkout and collects leaves and directories that the ignorefile keeps.

 @param options - Repository root, current relative directory, exclusions, source snapshot and collection output

 @throws Error when a repository source file vanishes during the walk

 @example
 ```ts
 await collectContextTree({ repoRoot, relativeDirectory: '', excludePatterns, sourceFiles, tree });
 ```
 */
export async function collectContextTree(options: {
  readonly repoRoot: string;
  readonly relativeDirectory: string;
  readonly excludePatterns: readonly (readonly string[])[];
  readonly sourceFiles: ReadonlySet<string>;
  readonly tree: ContextTree;
},): Promise<void> {
  /**
   Entries of the directory being walked.
   */
  const entries = await readContextDirectory({
    repoRoot: options.repoRoot,
    relativeDirectory: options.relativeDirectory,
    sourceFiles: options.sourceFiles,
  },);
  await collectEntry({
    ...options,
    entries,
    index: 0,
  },);
}

//endregion Context tree
