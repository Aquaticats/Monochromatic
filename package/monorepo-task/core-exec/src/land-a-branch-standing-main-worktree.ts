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
 The lock file whose difference makes the installed packages fit only another checkout, so the worktree refuses to
 move.
 */
const LOCK_FILE = 'pnpm-lock.yaml';

/**
 The sign that the standing worktree already stands at the wanted commit.
 */
const MOVED = Symbol('a detached checkout already holds the wanted commit',);

/**
 Where the standing worktree and its lock live.

 @param worktree - the branch worktree

 @param environment - the environment Git gets

 @returns the main checkout, the standing worktree path and its lock file, or why they could not be found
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
} | { readonly reason: string }> {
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
    return { reason: `cannot find the standing worktree place: ${String(error,)}`, };
  }
}

/**
 Takes the standing worktree's lock or answers why it could not be taken.

 @param lockPath - the lock file's path

 @param environment - the environment the lock holder gets

 @returns the held lock or why it could not be taken
 */
async function standingLockFor({
  lockPath,
  environment,
}: {
  readonly lockPath: string;
  readonly environment: NodeJS.ProcessEnv
},): Promise<AsyncDisposable | { readonly reason: string }> {
  try {
    return await takeLandingLock({
      lockPath,
      environment,
    },);
  }
  catch (error) {
    return { reason: `cannot lock the standing worktree: ${String(error,)}`, };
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
 Adds or moves the standing worktree to a commit.

 @param mainCheckout - the main checkout

 @param path - the standing worktree path

 @param mainCommit - the commit of main the comparison stands on

 @param environment - the environment Git gets

 @returns why nobody may be asked, or {@link MOVED} when the worktree stands at the wanted commit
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
},): Promise<string | typeof MOVED> {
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
    return added.exitStatus === 0
      ? MOVED
      : `cannot add the standing worktree ${path}: ${`${added.stdout}${added.stderr}`.trim()}`;
  }
  if (!registered) return `${path} is not a worktree of this repository`;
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
    return `the standing worktree ${path} holds changes: ${status.split('\n',)
      .join(', ',)}`;
  }
  /**
   Whether the lock file differs between the standing worktree and the wanted commit.
   */
  const lockDiffers = await run({
    program: 'git',
    args: [
      'diff',
      '--quiet',
      'HEAD',
      mainCommit,
      '--',
      LOCK_FILE,
    ],
    cwd: path,
    environment,
  },);
  if (lockDiffers.exitStatus !== 0) {
    return `${LOCK_FILE} differs between the standing worktree and ${mainCommit}, so its installed packages do not fit`;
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
  if (current === mainCommit) return MOVED;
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
  return checkedOut.exitStatus === 0
    ? MOVED
    : `cannot move the standing worktree ${path} to ${mainCommit}: ${`${checkedOut.stdout}${checkedOut.stderr}`.trim()}`;
}

/**
 Moves the standing detached worktree to a commit, adding it when it is absent, or answers why it cannot be asked in.

 @param worktree - the branch worktree

 @param mainCommit - the commit of main the comparison stands on

 @param environment - the environment Git gets

 @returns the standing worktree path and its held lock, or the reason nobody may be asked in it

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
} | { readonly reason: string }> {
  /**
   Where the standing worktree and its lock live, or why they could not be found.
   */
  const places = await standingPlacesFor({
    worktree,
    environment,
  },);
  if ('reason' in places) return places;
  /**
   The lock that serializes moves of the standing worktree; a kernel flock is needed because the worktree stays held
   across a checkout and a check, and no atomic rename or exclusive create holds a folder for a run.
   */
  const lock = await standingLockFor({
    lockPath: places.lockPath,
    environment,
  },);
  if ('reason' in lock) return lock;
  try {
    /**
     Why nobody may be asked in the standing worktree, or {@link MOVED} when it is ready.
     */
    const reason = await moveStandingWorktree({
      mainCheckout: places.mainCheckout,
      path: places.path,
      mainCommit,
      environment,
    },);
    if (reason !== MOVED) {
      await lock[Symbol.asyncDispose]();
      return { reason, };
    }
    return {
      path: places.path,
      lock,
    };
  }
  catch (error) {
    await lock[Symbol.asyncDispose]();
    return { reason: `cannot ask main in ${places.path}: ${String(error,)}`, };
  }
}
