/**
 One lock around a landing's merge onto main and a commit on main, so only one of them changes the main checkout at a time. Reason:
 a landing releases it before its checks worktree, package links and checks, so one landing's checks run beside another landing's
 merge. The scratch scripts shared one lock file created under `${HOME}/temp/agent`, where a day-old cleanup could remove it under a
 holder; this lock is a directory under the checkout's own `.git` folder, made with `mkdir` (one owner wins the create), and released
 by its owner.

 A holder that died leaves the directory behind. The next command reads the holder's process number: a process that is gone makes
 the lock stale, and the stale directory is renamed aside before it is removed, so two waiters cannot both take it out.

 Waiters take numbered tickets under a sibling of the lock directory and only the oldest live ticket may make the lock. A dead
 waiter's ticket is stale the same way a dead holder's lock is, and the lock outlives a ticket's holder only until it is released.

 @module
 */

import {
  mkdir,
  rm,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  createTicket,
  EXISTING_PATH_CODE,
  landingLockTicketsFolderOf,
  liveTicketsIn,
  moveStaleAside,
  ownerFolderIsStale,
  ownerProcessOf,
  writeOwnerTo,
} from './tickets-of-a-landing-lock.ts';

//region Constants

/**
 The name of the lock directory inside the checkout's `.git` folder.
 */
export const LANDING_LOCK_NAME = 'land-a-finished-branch-onto-main-one-at-a-time.lock';

/**
 Milliseconds between two looks at a held lock.
 */
const LOCK_POLL_MILLISECONDS = 200;

/**
 Seconds a command waits for a lock before giving up. A day is the longest a run's unit may last, so a wait that outlives it is
 a wait nobody is waiting for.
 */
export const DEFAULT_LOCK_WAIT_SECONDS = 86_400;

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
  /**
   The folder of waiter tickets beside the lock.
   */
  const ticketsFolder = landingLockTicketsFolderOf({ lockFolder, },);
  /**
   This waiter's ticket, which keeps its place in the line until it releases the lock or gives up.
   */
  const ticket = await createTicket(ticketsFolder,);
  /* oxlint-disable eslint/no-await-in-loop -- one look at the lock and the line after another, because the answer changes when
     a holder releases it or dies. See doc/lint/sequential-awaits.md. */
  try {
    for (;;) {
      /**
       The live tickets in line, oldest first, with stale tickets moved aside.
       */
      const tickets = await liveTicketsIn(ticketsFolder,);
      /**
       The oldest live ticket in line.
       */
      const [oldest,] = tickets;
      if ((oldest !== undefined) && (oldest.folder === ticket.folder)) {
        try {
          await mkdir(lockFolder,);
          break;
        }
        catch (error) {
          if (errorCodeOf(error,) !== EXISTING_PATH_CODE) {
            throw error;
          }
          if (await ownerFolderIsStale(lockFolder,)) {
            await moveStaleAside(lockFolder,);
            continue;
          }
        }
      }
      if (Date.now() >= deadline) {
        throw new LandingLockTimeoutError(
          `the landing lock ${lockFolder} was still held after ${String(waitSeconds,)} seconds, so nothing was changed. Wait for the other landing or commit to end, or name another --lock-file.`,
        );
      }
      await wait(LOCK_POLL_MILLISECONDS,);
    }
  }
  catch (error) {
    await rm(
      ticket.folder,
      {
        recursive: true,
        force: true,
      },
    );
    throw error;
  }
  /* oxlint-enable eslint/no-await-in-loop */
  try {
    await writeOwnerTo(lockFolder,);
  }
  catch (error) {
    await Promise.all([
      rm(
        lockFolder,
        {
          recursive: true,
          force: true,
        },
      ),
      rm(
        ticket.folder,
        {
          recursive: true,
          force: true,
        },
      ),
    ],);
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
      /**
       What this release removes: always this waiter's ticket, and the lock when this process still owns it.
       */
      const removals: Promise<void>[] = [rm(
        ticket.folder,
        {
          recursive: true,
          force: true,
        },
      ),];
      if ((owner.pid === undefined) || (owner.pid === process.pid)) {
        removals.push(rm(
          lockFolder,
          {
            recursive: true,
            force: true,
          },
        ),);
      }
      await Promise.all(removals,);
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
