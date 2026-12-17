/**
 Stages a small build context for the dev VM image and builds it with rootful podman.

 The Containerfile copies only `package/config/dotfiles/odytty/`, `kdeglobals` and
 `xdg-terminals.list`. Building from the monorepo root fails while a worktree is mounted
 under `.claude`, because podman's overlay over the context cannot clone a mount from
 outside its build namespace. A disposable folder under the checkout's ignored
 `node_modules/.monochromatic` holds those paths and nothing else.
 */

import {
  type DisposableTempDir,
  cp,
  mkdir,
  mkdtempDisposable,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { imageBuildArguments, } from './container-arguments.ts';
import { DEV_VM_IMAGE_TAG, } from './dev-vm.ts';
import { execStreaming, } from './exec.ts';

/**
 Paths the Containerfile copies, relative to the repository root.
 */
const STAGED_DOTFILE_PATHS: readonly string[] = [
  'package/config/dotfiles/odytty',
  'package/config/dotfiles/kdeglobals',
  'package/config/dotfiles/xdg-terminals.list',
];

/**
 Copies only the dotfiles the dev VM Containerfile copies into a disposable build context.

 @param repoRoot - Monorepo root holding the dotfiles

 @param parentDirectory - Parent folder for the context; defaults to the checkout's ignored scratch folder

 @returns Disposable staged directory used as `podman build`'s final argument

 @example
 ```ts
 await using context = await createDevVmImageContext({ repoRoot });
 ```
 */
export async function createDevVmImageContext({
  repoRoot,
  parentDirectory,
}: {
  readonly repoRoot: string;
  readonly parentDirectory?: string;
},): Promise<DisposableTempDir> {
  /**
   Parent folder that holds the context directory.
   */
  const parent = parentDirectory ?? join(
    repoRoot,
    'node_modules',
    '.monochromatic',
    'vm-builder-image',
  );
  await mkdir(
    parent,
    { recursive: true, },
  );
  /**
   New disposable context directory.
   */
  const context = await mkdtempDisposable(
    join(
      parent,
      'vm-builder-image-',
    ),
  );
  try {
    /**
     Folder that holds the copied dotfile paths in their Containerfile layout.
     */
    const dotfilesDestination = join(
      context.path,
      'package',
      'config',
      'dotfiles',
    );
    await mkdir(
      dotfilesDestination,
      { recursive: true, },
    );
    await Promise.all(STAGED_DOTFILE_PATHS.map(async function copyStagedPath(relativePath: string,): Promise<void> {
      await cp(
        join(
          repoRoot,
          relativePath,
        ),
        join(
          context.path,
          relativePath,
        ),
        { recursive: true, },
      );
    },),);
  }
  catch (error) {
    await context[Symbol.asyncDispose]();
    throw error;
  }
  return context;
}

/**
 Arguments after `sudo` for the dev VM image build from a staged context.

 @param packageDirectory - Package directory holding the Containerfile

 @param contextDirectory - Staged context holding the dotfiles the Containerfile copies

 @returns `podman build` arguments with the staged context last

 @example
 ```ts
 const args = devVmImageBuildArguments({ packageDirectory: '/p', contextDirectory: '/context' });
 ```
 */
export function devVmImageBuildArguments({
  packageDirectory,
  contextDirectory,
}: {
  readonly packageDirectory: string;
  readonly contextDirectory: string;
},): readonly string[] {
  return imageBuildArguments({
    imageTag: DEV_VM_IMAGE_TAG,
    containerfile: join(
      packageDirectory,
      'Containerfile',
    ),
    ignorefile: join(
      packageDirectory,
      '.containerignore',
    ),
    contextDirectory,
  },);
}

/**
 Builds the dev VM image from a staged context with rootful podman.

 @param packageDirectory - Package directory holding the Containerfile

 @param repoRoot - Monorepo root holding the dotfiles to stage

 @throws Error when the rootful podman build fails

 @example
 ```ts
 await buildDevVmImage({ packageDirectory: PACKAGE_DIR, repoRoot: MONOREPO_ROOT });
 ```
 */
export async function buildDevVmImage({
  packageDirectory,
  repoRoot,
}: {
  readonly packageDirectory: string;
  readonly repoRoot: string;
},): Promise<void> {
  console.log('[vm-builder] building container image (rootful)...',);
  /**
   Disposable context holding only the dotfile paths the Containerfile copies.
   */
  await using context = await createDevVmImageContext({ repoRoot, },);
  await execStreaming({
    cmd: 'sudo',
    args: [
      '--non-interactive',
      ...devVmImageBuildArguments({
        packageDirectory,
        contextDirectory: context.path,
      },),
    ],
  },);
}
