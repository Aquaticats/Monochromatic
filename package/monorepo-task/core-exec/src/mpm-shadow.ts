#!/usr/bin/env node

/**
 Runs the tree's own toolchain program at least at the version the tree's lock names, whatever copy the machine's `PATH` offers.

 Every root `toolchain:*` task of `mise.toml` runs through this entry. It finds the repository root (the folder holding the
 lock, searched upward from the current directory), finds or fetches a copy of the tree's own program at or above the lock's
 version (see {@link resolveLockedChromapm}), and runs it with the arguments it was given, passing its exit status on. Notes
 about which copy runs go to standard error, so standard output stays the program's own (`bin --json` is read by other
 programs).

 The lock file the folder holds names its era: `chromapm.lock.json` a `chromapm` tree, and `toolchain.lock.json` one made
 before the rename. Everything else follows that era (`mpm-shadow-lock-layout.ts`: the plan beside the lock, the program, the
 store its installs sit in, its exposure link and its completion marker), so a tree of either era runs only its own program
 from its own store, and never the other era's, however new that one is. A failure the entry itself reports (an unreadable
 lock, a download or checksum failure, a copy that does not run) prints one short line and exits 1, without a stack trace.

 It needs Node 24 or newer (`import.meta.main`, `Error.isError`) with unflagged TypeScript stripping when it runs from source;
 the Node that the lock names is newer than that.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/mpm-shadow.ts install --lockfile-only --frozen-lockfile
 ```
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { dirname, } from 'node:path';

import { downloadBytes, } from './mpm-shadow-lock-fetch.ts';
import {
  LEGACY_LOCK_FILE_NAME,
  LOCK_FILE_NAME,
  layoutsPresentIn,
  type ToolchainLayout,
} from './mpm-shadow-lock-layout.ts';
import { resolveLockedChromapm, } from './mpm-shadow-lock-logic.ts';
import {
  ChromapmLockError,
  hostLockPlatformId,
  toolchainRootOf,
  toolchainRootsOf,
} from './mpm-shadow-lock-read.ts';

/**
 The repository root and the era its lock belongs to: the nearest folder at or above a directory that holds either lock, and
 the layout of that lock.

 @example
 ```ts
 const { root, layout, } = await findRoot(process.cwd(),);
 ```
 */
type TreeRoot = {
  /**
   Absolute path of the folder
   */
  readonly root: string;
  /**
   The era whose lock file that folder holds
   */
  readonly layout: ToolchainLayout;
};

/**
 Finds the repository root: the nearest folder at or above a directory that holds either era's lock file, and the era that
 lock belongs to.

 @param directory - Directory to look in first

 @returns The folder and the layout its lock belongs to

 @throws ChromapmLockError when no folder up to the file system root holds a lock

 @example
 ```ts
 const { root, } = await findRoot(process.cwd(),);
 ```
 */
async function findRoot(directory: string,): Promise<TreeRoot> {
  /**
   The layout this folder holds, if any: the primary one when it holds both locks.
   */
  const [layout,] = await layoutsPresentIn(directory,);
  if (layout !== undefined)
    return {
      root: directory,
      layout,
    };
  /**
   The folder above it.
   */
  const parent = dirname(directory,);
  if (parent === directory)
    throw new ChromapmLockError(`no ${LOCK_FILE_NAME} or ${LEGACY_LOCK_FILE_NAME} at or above the current directory`,);
  return await findRoot(parent,);
}

/**
 Runs a program with the terminal's input and output and resolves with its exit status.

 @param binary - Program to run

 @param args - Its arguments

 @returns The exit status; 1 when it ended on a signal

 @throws ChromapmLockError when the program cannot be started

 @example
 ```ts
 const status = await runInherited({ binary: '/repo/.cache/toolchain-bin/chromapm', args: ['list',], },);
 ```
 */
async function runInherited(
  {
    binary,
    args,
  }: {
    readonly binary: string;
    readonly args: readonly string[];
  },
): Promise<number> {
  /**
   The program, started with the terminal's streams.
   */
  const child = spawn(
    binary,
    [...args,],
    { stdio: 'inherit', },
  );
  try {
    // `once` rejects when the program could not start (a missing file, no execute permission).
    await once(
      child,
      'close',
    );
  }
  catch (error) {
    throw new ChromapmLockError(
      `could not run ${binary} (${String(error,)})`,
      { cause: error, },
    );
  }
  if (child.signalCode !== null)
    console.error(`[toolchain] ${binary} ended on ${child.signalCode}`,);
  return child.exitCode ?? 1;
}

/**
 Resolves the copy to run, runs it, and returns its exit status.

 @param args - Arguments for the program

 @returns The program's exit status

 @throws ChromapmLockError for any failure the entry reports itself

 @example
 ```ts
 const status = await main(['install',],);
 ```
 */
async function main(args: readonly string[],): Promise<number> {
  /**
   The tree whose lock is compared, and the era it belongs to.
   */
  const {
    root,
    layout,
  } = await findRoot(process.cwd(),);
  /**
   The copy to run.
   */
  const copy = await resolveLockedChromapm({
    root,
    layout,
    toolchainRoot: toolchainRootOf(process.env,),
    scannedRoots: toolchainRootsOf(process.env,),
    platformId: await hostLockPlatformId(),
    download: downloadBytes,
    log(line,) {
      console.error(`[toolchain] ${line}`,);
    },
  },);
  return await runInherited({
    binary: copy.binary,
    args,
  },);
}

if (import.meta.main) {
  try {
    /**
     The program's exit status.
     */
    const status = await main(process.argv
      .slice(2,),);
    // The task's status is the program's own, so a non-zero status other than 1 is passed on unchanged.
    if (status !== 0)
      process.exitCode = status;
  }
  catch (error) {
    // A failure this entry reports itself is one line, not a stack; anything else is a defect and keeps its stack.
    if (!(error instanceof ChromapmLockError))
      throw error;
    console.error(`[toolchain] ${error.message}`,);
    process.exitCode = 1;
  }
}
