/**
 Source-file snapshot and tree walk for the staged runtime image context.
 */

import type { Dirent, } from 'node:fs';
import {
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import { matchesAnyPattern, } from './image-context-excludes.ts';

//region Errors

/**
 Reads the errno code of a caught value.

 @param error - Caught value

 @returns Its `code` when it carries a string one, otherwise nothing

 @example
 ```ts
 expect(errorCodeOf({ code: 'ENOENT' })).toBe('ENOENT');
 ```
 */
export function errorCodeOf(error: unknown,): string | undefined {
  if ((typeof error !== 'object') || (error === null) || (!('code' in error)))
    return undefined;
  return typeof error.code === 'string' ? error.code : undefined;
}

/**
 Reports whether a caught value is a missing-path error.

 @param error - Caught value

 @returns True for `ENOENT`

 @example
 ```ts
 expect(isMissingPathError({ code: 'ENOENT' })).toBe(true);
 ```
 */
export function isMissingPathError(error: unknown,): boolean {
  return errorCodeOf(error,) === 'ENOENT';
}

/**
 Builds the error for a repository source file that vanished during staging.

 @param relativePath - Source path that vanished

 @param cause - Copy or read failure that showed it gone

 @returns Error naming the vanished source file

 @example
 ```ts
 throw vanishedSourceError('src/a.ts', error);
 ```
 */
export function vanishedSourceError(relativePath: string, cause: unknown,): Error {
  return new Error(
    `source file ${relativePath} vanished while staging the image build context`,
    { cause, },
  );
}

//endregion Errors

//region Source files

/**
 Reads the repository's source file list and removes tracked files already deleted.

 Tracked files plus untracked files that are not ignored are the repository's
 sources. A tracked file deleted in the working tree was already absent before
 staging and keeps the existing skipped-file behaviour; a source file that
 disappears after this snapshot is a staging failure.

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
  return new Set(listed.stdout
    .split('\0',)
    .filter(function nonEmpty(path: string,): boolean {
      return (path !== '') && (!deletedPaths.has(path,));
    },),);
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

 @returns A source path under the directory, or nothing when none was there

 @example
 ```ts
 const vanished = firstSourceUnder(sourceFiles, 'package/a');
 ```
 */
export function firstSourceUnder(
  sourceFiles: ReadonlySet<string>,
  relativeDirectory: string,
): string | undefined {
  /**
   Prefix that names paths under the directory.
   */
  const prefix = relativeDirectory === '' ? '' : `${relativeDirectory}/`;
  for (const path of sourceFiles) {
    if (path.startsWith(prefix,))
      return path;
  }
  return undefined;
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
  readonly excludePatterns: readonly RegExp[];
  readonly sourceFiles: ReadonlySet<string>;
  readonly tree: ContextTree;
},): Promise<void> {
  /**
   Directory entries at the current level.
   */
  let entries: Dirent[];
  try {
    entries = await readdir(
      join(
        options.repoRoot,
        options.relativeDirectory,
      ),
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (isMissingPathError(error,)) {
      /**
       Source file under the directory that vanished before its listing.
       */
      const vanished = firstSourceUnder(
        options.sourceFiles,
        options.relativeDirectory,
      );
      if (vanished !== undefined)
        throw vanishedSourceError(vanished, error,);
      return;
    }
    throw error;
  }
  for (const entry of entries) {
    if (matchesAnyPattern(entry.name, options.excludePatterns,))
      continue;
    /**
     Path of this entry relative to the repository root.
     */
    const relativePath = options.relativeDirectory === ''
      ? entry.name
      : `${options.relativeDirectory}/${entry.name}`;
    if (entry.isDirectory()) {
      options.tree.directories.push(relativePath,);
      await collectContextTree({
        ...options,
        relativeDirectory: relativePath,
      },);
    }
    else if (entry.isFile() || entry.isSymbolicLink()) {
      options.tree.leaves.push(relativePath,);
    }
  }
}

//endregion Context tree
