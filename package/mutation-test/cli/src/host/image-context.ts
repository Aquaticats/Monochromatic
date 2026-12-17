/**
 Stages a small build context for the runtime image.

 The checkout itself is not a usable build context while a worktree is mounted
 under `.claude`: podman's overlay over the context fails to clone the child mount
 from outside the build namespace. Copying the checkout into a folder under the
 package's gitignored scratch directory, without the ignored trees, keeps the
 context small and free of child mounts; `COPY . /baked` then takes the same files
 `runtime/containerignore` allowed from the checkout.
 */

import type { Dirent, } from 'node:fs';
import {
  type DisposableTempDir,
  chmod,
  lstat,
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  utimes,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { scratchParent, } from '../scratch-parent.ts';

/**
 Module logger for context staging.
 */
const l = tagged({ tag: 'mutation-test', },);

//region Recipe paths

/**
 Containerfile path relative to the repository root.
 */
export const RUNTIME_IMAGE_CONTAINERFILE = 'package/mutation-test/cli/runtime/Containerfile';

/**
 Build-context ignore file path relative to the repository root.
 */
export const RUNTIME_IMAGE_CONTAINER_IGNOREFILE = 'package/mutation-test/cli/runtime/containerignore';

//endregion Recipe paths

//region Exclude patterns

/**
 Paths copied in one `cp` invocation, keeping its argument list well below the kernel limit.
 */
const COPY_BATCH_SIZE = 4_000;

/**
 Number of directories whose metadata is applied concurrently.
 */
const DIRECTORY_METADATA_BATCH_SIZE = 64;

/**
 Reads the context ignorefile and returns its patterns as basename globs.

 Every pattern in the file names a basename at any depth, so a leading `**\/`
 adds no condition to the match.

 @param ignorefilePath - Absolute path of `containerignore`

 @returns Patterns that keep the same paths out of the staged context

 @example
 ```ts
 const excludes = await contextExcludePatterns(join(repoRoot, RUNTIME_IMAGE_CONTAINER_IGNOREFILE));
 ```
 */
export async function contextExcludePatterns(ignorefilePath: string,): Promise<readonly string[]> {
  /**
   Text of the ignorefile.
   */
  const text = await readFile(
    ignorefilePath,
    'utf8',
  );
  return text.split('\n',)
    .map(function trimLine(line: string,): string {
      return line.trim();
    },)
    .filter(function isPatternLine(line: string,): boolean {
      return (line.length > 0) && (!line.startsWith('#',));
    },)
    .map(function toBasenamePattern(pattern: string,): string {
      return pattern.startsWith('**/',) ? pattern.slice('**/'.length,) : pattern;
    },);
}

/**
 Compiles one basename glob to a regular expression.

 @param pattern - Pattern where `*` matches any run of characters

 @returns Anchored regular expression for the pattern

 @example
 ```ts
 expect(globPatternToRegExp('*.local.*').test('a.local.md')).toBe(true);
 ```
 */
function globPatternToRegExp(pattern: string,): RegExp {
  /**
   Pattern pieces escaped for use inside a regular expression.
   */
  const escaped = pattern.split('*',)
    .map(function escapePart(part: string,): string {
      return part.replace(
        /[.+?^${}()|[\]\\]/g,
        '\\$&',
      );
    },)
    .join('.*',);
  return new RegExp(`^${escaped}$`,);
}

/**
 Reports whether a name matches any compiled exclude pattern.

 @param name - Basename or path segment

 @param patterns - Compiled exclude patterns

 @returns True when the name is excluded

 @example
 ```ts
 expect(matchesAnyPattern('node_modules', [globPatternToRegExp('node_modules')])).toBe(true);
 ```
 */
function matchesAnyPattern(name: string, patterns: readonly RegExp[],): boolean {
  for (const pattern of patterns) {
    if (pattern.test(name,))
      return true;
  }
  return false;
}

/**
 Reports whether any segment of a repository-relative path is excluded.

 @param relativePath - Path relative to the repository root

 @param patterns - Compiled exclude patterns

 @returns True when the path sits under an excluded name

 @example
 ```ts
 expect(isExcludedPath('package/a/dist/x.js', [globPatternToRegExp('dist')])).toBe(true);
 ```
 */
function isExcludedPath(relativePath: string, patterns: readonly RegExp[],): boolean {
  for (const segment of relativePath.split('/',)) {
    if (matchesAnyPattern(segment, patterns,))
      return true;
  }
  return false;
}

//endregion Exclude patterns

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
async function sourceFilesInRepository(repoRoot: string,): Promise<ReadonlySet<string>> {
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
type ContextTree = {
  readonly leaves: string[];
  readonly directories: string[];
};

/**
 Reads the errno code of a caught value.

 @param error - Caught value

 @returns Its `code` when it carries a string one, otherwise nothing

 @example
 ```ts
 expect(errorCodeOf({ code: 'ENOENT' })).toBe('ENOENT');
 ```
 */
function errorCodeOf(error: unknown,): string | undefined {
  if ((typeof error !== 'object') || (error === null) || (!('code' in error)))
    return '';
  return typeof error.code === 'string' ? error.code : '';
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
function isMissingPathError(error: unknown,): boolean {
  return errorCodeOf(error,) === 'ENOENT';
}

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
function firstSourceUnder(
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
 Builds the error for a repository source file that vanished during staging.

 @param relativePath - Source path that vanished

 @param cause - Copy or read failure that showed it gone

 @returns Error naming the vanished source file

 @example
 ```ts
 throw vanishedSourceError('src/a.ts', error);
 ```
 */
function vanishedSourceError(relativePath: string, cause: unknown,): Error {
  return new Error(
    `source file ${relativePath} vanished while staging the image build context`,
    { cause, },
  );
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
async function collectContextTree(options: {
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

//region Copy leaves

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
async function copyLeaves({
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
 Creates a collected directory and copies its mode and timestamps from the source.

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
  await mkdir(
    destination,
    { recursive: true, },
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
 Applies source metadata to every collected directory and to the context root.

 @param options - Repository root, context directory, and collected directories

 @example
 ```ts
 await preserveDirectoryMetadata({ repoRoot, contextDirectory, directories });
 ```
 */
async function preserveDirectoryMetadata({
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

//region Build context

/**
 Stages the checkout into an existing context directory.

 @param repoRoot - Repository root whose files are staged

 @param contextDirectory - Existing directory that receives the staged files

 @param beforeCopy - Optional callback run after the tree is collected and before files are copied, for tests

 @throws Error when a repository source file vanishes during staging

 @example
 ```ts
 await stageRuntimeImageContext({ repoRoot, contextDirectory });
 ```
 */
export async function stageRuntimeImageContext({
  repoRoot,
  contextDirectory,
  beforeCopy,
}: {
  readonly repoRoot: string;
  readonly contextDirectory: string;
  readonly beforeCopy?: () => Promise<void>;
},): Promise<void> {
  /**
   Ignore patterns read from the file once for the whole walk.
   */
  const patternNames = await contextExcludePatterns(
    join(
      repoRoot,
      RUNTIME_IMAGE_CONTAINER_IGNOREFILE,
    ),
  );
  /**
   Ignore patterns compiled once for the whole walk.
   */
  const excludePatterns = patternNames.map(function compilePattern(pattern: string,): RegExp {
    return globPatternToRegExp(pattern,);
  },);
  /**
   Repository source files present when staging began.
   */
  const sourceFiles = await sourceFilesInRepository(repoRoot,);
  /**
   Leaves and directories collected from the checkout.
   */
  const tree: ContextTree = {
    leaves: [],
    directories: [],
  };
  await collectContextTree({
    repoRoot,
    relativeDirectory: '',
    excludePatterns,
    sourceFiles,
    tree,
  },);
  if (beforeCopy !== undefined)
    await beforeCopy();
  /**
   Leaf paths, for checking that every source file made it into the context.
   */
  const leafSet = new Set(tree.leaves,);
  for (const sourcePath of sourceFiles) {
    if (isExcludedPath(sourcePath, excludePatterns,))
      continue;
    if (!leafSet.has(sourcePath,))
      throw vanishedSourceError(sourcePath, new Error('source path was not seen by the context walk',),);
  }
  await copyLeaves({
    repoRoot,
    contextDirectory,
    paths: tree.leaves,
    sourceFiles,
  },);
  await preserveDirectoryMetadata({
    repoRoot,
    contextDirectory,
    directories: tree.directories,
  },);
}

/**
 Copies the checkout into a disposable build-context folder.

 The folder lives under `node_modules/.monochromatic/mutation-test` by default,
 so ignored dependency trees are not copied into it and a child mount below the
 checkout (such as a standing worktree under `.claude`) is never in the context.
 Copies that share blocks with the checkout use `cp --reflink=auto`; where the
 destination cannot share blocks, `cp` falls back to a normal copy.

 @param repoRoot - Repository root whose files are staged

 @param parentDirectory - Parent folder for the context; defaults to the package scratch folder

 @returns Disposable staged directory used as `podman build`'s final argument

 @example
 ```ts
 await using context = await createRuntimeImageContext({ repoRoot });
 const args = runtimeImageBuildArguments({ contextDirectory: context.path, baseImage, reference });
 ```
 */
export async function createRuntimeImageContext({
  repoRoot,
  parentDirectory,
}: {
  readonly repoRoot: string;
  readonly parentDirectory?: string;
},): Promise<DisposableTempDir> {
  /**
   Parent directory that holds the new context folder.
   */
  const parent = parentDirectory ?? await scratchParent();
  /**
   New disposable context directory.
   */
  const context = await mkdtempDisposable(
    join(
      parent,
      'runtime-image-context-',
    ),
  );
  try {
    await stageRuntimeImageContext({
      repoRoot,
      contextDirectory: context.path,
    },);
  }
  catch (error) {
    await context[Symbol.asyncDispose]();
    throw error;
  }
  return context;
}

//endregion Build context
