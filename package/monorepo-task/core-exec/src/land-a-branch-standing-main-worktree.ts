/**
 Keeps one standing detached worktree of the main checkout for the question whether a red quick check stands on
 `origin/main` too, moved to each wanted commit with `git checkout --detach`.

 @module
 */

import { access, } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import { takeLandingLock, } from './land-a-branch-landing-lock.ts';
import {
  gitLine,
  mainCheckoutOf,
} from './land-a-branch-questions-to-git.ts';
import { run, } from './land-a-branch-running-a-program.ts';

/**
 The standing worktree's folder name under the main checkout's `.claude/worktrees`.
 */
const STANDING_WORKTREE_NAME = 'origin-main-quick-checks';

/**
 The lock file that keeps two landings from moving the standing worktree at the same time.
 */
const STANDING_LOCK_NAME = 'land-a-branch-asking-main.lock';

/**
 The lock files whose difference makes the installed packages fit only another checkout, so the worktree is made anew.
 */
const LOCK_FILES = [
  'pnpm-lock.yaml',
  'chromapm.lock.json',
];

/**
 The refusal of a comparison that cannot ask `main` in the standing worktree.
 */
export class StandingMainUnavailableError extends Error {
  /**
   Names the refusal for logs and tests
   */
  override readonly name = 'StandingMainUnavailableError';
}

/**
 Where the standing worktree and its lock live.

 @param worktree - the branch worktree

 @param environment - the environment Git gets

 @returns the main checkout, the standing worktree path and its lock file
 */
async function standingPlacesFor({
  worktree,
  environment,
}: {
  readonly worktree: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<{
  readonly mainCheckout: string;
  readonly path: string;
  readonly lockPath: string
}> {
  try {
    /**
     The main checkout of this repository.
     */
    const mainCheckout = await mainCheckoutOf({
      worktree,
      environment,
    },);
    /**
     The repository's common Git folder, resolved from the worktree.
     */
    const commonDirectory = await gitLine({
      cwd: worktree,
      args: [
        'rev-parse',
        '--git-common-dir',
      ],
      environment,
    },);
    return {
      mainCheckout,
      path: join(
        mainCheckout,
        '.claude',
        'worktrees',
        STANDING_WORKTREE_NAME,
      ),
      lockPath: join(
        resolve(
          worktree,
          commonDirectory,
        ),
        STANDING_LOCK_NAME,
      ),
    };
  }
  catch (error) {
    throw new StandingMainUnavailableError(`cannot find the standing worktree place: ${String(error,)}`,);
  }
}

/**
 Takes the standing worktree's lock.

 @param lockPath - the lock file's path

 @param environment - the environment the lock holder gets

 @returns the held lock
 */
async function standingLockFor({
  lockPath,
  environment,
}: {
  readonly lockPath: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<AsyncDisposable> {
  try {
    return await takeLandingLock({
      lockPath,
      environment,
    },);
  }
  catch (error) {
    throw new StandingMainUnavailableError(`cannot lock the standing worktree: ${String(error,)}`,);
  }
}

/**
 Tells whether a path exists.

 @param path - absolute path to look for

 @returns whether anything stands at the path
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    void String(error,);
    return false;
  }
}

/**
 Adds the standing worktree at a commit.

 @param mainCheckout - the main checkout

 @param path - the standing worktree path

 @param mainCommit - the commit of main the comparison stands on

 @param environment - the environment Git gets
 */
async function addStandingWorktree({
  mainCheckout,
  path,
  mainCommit,
  environment,
}: {
  readonly mainCheckout: string;
  readonly path: string;
  readonly mainCommit: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<void> {
  /**
   What adding the standing worktree answered.
   */
  const added = await run({
    program: 'git',
    args: [
      'worktree',
      'add',
      '--detach',
      '--quiet',
      path,
      mainCommit,
    ],
    cwd: mainCheckout,
    environment,
  },);
  if (added.exitStatus !== 0) {
    throw new StandingMainUnavailableError(`cannot add the standing worktree ${path}: ${`${added.stdout}${added.stderr}`.trim()}`,);
  }
}

/**
 Adds or moves the standing worktree to a commit.

 @param mainCheckout - the main checkout

 @param path - the standing worktree path

 @param mainCommit - the commit of main the comparison stands on

 @param environment - the environment Git gets
 */
async function moveStandingWorktree({
  mainCheckout,
  path,
  mainCommit,
  environment,
}: {
  readonly mainCheckout: string;
  readonly path: string;
  readonly mainCommit: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<void> {
  /**
   Git's worktree listing.
   */
  const listing = await gitLine({
    cwd: mainCheckout,
    args: [
      'worktree',
      'list',
      '--porcelain',
    ],
    environment,
  },);
  /**
   Whether the standing path is already registered as a worktree.
   */
  const registered = listing.split('\n',)
    .includes(`worktree ${path}`,);
  if (!await pathExists(path,)) {
    if (registered) {
      await run({
        program: 'git',
        args: [
          'worktree',
          'prune',
        ],
        cwd: mainCheckout,
        environment,
      },);
    }
    await addStandingWorktree({
      mainCheckout,
      path,
      mainCommit,
      environment,
    },);
    return;
  }
  if (!registered) throw new StandingMainUnavailableError(`${path} is not a worktree of this repository`,);
  /**
   What `git status --porcelain` in the standing worktree printed.
   */
  const status = await gitLine({
    cwd: path,
    args: [
      'status',
      '--porcelain',
    ],
    environment,
  },);
  if (status !== '') {
    /**
     The changed paths, on one line each.
     */
    const changed = status.split('\n',)
      .join(', ',);
    throw new StandingMainUnavailableError(`the standing worktree ${path} holds changes (${changed}), so the red check counts as the branch's own; remove the standing worktree with: git worktree remove --force ${path}`,);
  }
  /**
   Whether a lock file differs between the standing worktree and the wanted commit.
   */
  const lockDiffers = await run({
    program: 'git',
    args: [
      'diff',
      '--quiet',
      'HEAD',
      mainCommit,
      '--',
      ...LOCK_FILES,
    ],
    cwd: path,
    environment,
  },);
  if (lockDiffers.exitStatus !== 0) {
    /**
     What removing the standing worktree for a new lock answered.
     */
    const removed = await run({
      program: 'git',
      args: [
        'worktree',
        'remove',
        path,
      ],
      cwd: mainCheckout,
      environment,
    },);
    if (removed.exitStatus !== 0) {
      throw new StandingMainUnavailableError(`cannot remove the standing worktree ${path} when a lock file differs: ${`${removed.stdout}${removed.stderr}`.trim()}`,);
    }
    await addStandingWorktree({
      mainCheckout,
      path,
      mainCommit,
      environment,
    },);
    return;
  }
  /**
   The standing worktree's current commit.
   */
  const current = await gitLine({
    cwd: path,
    args: [
      'rev-parse',
      'HEAD',
    ],
    environment,
  },);
  if (current === mainCommit) return;
  /**
   What moving the standing worktree answered.
   */
  const checkedOut = await run({
    program: 'git',
    args: [
      'checkout',
      '--detach',
      '--quiet',
      mainCommit,
    ],
    cwd: path,
    environment,
  },);
  if (checkedOut.exitStatus !== 0) {
    throw new StandingMainUnavailableError(`cannot move the standing worktree ${path} to ${mainCommit}: ${`${checkedOut.stdout}${checkedOut.stderr}`.trim()}`,);
  }
}

/**
 Moves the standing detached worktree to a commit, adding it when it is absent, or throws why it cannot be asked in.

 @param worktree - the branch worktree

 @param mainCommit - the commit of main the comparison stands on

 @param environment - the environment Git gets

 @returns the standing worktree path and its held lock

 @throws StandingMainUnavailableError when nobody may be asked in the standing worktree

 @example
 ```ts
 await standingMainWorktreeFor({ worktree, mainCommit, environment: process.env });
 ```
 */
export async function standingMainWorktreeFor({
  worktree,
  mainCommit,
  environment,
}: {
  readonly worktree: string;
  readonly mainCommit: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<{
  readonly path: string;
  readonly lock: AsyncDisposable
}> {
  /**
   Where the standing worktree and its lock live.
   */
  const places = await standingPlacesFor({
    worktree,
    environment,
  },);
  /**
   The lock that serializes moves of the standing worktree; a kernel flock is needed because the worktree stays held
   across a checkout and a check, and no atomic rename or exclusive create holds a folder for a run.
   */
  const lock = await standingLockFor({
    lockPath: places.lockPath,
    environment,
  },);
  try {
    await moveStandingWorktree({
      mainCheckout: places.mainCheckout,
      path: places.path,
      mainCommit,
      environment,
    },);
    return {
      path: places.path,
      lock,
    };
  }
  catch (error) {
    await lock[Symbol.asyncDispose]();
    throw error instanceof StandingMainUnavailableError
      ? error
      : new StandingMainUnavailableError(`cannot ask main in ${places.path}: ${String(error,)}`,);
  }
}
