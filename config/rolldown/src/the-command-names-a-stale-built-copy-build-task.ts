/**
 Derives the command that rebuilds a package, named by the warning a stale built command prints.

 @module
 */

import {
  access,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import { isErrnoException, } from '@monochromatic-dev/type-guard-core/ts';

/**
 Manifest file that marks the repository root whose package folders derive each build task's path.
 */
const WORKSPACE_MANIFEST_FILE = 'pnpm-workspace.yaml';

/**
 Lists a folder and every ancestor up to the filesystem root, nearest first.

 @param start - absolute folder to start from

 @returns folder paths, nearest first

 @example

```ts
 const folders = listAncestors('/repo/package/x');
 ```
 */
function listAncestors(start: string,): readonly string[] {
  /**
   Folders collected so far.
   */
  const folders: string[] = [];
  for (let current = start; ; current = dirname(current,)) {
    folders.push(current,);
    if (dirname(current,) === current)
      return folders;
  }
}

/**
 Says whether a path is there, treating an absent path as not there.

 @param path - absolute path to check

 @returns whether anything stands at the path

 @throws Error when the filesystem answers anything other than absence

 @example
 ```ts
 await isThere('/repo/pnpm-workspace.yaml');
 ```
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (isErrnoException(error,) && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 The command that rebuilds one package, derived from the workspace root above its folder.

 @param packageDir - absolute package folder

 @returns a `pants --no-pantsd export-codegen //<package folder>:build` command

 @throws Error when no folder up to the filesystem root holds the workspace manifest

 @example
 ```ts
 const command = await rebuildCommandOf({ packageDir: '/repo/package/x/cli' });
 // 'pants --no-pantsd export-codegen //package/x/cli:build'
 ```
 */
export async function rebuildCommandOf({ packageDir, }: { readonly packageDir: string; },): Promise<string> {
  /**
   Absolute package folder.
   */
  const root = resolve(packageDir,);
  /**
   Ancestor folders of the package folder, nearest first, ending at the filesystem root.
   */
  const ancestors = listAncestors(root,);
  /**
   Whether each ancestor holds the workspace manifest.
   */
  const held = await Promise.all(ancestors.map(function holdsManifest(folder,) {
    return isThere(join(
      folder,
      WORKSPACE_MANIFEST_FILE,
    ),);
  },),);
  /**
   Nearest ancestor holding the workspace manifest.
   */
  const found = ancestors.find(function isWorkspaceRoot(
    _folder,
    index,
  ) {
    return held[index] === true;
  },);
  if (found === undefined) {
    throw new Error(
      `no folder from ${packageDir} up to ${root} holds ${WORKSPACE_MANIFEST_FILE}, so a guarded command cannot name the build task that refreshes it`,
    );
  }
  /**
   Package folder's path below the workspace root.
   */
  const slashPath = relative(
    found,
    root,
  );
  /**
   Package folder's path below the workspace root, with forward slashes.
   */
  const folder = slashPath.replaceAll(
    '\\',
    '/',
  );
  return `pants --no-pantsd export-codegen //${folder}:build`;
}
