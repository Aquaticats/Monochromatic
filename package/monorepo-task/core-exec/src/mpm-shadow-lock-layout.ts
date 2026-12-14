/**
 The names the repository's own toolchain tool goes by, and the plan-and-lock pair a folder holds.

 The tool was called `mpm-shadow` and is called `chromapm` since the owner's answer of 2026-12-14
 (`doc/handover/cli-git-rust-implementation.md`). Every name both spellings use lives here, so a tree, an install and an
 archive written before the rename keep working: the primary name is used whenever it is present, and the old one is read
 as a fallback.

 A plan and a lock are chosen as a unit. The lock is what shows a folder's layout, because the entry reads only the lock
 (`mpm-shadow-lock-logic.ts`), and the plan name is then taken from that same layout: a folder holding only
 `chromapm.lock.json` is a `chromapm` folder, and its plan is `chromapm.plan.jsonc` whether or not that file is there yet.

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
 The program's name before the rename, which the archives and the installs of that era carry.

 @example
 ```ts
 const old = join(versionFolder, LEGACY_PROGRAM_NAME,);
 ```
 */
export const LEGACY_PROGRAM_NAME = 'mpm-shadow';

/**
 Every name the program answers to, the primary one first: a folder, an archive and a `PATH` are searched in this order,
 and a version banner beginning with any of them is that program's own.

 @example
 ```ts
 const found = await findProgramUnder({ directory, depth, },);
 ```
 */
export const PROGRAM_NAMES: readonly string[] = [
  PROGRAM_NAME,
  LEGACY_PROGRAM_NAME,
];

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
 const legacy = join(root, LEGACY_PLAN_FILE_NAME,);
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
 One era's names: the program, the plan and the lock that belong together, and the store folder its installs go in.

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
};

/**
 The names written since the rename: `chromapm.plan.jsonc` and `chromapm.lock.json`, installs below `<root>/chromapm/`.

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
};

/**
 The names written before the rename: `toolchain.plan.jsonc` and `toolchain.lock.json`, installs below `<root>/mpm-shadow/`.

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
 Both exposure links, relative to the repository root, the primary one first: either names a copy this repository installed.

 @example
 ```ts
 const links = EXPOSURE_LINKS.map(function at(rootPath,) { return join(rootPath, relativeLink,); },);
 ```
 */
export const EXPOSURE_LINKS: readonly string[] = LAYOUTS.map(function linkOf(layout,) {
  return layout.programLink;
},);

/**
 The layouts a folder holds, the primary one first: every era whose lock file is there, so a folder holding both is one the
 primary era owns and one the era before the rename still describes, and an empty list means neither lock is there.

 The plan file is not looked at: it is named from the layout the lock chose, and a folder that has the lock but not the
 plan yet is still that era's folder.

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

//region The lock's tool row: which ids name this tool

/**
 The lock's id for this tool since the rename.

 @example
 ```ts
 const row = lock.tools[TOOL_ID];
 ```
 */
export const TOOL_ID: string = PROGRAM_NAME;

/**
 The lock's id for this tool before the rename.

 @example
 ```ts
 const row = lock.tools[LEGACY_TOOL_ID];
 ```
 */
export const LEGACY_TOOL_ID: string = LEGACY_PROGRAM_NAME;

/**
 The lock's other id for this tool before the rename: the crates.io request spelling some locks recorded it under.

 @example
 ```ts
 const row = lock.tools[CARGO_TOOL_ID];
 ```
 */
export const CARGO_TOOL_ID = 'cargo:monochromatic-mpm-shadow';

/**
 Every id a lock can hold this tool's row under, the primary one first.

 @example
 ```ts
 const row = TOOL_IDS.map(function idOf(toolId,) { return lock.tools[toolId]; },);
 ```
 */
export const TOOL_IDS: readonly string[] = [
  TOOL_ID,
  LEGACY_TOOL_ID,
  CARGO_TOOL_ID,
];

//endregion The lock's tool row: which ids name this tool

//region The store: the version folders and what marks one finished

/**
 Name of the folder, below a toolchain root, that holds this tool's installs since the rename.

 @example
 ```ts
 const toolDirectory = join(toolchainRoot, TOOL_DIRECTORY_NAME,);
 ```
 */
export const TOOL_DIRECTORY_NAME: string = PROGRAM_NAME;

/**
 Name of the folder, below a toolchain root, that holds the installs of the era before the rename.

 @example
 ```ts
 const old = join(toolchainRoot, LEGACY_TOOL_DIRECTORY_NAME,);
 ```
 */
export const LEGACY_TOOL_DIRECTORY_NAME: string = LEGACY_PROGRAM_NAME;

/**
 Both store folder names, the primary one first: a copy can sit in either, and the newest one runs wherever it is.

 @example
 ```ts
 const folders = TOOL_DIRECTORY_NAMES.map(function underRoot(name,) { return join(toolchainRoot, name,); },);
 ```
 */
export const TOOL_DIRECTORY_NAMES: readonly string[] = [
  TOOL_DIRECTORY_NAME,
  LEGACY_TOOL_DIRECTORY_NAME,
];

/**
 File whose presence shows that an install of a version finished, since the rename; an installer writes it last, and its
 content is the program's name, the version and a line break.

 @example
 ```ts
 await writeFile(join(staging, COMPLETE_MARKER,), `${PROGRAM_NAME} ${version}\n`,);
 ```
 */
export const COMPLETE_MARKER = '.chromapm-installed';

/**
 Name of the same marker before the rename.

 @example
 ```ts
 const legacy = join(versionFolder, LEGACY_COMPLETE_MARKER,);
 ```
 */
export const LEGACY_COMPLETE_MARKER = '.mpm-shadow-installed';

/**
 Both marker names: an install of either era counts as finished when either is a regular file.

 An install writes both, so that an installer which kept the old constant still reads the folder as finished; the legacy
 name goes away once no install written before the rename remains.

 @example
 ```ts
 const marked = COMPLETE_MARKERS.some(function isThere(name,) { return existsSync(join(folder, name,)); },);
 ```
 */
export const COMPLETE_MARKERS: readonly string[] = [
  COMPLETE_MARKER,
  LEGACY_COMPLETE_MARKER,
];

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
export const UPGRADE_COMMAND: string = upgradeCommandOf(TOOL_ID,);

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
