/**
 Clearing and keeping the Cargo build folders and checkout target folders of the Namespace cache volume, including the
 single-toolchain generation marker and the file-time list that clears with them.

 Imports only `node:` modules and sibling files that do, because the action runs right after checkout with the runner's
 Node and no installed dependencies.

 @module
 */

import {
  mkdir,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  readTextIfPresent,
  say,
} from './github-actions-step-support.ts';
import {
  clearFileTimes,
  errorCodeOf,
  readFileTimes,
} from './namespace-machine-setup-file-times-list.ts';

//region What the build cache keeps

/**
 Checkout-relative folders the cache volume keeps between jobs: the package target folder of the IDE, whose runtime task
 writes the language runtime beside its Cargo build folder and whose test and window commands therefore keep
 `CARGO_BUILD_BUILD_DIR` there instead of in the cached Cargo build folder.
 */
export const WORKSPACE_CACHE_FOLDERS: readonly string[] = [
  'package/ide/app/target',
];

/**
 The cache folder whose contents are one toolchain generation's Cargo build artifacts.
 */
export const BUILD_FOLDER = '.cargo/build';

/**
 File inside the build folder that records the Rust toolchain its contents were built with.
 */
export const TOOLCHAIN_MARKER = '.namespace-toolchain';

//endregion

//region Reading and clearing the build folders

/**
 Reads a folder's entries, answering none when the folder does not exist yet.

 @param folder - Folder to list

 @returns Entry names, or an empty list when absent

 @throws When listing fails for a reason other than absence

 @example
 ```ts
 const entries = await entriesIfPresent('/home/runner/.cargo/build');
 ```
 */
async function entriesIfPresent(folder: string,): Promise<readonly string[]> {
  try {
    return await readdir(folder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') return [];
    throw error;
  }
}

/**
 Whether the build folder holds anything beside its toolchain marker.

 @param home - The runner's home folder

 @returns Whether a build generation is present

 @example
 ```ts
 await buildFolderHasBuilds({ home: '/home/runner', });
 ```
 */
export async function buildFolderHasBuilds({ home, }: { readonly home: string; },): Promise<boolean> {
  /**
   The build folder root that the bind mount keeps between jobs.
   */
  const buildRoot = join(
    home,
    BUILD_FOLDER,
  );
  /**
   Its entries, or none when the folder does not exist yet.
   */
  const entries = await entriesIfPresent(buildRoot,);
  return entries.some(function isBuild(entry: string,): boolean {
    return entry !== TOOLCHAIN_MARKER;
  },);
}

/**
 Empties the checkout-relative target folders the cache volume keeps.

 @param cwd - The checkout the step runs in

 @example
 ```ts
 await clearWorkspaceCacheFolders(process.cwd());
 ```
 */
export async function clearWorkspaceCacheFolders({ cwd, }: { readonly cwd: string; },): Promise<void> {
  await Promise.all(WORKSPACE_CACHE_FOLDERS.map(async function removeWorkspaceEntry(folder: string,) {
    /**
     Folder inside the checkout whose task target files belong to the cleared builds.
     */
    const workspaceFolder = join(
      cwd,
      folder,
    );
    /**
     Entries of that folder, or none when it does not exist yet.
     */
    const workspaceEntries = await entriesIfPresent(workspaceFolder,);
    await Promise.all(workspaceEntries.map(async function removeWorkspaceEntryOne(entry: string,) {
      await rm(
        join(
          workspaceFolder,
          entry,
        ),
        {
          recursive: true,
          force: true,
        },
      );
    },),);
  },),);
}

/**
 Empties the Cargo build folder while keeping its toolchain marker.

 @param home - The runner's home folder

 @example
 ```ts
 await clearBuildFolder({ home: '/home/runner', });
 ```
 */
export async function clearBuildFolder({ home, }: { readonly home: string; },): Promise<void> {
  /**
   The build folder root that the bind mount keeps between jobs.
   */
  const buildRoot = join(
    home,
    BUILD_FOLDER,
  );
  /**
   Its entries, or none when the folder does not exist yet.
   */
  const entries = await entriesIfPresent(buildRoot,);
  await Promise.all(entries.map(async function remove(entry: string,) {
    if (entry === TOOLCHAIN_MARKER) return;
    await rm(
      join(
        buildRoot,
        entry,
      ),
      {
        recursive: true,
        force: true,
      },
    );
  },),);
}

/**
 Keeps only the Cargo build cache of the locked Rust toolchain: when the marker in the build folder names another
 toolchain, every entry of the build folder is removed before the marker is written. The toolchain moves nearly every
 day, so older generations would only fill the volume.

 @param home - The runner's home folder

 @param toolchain - The Rust toolchain `chromapm.lock.json` records

 @param cwd - The checkout the step runs in

 @example
 ```ts
 await keepOneToolchainGeneration({ home, toolchain: 'nightly-2026-12-26', cwd: process.cwd(), });
 ```
 */
export async function keepOneToolchainGeneration({
  home,
  toolchain,
  cwd,
}: {
  readonly home: string;
  readonly toolchain: string;
  readonly cwd: string;
},): Promise<void> {
  /**
   The build folder root that the bind mount keeps between jobs.
   */
  const buildRoot = join(
    home,
    BUILD_FOLDER,
  );
  await mkdir(
    buildRoot,
    { recursive: true, },
  );
  /**
   File that records which toolchain the build cache belongs to.
   */
  const markerPath = join(
    buildRoot,
    TOOLCHAIN_MARKER,
  );
  /**
   What the marker holds, or the empty string when it is absent.
   */
  const recorded = (await readTextIfPresent(markerPath,)).trim();
  if (recorded === toolchain) {
    say(`namespace-machine-setup: kept the Cargo build cache of the locked toolchain ${toolchain}`,);
    return;
  }
  /**
   Everything currently in the build folder, old hash folders and the old marker included.
   */
  const entries = await entriesIfPresent(buildRoot,);
  await Promise.all(entries.map(async function remove(entry: string,) {
    await rm(
      join(
        buildRoot,
        entry,
      ),
      {
        recursive: true,
        force: true,
      },
    );
  },),);
  await clearWorkspaceCacheFolders({ cwd, },);
  await clearFileTimes({ home, },);
  await writeFile(
    markerPath,
    `${toolchain}\n`,
    'utf8',
  );
  say(`namespace-machine-setup: removed the Cargo build cache of ${recorded === '' ? 'an unknown toolchain' : `toolchain ${recorded}`} and will keep only ${toolchain}`,);
}

/**
 Empties the cache when a build generation sits beside a missing or broken file-time list, as an empty volume would have
 nothing there to trust.

 @param home - The runner's home folder

 @param cwd - The checkout the step runs in

 @returns Whether it cleared the cache

 @example
 ```ts
 await clearCacheWithoutList({ home: '/home/runner', cwd: process.cwd(), });
 ```
 */
export async function clearCacheWithoutList({
  home,
  cwd,
}: {
  readonly home: string;
  readonly cwd: string;
},): Promise<boolean> {
  /**
   The file-time list after the toolchain generation check.
   */
  const times = await readFileTimes({ home, },);
  if (times.kind === 'ok') return false;
  if (!(await buildFolderHasBuilds({ home, },))) return false;
  await clearBuildFolder({ home, },);
  await clearWorkspaceCacheFolders({ cwd, },);
  await clearFileTimes({ home, },);
  say(`namespace-machine-setup: the cache volume held builds with a ${times.kind} file-time list, so it removed them and counts the cache as empty`,);
  return true;
}

//endregion
