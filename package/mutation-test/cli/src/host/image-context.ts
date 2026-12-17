/**
 Stages a small build context for the runtime image.

 The checkout itself is not a usable build context while a worktree is mounted
 under `.claude`: podman's overlay over the context fails to clone the child mount
 from outside the build namespace. Copying the checkout into a folder under the
 package's gitignored scratch directory, without the ignored trees, keeps the
 context small and free of child mounts; `COPY . /baked` then takes the same files
 `runtime/containerignore` allowed from the checkout.
 */

import {
  type DisposableTempDir,
  mkdtempDisposable,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchParent, } from '../scratch-parent.ts';
import {
  copyLeaves,
  preserveDirectoryMetadata,
} from './image-context-copy.ts';
import {
  contextExcludePatterns,
  globPatternToRegExp,
  isExcludedPath,
  RUNTIME_IMAGE_CONTAINER_IGNOREFILE,
} from './image-context-excludes.ts';
import {
  collectContextTree,
  sourceFilesInRepository,
  type ContextTree,
  vanishedSourceError,
} from './image-context-tree.ts';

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
