/**
 Copies collected leaves and directory metadata into a staged runtime image context.
 */

import {
  chmod,
  lstat,
  mkdir,
  utimes,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  isMissingPathError,
  vanishedSourceError,
} from './image-context-tree.ts';

/**
 Module logger for context staging.
 */
const l = tagged({ tag: 'mutation-test', },);

//region Copy leaves

/**
 Paths copied in one `cp` invocation, keeping its argument list well below the kernel limit.
 */
const COPY_BATCH_SIZE = 4_000;

/**
 Number of directories whose metadata is applied concurrently.
 */
const DIRECTORY_METADATA_BATCH_SIZE = 64;

/**
 Lists which paths of a copy batch no longer exist at their source.

 @param repoRoot - Repository root

 @param paths - Repository-relative paths in the batch

 @returns Paths whose source stat answered ENOENT

 @example
 ```ts
 const missing = await missingSourcePaths({ repoRoot, paths: ['a.ts'] });
 ```
 */
async function missingSourcePaths({
  repoRoot,
  paths,
}: {
  readonly repoRoot: string;
  readonly paths: readonly string[];
},): Promise<readonly string[]> {
  /**
   Presence of each path, checked concurrently.
   */
  const outcomes = await Promise.all(paths.map(async function sourcePresence(path: string,): Promise<string> {
    try {
      await lstat(
        join(
          repoRoot,
          path,
        ),
      );
      return '';
    }
    catch (error) {
      if (isMissingPathError(error,))
        return path;
      throw error;
    }
  },),);
  return outcomes.filter(function nonEmpty(path: string,): boolean {
    return path !== '';
  },);
}

/**
 Copies one batch of leaves with block-sharing copies and tolerates only vanished non-source files.

 @param options - Repository root, context directory, batch, and source snapshot

 @throws Error when a source file vanished or `cp` fails for another reason

 @example
 ```ts
 await copyLeafBatch({ repoRoot, contextDirectory, paths, sourceFiles });
 ```
 */
async function copyLeafBatch({
  repoRoot,
  contextDirectory,
  paths,
  sourceFiles,
}: {
  readonly repoRoot: string;
  readonly contextDirectory: string;
  readonly paths: readonly string[];
  readonly sourceFiles: ReadonlySet<string>;
},): Promise<void> {
  /**
   Paths still to copy after vanished non-source files are dropped.
   */
  let remaining = paths;
  while (remaining.length > 0) {
    try {
      await spawn(
        'cp',
        [
          '--reflink=auto',
          '--archive',
          '--parents',
          '-t',
          contextDirectory,
          '--',
          ...remaining,
        ],
        { cwd: repoRoot, },
      );
      return;
    }
    catch (error) {
      /**
       Paths whose source vanished during the copy attempt.
       */
      const missing = await missingSourcePaths({
        repoRoot,
        paths: remaining,
      },);
      if (missing.length === 0)
        throw error;
      /**
       Missing path that belongs to the repository's source snapshot.
       */
      const vanishedSource = missing.find(function isSource(path: string,): boolean {
        return sourceFiles.has(path,);
      },);
      if (vanishedSource !== undefined)
        throw vanishedSourceError(vanishedSource, error,);
      /**
       Missing paths, which are temporary files outside the source snapshot.
       */
      const missingSet = new Set(missing,);
      l.warn(`staging skipped ${String(missing.length,)} temporary file(s) that vanished during copy`,);
      remaining = remaining.filter(function keepsExisting(path: string,): boolean {
        return !missingSet.has(path,);
      },);
    }
  }
}

/**
 Copies collected leaves into the context directory in bounded `cp` batches.

 @param options - Repository root, context directory, collected leaves, and source snapshot

 @throws Error when a source file vanished or a copy fails

 @example
 ```ts
 await copyLeaves({ repoRoot, contextDirectory, paths, sourceFiles });
 ```
 */
export async function copyLeaves({
  repoRoot,
  contextDirectory,
  paths,
  sourceFiles,
}: {
  readonly repoRoot: string;
  readonly contextDirectory: string;
  readonly paths: readonly string[];
  readonly sourceFiles: ReadonlySet<string>;
},): Promise<void> {
  let offset = 0;
  while (offset < paths.length) {
    /**
     Paths in this copy batch.
     */
    const batch = paths.slice(
      offset,
      offset + COPY_BATCH_SIZE,
    );
    await copyLeafBatch({
      repoRoot,
      contextDirectory,
      paths: batch,
      sourceFiles,
    },);
    offset += COPY_BATCH_SIZE;
  }
}

//endregion Copy leaves

//region Directory metadata

/**
 Creates every collected directory before any metadata is applied.

 Creating a child changes its parent's modification time, so all directories
 must exist before any parent gets its source timestamp back.

 @param options - Context directory and collected directories

 @example
 ```ts
 await createContextDirectories({ contextDirectory, directories });
 ```
 */
async function createContextDirectories({
  contextDirectory,
  directories,
}: {
  readonly contextDirectory: string;
  readonly directories: readonly string[];
},): Promise<void> {
  let offset = 0;
  while (offset < directories.length) {
    /**
     Directory paths in this creation batch.
     */
    const batch = directories.slice(
      offset,
      offset + DIRECTORY_METADATA_BATCH_SIZE,
    );
    await Promise.all(batch.map(async function makeDirectory(relativePath: string,): Promise<void> {
      await mkdir(
        join(
          contextDirectory,
          relativePath,
        ),
        { recursive: true, },
      );
    },),);
    offset += DIRECTORY_METADATA_BATCH_SIZE;
  }
}

/**
 Copies one collected directory's mode and timestamps from the source.

 @param options - Repository root, context directory, and repository-relative directory path

 @example
 ```ts
 await preserveDirectory({ repoRoot, contextDirectory, relativePath: 'package' });
 ```
 */
async function preserveDirectory({
  repoRoot,
  contextDirectory,
  relativePath,
}: {
  readonly repoRoot: string;
  readonly contextDirectory: string;
  readonly relativePath: string;
},): Promise<void> {
  /**
   Destination directory path.
   */
  const destination = join(
    contextDirectory,
    relativePath,
  );
  try {
    /**
     Source directory metadata.
     */
    const stats = await lstat(
      join(
        repoRoot,
        relativePath,
      ),
    );
    await chmod(destination, stats.mode,);
    await utimes(destination, stats.atimeMs / 1_000, stats.mtimeMs / 1_000,);
  }
  catch (error) {
    if (!isMissingPathError(error,))
      throw error;
  }
}

/**
 Applies source metadata to every collected directory and to the context root.

 @param options - Repository root, context directory, and collected directories

 @example
 ```ts
 await preserveDirectoryMetadata({ repoRoot, contextDirectory, directories });
 ```
 */
export async function preserveDirectoryMetadata({
  repoRoot,
  contextDirectory,
  directories,
}: {
  readonly repoRoot: string;
  readonly contextDirectory: string;
  readonly directories: readonly string[];
},): Promise<void> {
  await createContextDirectories({
    contextDirectory,
    directories,
  },);
  let offset = 0;
  while (offset < directories.length) {
    /**
     Directory paths in this metadata batch.
     */
    const batch = directories.slice(
      offset,
      offset + DIRECTORY_METADATA_BATCH_SIZE,
    );
    await Promise.all(batch.map(async function setDirectoryMetadata(relativePath: string,): Promise<void> {
      await preserveDirectory({
        repoRoot,
        contextDirectory,
        relativePath,
      },);
    },),);
    offset += DIRECTORY_METADATA_BATCH_SIZE;
  }
  /**
   Source root metadata, copied to the context root by the archive rsync used to copy.
   */
  const rootStats = await lstat(repoRoot,);
  await chmod(contextDirectory, rootStats.mode,);
  await utimes(contextDirectory, rootStats.atimeMs / 1_000, rootStats.mtimeMs / 1_000,);
}

//endregion Directory metadata
