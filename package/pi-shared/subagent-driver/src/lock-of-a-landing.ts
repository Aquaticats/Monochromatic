/**
 One lock around a landing and a commit on main, so only one of them changes the main checkout at a time. The scratch scripts
 shared one lock file created under `${HOME}/temp/agent`, where a day-old cleanup could remove it under a holder; this lock is a
 directory under the checkout's own `.git` folder, made with `mkdir` (one owner wins the create), and released by its owner.

 A holder that died leaves the directory behind. The next command reads the holder's process number: a process that is gone makes
 the lock stale, and the stale directory is renamed aside before it is removed, so two waiters cannot both take it out.

 @module
 */

import {
  mkdir,
  readFile,
  rename,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';

//region Constants

/**
 The name of the lock directory inside the checkout's `.git` folder.
 */
export const LANDING_LOCK_NAME = 'land-a-finished-branch-onto-main-one-at-a-time.lock';

/**
 The name of the file inside the lock directory that names the process holding it.
 */
const OWNER_FILE_NAME = 'owner.json';

/**
 Milliseconds between two looks at a held lock.
 */
const LOCK_POLL_MILLISECONDS = 200;

/**
 How old a lock directory with no owner file may be before it is taken as one a killed process left between making the directory
 and writing its owner. The window is far above the two file operations it covers and still short enough that a crashed first
 command does not hold the checkout for a minute.
 */
const OWNERLESS_STALE_MILLISECONDS = 60_000;

/**
 Seconds a command waits for a lock before giving up. A day is the longest a run's unit may last, so a wait that outlives it is
 a wait nobody is waiting for.
 */
export const DEFAULT_LOCK_WAIT_SECONDS = 86_400;

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The code a directory that is already there gives.
 */
const EXISTING_PATH_CODE = 'EEXIST';

/**
 The code a path that is not a directory gives.
 */
const NOT_A_DIRECTORY_CODE = 'ENOTDIR';

//endregion Constants

/**
 A landing could not take the lock before its wait ran out.
 */
export class LandingLockTimeoutError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'LandingLockTimeoutError';
}

/**
 The lock a command holds, which releases itself when it leaves scope.
 */
export type HeldLandingLock = {
  /**
   The lock directory this command took.
   */
  readonly lockFolder: string;

  /**
   Runs the work under the held lock.

   @param run - the work to run

   @returns what the work returned
   */
  readonly run: <Result>(run: () => Promise<Result>) => Promise<Result>;

  /**
   Releases the lock directory when the `await using` block ends.

   @returns nothing
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The lock directory of a landing.

 @param checkoutFolder - the checkout the lock belongs to

 @returns the lock directory's path

 @example
 ```ts
 const lock = defaultLandingLockOf({ checkoutFolder: '/repo', },);
 ```
 */
export function defaultLandingLockOf({ checkoutFolder, }: { readonly checkoutFolder: string },): string {
  return join(
    checkoutFolder,
    '.git',
    LANDING_LOCK_NAME,
  );
}

/**
 The folder of the tickets waiters take in arrival order, beside the lock directory.

 @param request - the lock directory its tickets sit beside

 @returns the tickets folder's path

 @example
 ```ts
 const tickets = landingLockTicketsFolderOf({ lockFolder: '/repo/.git/land.lock', });
 ```
 */
export function landingLockTicketsFolderOf({ lockFolder, }: { readonly lockFolder: string },): string {
  return `${lockFolder}.tickets`;
}

/**
 Reads the process number written in a lock's owner file.

 @param lockFolder - the lock directory

 @returns an object holding the process number, or an empty object when the file is absent or unreadable

 @example
 ```ts
 const holder = await ownerProcessOf('/repo/.git/land.lock',);
 ```
 */
async function ownerProcessOf(lockFolder: string,): Promise<{ readonly pid?: number }> {
  try {
    /**
     What the owner file holds.
     */
    const text = await readFile(
      join(
        lockFolder,
        OWNER_FILE_NAME,
      ),
      { encoding: 'utf8', },
    );
    /**
     What the file parsed as.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) === 'object') && (parsed !== null)
      && ('pid' in parsed)) {
      /**
       The process number field the owner record carries.
       */
      const pid: unknown = Reflect.get(
        parsed,
        'pid',
      );
      return ((typeof pid) === 'number') ? { pid, } : {};
    }
    return {};
  }
  catch (_error: unknown) {
    // An absent or half-written owner file is read as one that names no process, which the caller may treat as stale once old.
    return {};
  }
}

/**
 Says whether a process number names a process that is still there.

 @param pid - the process number

 @returns whether the process exists

 @example
 ```ts
 const alive = processIsAlive(process.pid,);
 ```
 */
function processIsAlive(pid: number,): boolean {
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error) {
    // ESRCH says no process has that number; any other failure leaves the question open, which is read as alive rather than
    // taken as permission to remove a holder's lock.
    return errorCodeOf(error,) !== 'ESRCH';
  }
}

/**
 Takes a stale lock directory out of the way by renaming it first, so only one waiter's rename can succeed.

 @param lockFolder - the stale lock directory

 @returns whether this waiter moved it aside

 @example
 ```ts
 const moved = await moveStaleLockAside('/repo/.git/land.lock',);
 ```
 */
async function moveStaleLockAside(lockFolder: string,): Promise<boolean> {
  /**
   The name this waiter moves the stale directory to.
   */
  const aside = `${lockFolder}.stale-${String(process.pid,)}-${String(Date.now(),)}`;
  try {
    await rename(
      lockFolder,
      aside,
    );
  }
  catch (error) {
    // Another waiter moved it first, or the holder released it just as this waiter looked: either way there is nothing to remove.
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (errorCodeOf(error,) === NOT_A_DIRECTORY_CODE)) {
      return false;
    }
    throw error;
  }
  await rm(
    aside,
    {
      recursive: true,
      force: true,
    },
  );
  return true;
}

/**
 Says whether a lock directory other than ours is stale.

 @param lockFolder - the lock directory that is already there

 @returns whether it may be moved aside

 @example
 ```ts
 const stale = await lockIsStale('/repo/.git/land.lock',);
 ```
 */
async function lockIsStale(lockFolder: string,): Promise<boolean> {
  /**
   The owner record the lock directory holds.
   */
  const owner = await ownerProcessOf(lockFolder,);
  if (owner.pid !== undefined) {
    return !processIsAlive(owner.pid,);
  }
  try {
    /**
     What the lock directory itself says about when it was made.
     */
    const made = await stat(lockFolder,);
    return (Date.now() - made.mtimeMs) > OWNERLESS_STALE_MILLISECONDS;
  }
  catch (_error: unknown) {
    // A lock directory that went away between the look and this stat is no longer in the way.
    return true;
  }
}

/**
 Waits for and takes the landing lock, which releases itself when the caller's `await using` block ends.

 @param lockFolder - the lock directory and how long to wait for it
 
 @param waitSeconds - one of the fields the request names.

 @returns the held lock

 @throws LandingLockTimeoutError when the lock is still held after the wait

 @example
 ```ts
 await using lock = await acquireLandingLock({ lockFolder: '/repo/.git/land.lock', waitSeconds: 60, });
 ```
 */
export async function acquireLandingLock({
  lockFolder,
  waitSeconds = DEFAULT_LOCK_WAIT_SECONDS,
}: {
  readonly lockFolder: string;
  readonly waitSeconds?: number;
},): Promise<HeldLandingLock> {
  /**
   When this command's wait for the lock ends.
   */
  const deadline = Date.now() + (waitSeconds * MILLISECONDS_PER_SECOND);
  await mkdir(
    dirname(lockFolder,),
    { recursive: true, },
  );
  /* oxlint-disable eslint/no-await-in-loop -- one look at the lock after another, because the answer changes when its holder
     releases it or dies. See doc/lint/sequential-awaits.md. */
  for (;;) {
    try {
      await mkdir(lockFolder,);
      break;
    }
    catch (error) {
      if (errorCodeOf(error,) !== EXISTING_PATH_CODE) {
        throw error;
      }
      if (await lockIsStale(lockFolder,)) {
        await moveStaleLockAside(lockFolder,);
        continue;
      }
      if (Date.now() >= deadline) {
        throw new LandingLockTimeoutError(
          `the landing lock ${lockFolder} was still held after ${String(waitSeconds,)} seconds, so nothing was changed. Wait for the other landing or commit to end, or name another --lock-file.`,
        );
      }
      await wait(LOCK_POLL_MILLISECONDS,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  try {
    await writeFile(
      join(
        lockFolder,
        OWNER_FILE_NAME,
      ),
      JSON.stringify({
        pid: process.pid,
        startedAt: Date.now(),
      },),
      { encoding: 'utf8', },
    );
  }
  catch (error) {
    await rm(
      lockFolder,
      {
        recursive: true,
        force: true,
      },
    );
    throw error;
  }
  return {
    lockFolder,
    run: runUnderLock,
    async [Symbol.asyncDispose](): Promise<void> {
      /**
       The owner record the lock directory holds when it is released.
       */
      const owner = await ownerProcessOf(lockFolder,);
      if ((owner.pid === undefined) || (owner.pid === process.pid)) {
        await rm(
          lockFolder,
          {
            recursive: true,
            force: true,
          },
        );
      }
    },
  };
}

/**
 Runs the work under a held lock, which is what the held lock's own `run` method does.

 @param run - the work to run

 @returns what the work returned

 @example
 ```ts
 const status = await runUnderLock(async () => 0,);
 ```
 */
async function runUnderLock<Result>(run: () => Promise<Result>,): Promise<Result> {
  return await run();
}

/**
 Waits for and takes the landing lock, runs the work under it, and releases it.

 @param lockFolder - the lock directory, how long to wait, and the work to run
 
 @param waitSeconds - one of the fields the request names.
 
 @param run - one of the fields the request names.

 @returns what the work returned

 @example
 ```ts
 const status = await withLandingLock({ lockFolder: '/repo/.git/land.lock', waitSeconds: 60, run: async () => 0, });
 ```
 */
export async function withLandingLock<Result>({
  lockFolder,
  waitSeconds = DEFAULT_LOCK_WAIT_SECONDS,
  run,
}: {
  readonly lockFolder: string;
  readonly waitSeconds?: number;
  readonly run: () => Promise<Result>;
},): Promise<Result> {
  /**
   The lock held until this command ends.
   */
  await using held = await acquireLandingLock({
    lockFolder,
    waitSeconds,
  },);
  return await held.run(run,);
}
