/**
 The names one era of this repository's toolchain tool uses, and which era a folder holds.

 The tool is called `chromapm` since the owner's answer of 2026-12-14 and was called `mpm-shadow` before the rename. A tree
 announces its era with the lock file it holds: `chromapm.lock.json` names a `chromapm` tree, `toolchain.lock.json` one of the
 era before the rename. Everything else follows from that layout, so a tree of either era runs only its own program, from its
 own store, with its own `PATH` name and its own completion marker, and never the other era's.

 Imports only `node:` modules, like the rest of the bootstrap, so that it runs from source on a checkout that has no
 `node_modules` yet.

 @module
 */

import type { Stats, } from 'node:fs';
import {
  lstat,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region The program: the name a person runs and an archive member carries

/**
 The program this repository's toolchain tool is called since the rename.

 @example
 ```ts
 const entry = join(staging, PROGRAM_NAME,);
 ```
 */
export const PROGRAM_NAME = 'chromapm';

/**
 The program's name before the rename, which the archives, installs and trees of that era carry.

 @example
 ```ts
 const old = join(versionFolder, LEGACY_PROGRAM_NAME,);
 ```
 */
export const LEGACY_PROGRAM_NAME = 'mpm-shadow';

//endregion The program: the name a person runs and an archive member carries

//region The pair: the plan and the lock a folder holds

/**
 Name of the lock file, at the root of a worktree and in the machine-global toolchain folder, since the rename.

 @example
 ```ts
 const lockText = await readFile(join(root, LOCK_FILE_NAME,), 'utf8',);
 ```
 */
export const LOCK_FILE_NAME = 'chromapm.lock.json';

/**
 Name of the lock file before the rename, which a worktree made before the cutover still holds.

 @example
 ```ts
 const legacy = join(root, LEGACY_LOCK_FILE_NAME,);
 ```
 */
export const LEGACY_LOCK_FILE_NAME = 'toolchain.lock.json';

/**
 Name of the plan file, beside the lock, since the rename.

 @example
 ```ts
 const plan = join(root, layout.planFileName,);
 ```
 */
export const PLAN_FILE_NAME = 'chromapm.plan.jsonc';

/**
 Name of the plan file before the rename, which a worktree made before the cutover still holds.

 @example
 ```ts
 const plan = join(root, LEGACY_PLAN_FILE_NAME,);
 ```
 */
export const LEGACY_PLAN_FILE_NAME = 'toolchain.plan.jsonc';

/**
 The exposure link the tool maintains in a worktree, relative to the repository root, since the rename.

 @example
 ```ts
 const link = join(root, TOOLCHAIN_BIN_LINK,);
 ```
 */
export const TOOLCHAIN_BIN_LINK = '.cache/toolchain-bin/chromapm';

/**
 The same exposure link before the rename, which a worktree made before the cutover still has.

 @example
 ```ts
 const link = join(root, LEGACY_TOOLCHAIN_BIN_LINK,);
 ```
 */
export const LEGACY_TOOLCHAIN_BIN_LINK = '.cache/toolchain-bin/mpm-shadow';

/**
 One era's names: everything a tree of that era reads, writes and runs.

 @example
 ```ts
 const layout: ToolchainLayout = PRIMARY_LAYOUT;
 ```
 */
export type ToolchainLayout = {
  /**
   The program this era calls the tool (`chromapm`, or `mpm-shadow` before the rename)
   */
  readonly programName: string;
  /**
   Name of the plan file this era writes
   */
  readonly planFileName: string;
  /**
   Name of the lock file this era writes
   */
  readonly lockFileName: string;
  /**
   Name of the folder, below a toolchain root, that holds this era's installs
   */
  readonly toolDirectoryName: string;
  /**
   The exposure link this era's installer maintains in a worktree, relative to the repository root
   */
  readonly programLink: string;
  /**
   The ids a lock of this era can hold this tool's row under, which is also how its upgrade command is spelled
   */
  readonly toolIds: readonly string[];
  /**
   Marker names that make a version folder of this era a finished install
   */
  readonly readMarkers: readonly string[];
  /**
   The marker this era's installer writes last, when a version folder is finished
   */
  readonly writeMarker: string;
};

/**
 The names written since the rename: `chromapm.plan.jsonc` and `chromapm.lock.json`, installs below `<root>/chromapm/`.

 The lock is the only file a run reads, so a `chromapm.lock.json` alone is a tree of this era. Only the row id `chromapm`
 belongs to it. Its install reads `.chromapm-installed`, which its own installer writes, and `.mpm-shadow-installed`, since a
 version folder the installer of the era before the rename finished is still a finished install.

 @example
 ```ts
 const lockFile = join(root, PRIMARY_LAYOUT.lockFileName,);
 ```
 */
export const PRIMARY_LAYOUT: ToolchainLayout = {
  programName: PROGRAM_NAME,
  planFileName: PLAN_FILE_NAME,
  lockFileName: LOCK_FILE_NAME,
  toolDirectoryName: PROGRAM_NAME,
  programLink: TOOLCHAIN_BIN_LINK,
  toolIds: [PROGRAM_NAME,],
  readMarkers: [
    '.chromapm-installed',
    '.mpm-shadow-installed',
  ],
  writeMarker: '.chromapm-installed',
};

/**
 The names written before the rename: `toolchain.plan.jsonc` and `toolchain.lock.json`, installs below `<root>/mpm-shadow/`.

 A lock of that era recorded the tool's row under `mpm-shadow`, and some under the crates.io request spelling
 `cargo:monochromatic-mpm-shadow`; both are read, and its installer writes and reads only `.mpm-shadow-installed`.

 @example
 ```ts
 const lockFile = join(root, LEGACY_LAYOUT.lockFileName,);
 ```
 */
export const LEGACY_LAYOUT: ToolchainLayout = {
  programName: LEGACY_PROGRAM_NAME,
  planFileName: LEGACY_PLAN_FILE_NAME,
  lockFileName: LEGACY_LOCK_FILE_NAME,
  toolDirectoryName: LEGACY_PROGRAM_NAME,
  programLink: LEGACY_TOOLCHAIN_BIN_LINK,
  toolIds: [
    LEGACY_PROGRAM_NAME,
    'cargo:monochromatic-mpm-shadow',
  ],
  readMarkers: ['.mpm-shadow-installed',],
  writeMarker: '.mpm-shadow-installed',
};

/**
 Both eras' names, the primary one first.

 @example
 ```ts
 const found = LAYOUTS.find(function hasLock(layout,) { return existsSync(join(root, layout.lockFileName,)); },);
 ```
 */
export const LAYOUTS: readonly ToolchainLayout[] = [
  PRIMARY_LAYOUT,
  LEGACY_LAYOUT,
];

/**
 The layouts a folder holds, the primary one first: every era whose lock file is there, so a folder holding both is one the
 primary era owns and one the era before the rename still describes, and an empty list means neither lock is there.

 The plan file is not looked at: it is named from the layout the lock chose, and a folder that has the lock but not the plan
 yet is still that era's folder. A caller takes the first layout, so a folder holding both locks is read as the primary
 era's alone, and nothing of the other era's names is looked at in it.

 @param directory - Folder to look in

 @returns The layouts whose locks are there, primary first; empty when neither lock is

 @throws when a check fails for a reason other than the file being absent (a permission problem, for example)

 @example
 ```ts
 const [layout,] = await layoutsPresentIn('/repo',); // PRIMARY_LAYOUT
 ```
 */
export async function layoutsPresentIn(directory: string,): Promise<readonly ToolchainLayout[]> {
  /**
   Whether each era's lock is there, in the order the layouts are listed.
   */
  const present: readonly boolean[] = await Promise.all(LAYOUTS.map(function checkLock(layout,) {
    return pathExists(join(
      directory,
      layout.lockFileName,
    ),);
  },),);
  return LAYOUTS.filter(function heldAt(
    _layout,
    index,
  ) {
    return present[index] === true;
  },);
}

//endregion The pair: the plan and the lock a folder holds

//region The store: the version folders and what marks one finished

/**
 Name of the link, inside a store folder, that names the newest finished version.

 @example
 ```ts
 const link = join(toolDirectory, CURRENT_LINK_NAME,);
 ```
 */
export const CURRENT_LINK_NAME = 'current';

/**
 The command that moves a lock to the newest release of one tool row: the root task `toolchain:update` with the lock's own
 id appended.

 @param toolId - The id the lock holds the row under

 @returns The command, one line

 @example
 ```ts
 upgradeCommandOf('chromapm',); // 'mise run toolchain:update chromapm'
 ```
 */
export function upgradeCommandOf(toolId: string,): string {
  return `mise run toolchain:update ${toolId}`;
}

/**
 The command that moves a lock holding the primary id to the newest release.

 @example
 ```ts
 log(`upgrade that lock with: ${UPGRADE_COMMAND}`,);
 ```
 */
export const UPGRADE_COMMAND: string = upgradeCommandOf(PROGRAM_NAME,);

//endregion The store: the version folders and what marks one finished

//region Whether a path is there

/**
 Whether an error says a path does not exist.

 @param error - A caught value

 @returns True for an error whose code is `ENOENT` (nothing there) or `ENOTDIR` (a parent is not a folder)

 @example
 ```ts
 isNotFound(error,);
 ```
 */
export function isNotFound(error: unknown,): boolean {
  return Error.isError(error,) && ('code' in error)
    && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'));
}

/**
 What `stat` or `lstat` reported, in the shape this repository models a lookup that can find nothing.

 @example
 ```ts
 const found: PathStats = { found: true, stats };
 ```
 */
export type PathStats =
  | {
    /**
     Something is at the path
     */
    readonly found: true;
    /**
     The record `stat` or `lstat` gave
     */
    readonly stats: Stats;
  }
    | {
    /**
     Nothing is at the path
     */
      readonly found: false;
    };

/**
 What `stat` or `lstat` reports for a path, tagged with whether anything was there.

 One place answers "is it there, and what is it", so a check for a regular file, a link or an age reads the same way
 everywhere in the bootstrap. Only "nothing there" answers absent: a permission problem is a real failure.

 @param path - Path to inspect

 @param followLinks - True for `stat`, which follows a link to what it names; false for `lstat`, which describes the link

 @returns The record `stat` or `lstat` gave, tagged found, or the absent value when nothing is there

 @throws when the check fails for a reason other than the path being absent (for example a permission problem)

 @example
 ```ts
 const found = await statsAt({ path: '/repo/chromapm.lock.json', followLinks: true, },);
 ```
 */
export async function statsAt(
  {
    path,
    followLinks,
  }: {
    readonly path: string;
    readonly followLinks: boolean;
  },
): Promise<PathStats> {
  try {
    return {
      found: true,
      stats: followLinks ? await stat(path,) : await lstat(path,),
    };
  }
  catch (error) {
    if (isNotFound(error,))
      return { found: false, };
    throw error;
  }
}

/**
 Whether a path exists, following links.

 @param path - Path to test

 @returns True when something is there

 @throws when the check fails for a reason other than the path being absent (for example a permission problem)

 @example
 ```ts
 await pathExists('/repo/chromapm.lock.json',); // true
 ```
 */
export async function pathExists(path: string,): Promise<boolean> {
  return (await statsAt({
    path,
    followLinks: true,
  },)).found;
}

//endregion Whether a path is there
