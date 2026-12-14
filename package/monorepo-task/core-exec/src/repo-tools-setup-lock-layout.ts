/**
 Which lock file of this repository's toolchain the tools step reads, and which of them the tool it was asked for comes from.

 The toolchain is called `chromapm` since the owner's answer of 2026-12-14 and was called `mpm-shadow` before the rename, and
 a checkout announces its era with the lock file it holds: `chromapm.lock.json` names a `chromapm` checkout, and
 `toolchain.lock.json` one of the era before the rename. The rows of the other tools (`cargo:monochromatic-lint`, `caddy`,
 `npm:pagefind`) keep their names in both, so any tool but the toolchain tool itself reads whichever file the checkout has,
 the newer one when it holds both. The toolchain tool reads its own era's file and nothing else: a request for `chromapm`
 never installs the archive an older lock records, and a request for `mpm-shadow` never installs the newer one, because the
 two programs are not interchangeable and a person reading a failed step must not be told to look in a file that is absent.

 Imports only `node:` modules and sibling files that do, because the action runs on a runner with no dependencies installed.

 @module
 */

import {
  pathFacts,
  readJsonFile,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

//region One era's names

/**
 The lock file, the tool it records and the task that moves it, as one era of this repository spells them.
 */
export type LockLayout = {
  /**
   Name of the lock file, at the root of a checkout
   */
  readonly lockFileName: string;
  /**
   The toolchain tool's name in the `tools` input and in that lock's row of it
   */
  readonly toolName: string;
  /**
   Task that re-resolves the versions in that file
   */
  readonly upgradeCommand: string;
};

/**
 The names written since the rename: the lock `chromapm.lock.json`, whose toolchain row is `chromapm`.
 */
export const CURRENT_LAYOUT: LockLayout = {
  lockFileName: 'chromapm.lock.json',
  toolName: 'chromapm',
  upgradeCommand: 'mise run chromapm:update',
};

/**
 The names of the era before the rename: the lock `toolchain.lock.json`, whose toolchain row is `mpm-shadow`.
 */
export const LEGACY_LAYOUT: LockLayout = {
  lockFileName: 'toolchain.lock.json',
  toolName: 'mpm-shadow',
  upgradeCommand: 'mise run toolchain:update',
};

/**
 Every era, newest first, which is also the order a checkout holding both files is read in.
 */
export const LAYOUTS: readonly LockLayout[] = [
  CURRENT_LAYOUT,
  LEGACY_LAYOUT,
];

/**
 What {@link layoutOfTool} answers for a tool that is not the toolchain tool, which both eras spell the same way.

 @example
 ```ts
 if (layout === NO_TOOL_ERA) return newest;
 ```
 */
export const NO_TOOL_ERA: unique symbol = Symbol('repo-tools-setup/no-era-records-this-tool',);

/**
 The era one `tools` input name belongs to, and {@link NO_TOOL_ERA} for a tool both eras spell the same way.

 @param tool - Name from the `tools` input

 @returns The era whose lock records that tool under its own name, or {@link NO_TOOL_ERA} for every other tool

 @example
 ```ts
 const layout = layoutOfTool('chromapm',); // CURRENT_LAYOUT
 ```
 */
export function layoutOfTool(tool: string,): LockLayout | typeof NO_TOOL_ERA {
  return LAYOUTS.find(function namesTool(layout: LockLayout,): boolean {
    return layout.toolName === tool;
  },) ?? NO_TOOL_ERA;
}

//endregion One era's names

//region Reading the checkout's lock

/**
 A lock the step read, with the era it came from.
 */
export type LockFile = {
  /**
   The era whose file this is, which names the file in every message and gives the task that moves it
   */
  readonly layout: LockLayout;
  /**
   The parsed lock
   */
  readonly lock: unknown;
};

/**
 What one era's file lookup answered.
 */
type LayoutCheck = {
  /**
   The era whose file was looked for
   */
  readonly layout: LockLayout;
  /**
   Whether a regular file of that name is there
   */
  readonly present: boolean;
};

/**
 The eras whose lock file the checkout holds, newest first.

 @returns One entry per lock file that exists, empty when the checkout holds neither

 @throws when a check fails for a reason other than the file being absent (a path that is not a folder, for example)

 @example
 ```ts
 const present = await presentLayouts(); // [CURRENT_LAYOUT, LEGACY_LAYOUT]
 ```
 */
async function presentLayouts(): Promise<readonly LockLayout[]> {
  /**
   What each era's file lookup answered.
   */
  const answers = await Promise.all(LAYOUTS.map(async function look(layout: LockLayout,): Promise<LayoutCheck> {
    return {
      layout,
      present: (await pathFacts(layout.lockFileName,)).isFile,
    };
  },),);
  return answers.filter(function holdsLock(answer: LayoutCheck,): boolean {
    return answer.present;
  },)
    .map(function layoutOf(answer: LayoutCheck,): LockLayout {
      return answer.layout;
    },);
}

/**
 Ends the step for a checkout that holds neither era's lock file.
 */
function noLockFile(): never {
  // `readJsonFile` ends a step with `jq`'s status for a file it cannot open, and this is the same failure with both names
  // a reader needs, since a checkout of the era before the rename looks for the other file.
  sayOnStandardError(
    `::error::repo-tools-setup: the checkout at ${process.cwd()} holds neither ${CURRENT_LAYOUT.lockFileName} nor ${LEGACY_LAYOUT.lockFileName}, so no tool has a row to install from. Run the step from the repository root after the checkout step, and restore the lock file with git.`,
  );
  throw new StepExitError(2,);
}

/**
 The word that tells the two programs apart, for the message that says which one an archive holds.

 @param layout - One era

 @returns `newer` for the era since the rename, `older` for the one before it

 @example
 ```ts
 eraWordOf(LEGACY_LAYOUT,); // 'older'
 ```
 */
function eraWordOf(layout: LockLayout,): string {
  return layout === LEGACY_LAYOUT ? 'older' : 'newer';
}

/**
 Ends the step when the tool asked for belongs to an era whose lock this checkout does not hold.
 */
function otherEraFile(
  {
    bound,
    found,
  }: {
    readonly bound: LockLayout;
    readonly found: LockLayout;
  },
): never {
  sayOnStandardError(
    `::error::repo-tools-setup: this checkout has ${found.lockFileName} and no ${bound.lockFileName}, and the archive that lock records is ${found.toolName}, so a request for '${bound.toolName}' here would install the ${eraWordOf(found,)} program under the ${eraWordOf(bound,)} name. Ask this step for '${found.toolName}' on this checkout, or run it in one whose ${bound.lockFileName} records the ${bound.toolName} archive.`,
  );
  throw new StepExitError(1,);
}

/**
 Reads the lock the requested tool's era holds, or the newer one when the tool belongs to no era, once per file.

 @param cache - Holds each file's lock under its name once read, so a step that installs nothing opens none

 @param tool - Name from the `tools` input, which decides the file a toolchain tool reads

 @returns The parsed lock and the era it came from

 @throws {@link StepExitError} With status 2 when the checkout holds neither lock file, 5 when the file is not JSON, and 1
   when the tool asked for belongs to the era whose file this checkout does not hold

 @example
 ```ts
 const { layout, lock, } = await readLockFile({ cache: new Map(), tool: 'chromapm', },);
 ```
 */
export async function readLockFile(
  {
    cache,
    tool,
  }: {
    readonly cache: Map<string, LockFile>;
    readonly tool: string;
  },
): Promise<LockFile> {
  /**
   The eras whose lock file this checkout holds, newest first.
   */
  const present = await presentLayouts();
  /**
   The newest of them, which every tool that belongs to no era reads.
   */
  const [newest,] = present;
  if (newest === undefined)
    noLockFile();
  /**
   The era the tool asked for belongs to, if it is a toolchain tool at all.
   */
  const bound = layoutOfTool(tool,);
  /**
   The file this tool reads: its own era's, or the newest one for every other tool.
   */
  const layout = bound === NO_TOOL_ERA ? newest : bound;
  if (!present.includes(layout,))
    otherEraFile({
      bound: layout,
      found: newest,
    },);
  /**
   The lock this file was read as, when an earlier tool of the same run needed it.
   */
  const held = cache.get(layout.lockFileName,);
  if (held !== undefined)
    return held;
  /**
   The parsed file.
   */
  const lockFile: LockFile = {
    layout,
    lock: await readJsonFile(layout.lockFileName,),
  };
  cache.set(
    layout.lockFileName,
    lockFile,
  );
  return lockFile;
}

//endregion Reading the checkout's lock
