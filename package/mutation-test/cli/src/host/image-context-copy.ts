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
 Milliseconds in one second, converting filesystem timestamps for `utimes`.
 */
const MILLISECONDS_PER_SECOND = 1_000;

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

 @param repoRoot - Repository root

 @param contextDirectory - Context directory receiving copied paths

 @param paths - Repository-relative leaf paths still to copy

 @param sourceFiles - Repository source snapshot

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
  if (paths.length === 0)
    return;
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
        ...paths,
      ],
      { cwd: repoRoot, },
    );
  }
  catch (error) {
    /**
     Paths whose source vanished during the copy attempt.
     */
    const missing = await missingSourcePaths({
      repoRoot,
      paths,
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
      throw vanishedSourceError({
        relativePath: vanishedSource,
        cause: error,
      },);
    /**
     Missing temporary paths, which are dropped from the retry.
     */
    const missingSet = new Set(missing,);
    l.warn(`staging skipped ${String(missing.length,)} temporary file(s) that vanished during copy`,);
    /**
     Paths that still existed when the missing list was built.
     */
    const remaining = paths.filter(function keepsExisting(path: string,): boolean {
      return !missingSet.has(path,);
    },);
    await copyLeafBatch({
      repoRoot,
      contextDirectory,
      paths: remaining,
      sourceFiles,
    },);
  }
}

/**
 Copies contiguous leaf batches starting at an offset.

 @param repoRoot - Repository root

 @param contextDirectory - Context directory receiving copied paths

 @param paths - All collected leaf paths

 @param sourceFiles - Repository source snapshot

 @param offset - First path index of the batch to copy

 @example
 ```ts
 await copyLeavesFrom({ repoRoot, contextDirectory, paths, sourceFiles, offset: 0 });
 ```
 */
async function copyLeavesFrom({
  repoRoot,
  contextDirectory,
  paths,
  sourceFiles,
  offset,
}: {
  readonly repoRoot: string;
  readonly contextDirectory: string;
  readonly paths: readonly string[];
  readonly sourceFiles: ReadonlySet<string>;
  readonly offset: number;
},): Promise<void> {
  if (offset >= paths.length)
    return;
  await copyLeafBatch({
    repoRoot,
    contextDirectory,
    paths: paths.slice(
      offset,
      offset + COPY_BATCH_SIZE,
    ),
    sourceFiles,
  },);
  await copyLeavesFrom({
    repoRoot,
    contextDirectory,
    paths,
    sourceFiles,
    offset: offset + COPY_BATCH_SIZE,
  },);
}

/**
 Copies collected leaves into the context directory in bounded `cp` batches.

 @param repoRoot - Repository root

 @param contextDirectory - Context directory receiving copied paths

 @param paths - Collected repository-relative leaf paths

 @param sourceFiles - Repository source snapshot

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
  await copyLeavesFrom({
    repoRoot,
    contextDirectory,
    paths,
    sourceFiles,
    offset: 0,
  },);
}

//endregion Copy leaves

//region Directory metadata

/**
 Creates contiguous directory creation batches starting at an offset.

 @param contextDirectory - Context directory receiving directories

 @param directories - Collected repository-relative directory paths

 @param offset - First directory index of the batch to create

 @example
 ```ts
 await createDirectoriesFrom({ contextDirectory, directories, offset: 0 });
 ```
 */
async function createDirectoriesFrom({
  contextDirectory,
  directories,
  offset,
}: {
  readonly contextDirectory: string;
  readonly directories: readonly string[];
  readonly offset: number;
},): Promise<void> {
  if (offset >= directories.length)
    return;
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
  await createDirectoriesFrom({
    contextDirectory,
    directories,
    offset: offset + DIRECTORY_METADATA_BATCH_SIZE,
  },);
}

/**
 Copies one collected directory's mode and timestamps from the source.

 @param repoRoot - Repository root

 @param contextDirectory - Context directory holding the directory

 @param relativePath - Repository-relative directory path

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
    await chmod(
      destination,
      stats.mode,
    );
    await utimes(
      destination,
      stats.atimeMs / MILLISECONDS_PER_SECOND,
      stats.mtimeMs / MILLISECONDS_PER_SECOND,
    );
  }
  catch (error) {
    if (!isMissingPathError(error,))
      throw error;
  }
}

/**
 Applies contiguous directory metadata batches starting at an offset.

 @param repoRoot - Repository root

 @param contextDirectory - Context directory holding the directories

 @param directories - Collected repository-relative directory paths

 @param offset - First directory index of the batch to preserve

 @example
 ```ts
 await preserveDirectoriesFrom({ repoRoot, contextDirectory, directories, offset: 0 });
 ```
 */
async function preserveDirectoriesFrom({
  repoRoot,
  contextDirectory,
  directories,
  offset,
}: {
  readonly repoRoot: string;
  readonly contextDirectory: string;
  readonly directories: readonly string[];
  readonly offset: number;
},): Promise<void> {
  if (offset >= directories.length)
    return;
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
  await preserveDirectoriesFrom({
    repoRoot,
    contextDirectory,
    directories,
    offset: offset + DIRECTORY_METADATA_BATCH_SIZE,
  },);
}

/**
 Applies source metadata to every collected directory and to the context root.

 @param repoRoot - Repository root

 @param contextDirectory - Context directory receiving the metadata

 @param directories - Collected repository-relative directory paths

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
  await createDirectoriesFrom({
    contextDirectory,
    directories,
    offset: 0,
  },);
  await preserveDirectoriesFrom({
    repoRoot,
    contextDirectory,
    directories,
    offset: 0,
  },);
  /**
   Source root metadata, applied to the context root after its contents.
   */
  const rootStats = await lstat(repoRoot,);
  await chmod(
    contextDirectory,
    rootStats.mode,
  );
  await utimes(
    contextDirectory,
    rootStats.atimeMs / MILLISECONDS_PER_SECOND,
    rootStats.mtimeMs / MILLISECONDS_PER_SECOND,
  );
}

//endregion Directory metadata
