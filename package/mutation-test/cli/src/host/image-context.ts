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
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import { scratchParent, } from '../scratch-parent.ts';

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
 Converts one `containerignore` pattern into the equivalent rsync exclude.

 A leading `**\/` only says "at any depth"; an rsync pattern without a slash
 already matches at any depth.

 @param pattern - One trimmed, non-comment pattern from `containerignore`

 @returns Rsync exclude pattern

 @example
 ```ts
 expect(rsyncExcludeFromIgnorefile('**\\/node_modules')).toBe('node_modules');
 ```
 */
export function rsyncExcludeFromIgnorefile(pattern: string,): string {
  return pattern.startsWith('**/',) ? pattern.slice('**/'.length,) : pattern;
}

/**
 Reads the context ignorefile and returns its patterns as rsync excludes.

 @param ignorefilePath - Absolute path of `containerignore`

 @returns Patterns that keep the same paths out of the staged context

 @example
 ```ts
 const excludes = await rsyncExcludes(join(repoRoot, RUNTIME_IMAGE_CONTAINER_IGNOREFILE));
 ```
 */
export async function rsyncExcludes(ignorefilePath: string,): Promise<readonly string[]> {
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
    .map(function toRsyncExclude(pattern: string,): string {
      return rsyncExcludeFromIgnorefile(pattern,);
    },);
}

//endregion Exclude patterns

//region Build context

/**
 Copies the checkout into a disposable build-context folder.

 The folder lives under `node_modules/.monochromatic/mutation-test` by default,
 so ignored dependency trees are not copied into it and a child mount below the
 checkout (such as a standing worktree under `.claude`) is never in the context.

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
    /**
     Patterns that keep ignored paths out of the staged context.
     */
    const excludes = await rsyncExcludes(
      join(
        repoRoot,
        RUNTIME_IMAGE_CONTAINER_IGNOREFILE,
      ),
    );
    await spawn(
      'rsync',
      [
        '--archive',
        '--protect-args',
        ...excludes.map(function toExcludeArgument(pattern: string,): string {
          return `--exclude=${pattern}`;
        },),
        `${repoRoot}/`,
        `${context.path}/`,
      ],
    );
  }
  catch (error) {
    await context[Symbol.asyncDispose]();
    throw error;
  }
  return context;
}

//endregion Build context
