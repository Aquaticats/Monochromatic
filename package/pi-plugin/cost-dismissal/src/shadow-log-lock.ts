/**
 Cross-process lock around the shared shadow log's read, deduplicate, append and
 trim section.

 The pi writer and the Claude Code `cccd` handler append to one file, and the
 trim both packages now run rewrites it, so an append and a trim that overlap
 would drop records. This lock is the same directory the Claude Code handler's
 `log-lock.ts` takes, `<log>.lock`, made with an atomic `mkdir`, so the two
 writers serialize with each other and with themselves.

 When the lock cannot be taken in time the section runs unlocked, preferring a
 rare duplicate or a lost trim over a dropped observation, as the Claude Code
 handler does for the same reason.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  mkdir,
  rmdir,
  stat,
} from 'node:fs/promises';
import { setTimeout as delay, } from 'node:timers/promises';

/**
 Module logger for lock takes, releases and the unlocked fallback.
 */
const loggerForLock = tagged({ tag: 'pi-cost-dismissal-log-lock', },);

/**
 Suffix appended to the log path to name its lock directory.
 */
const LOCK_PATH_SUFFIX = '.lock' as const;

/**
 Age past which a lock directory counts as abandoned by a killed process, so
 the next section may reclaim it.
 */
const LOCK_STALE_MS = 5_000;

/**
 Longest total wait for the lock before the section runs unlocked.

 Twice {@link LOCK_STALE_MS} so a waiting run outlives staleness and reclaims an
 abandoned lock instead of degrading.
 */
const LOCK_RETRY_BUDGET_MS = 10_000;

/**
 Pause between lock take attempts.
 */
const LOCK_RETRY_INTERVAL_MS = 25;

/**
 Handle for one held lock, whose disposal releases the lock directory it names.
 */
type ShadowLogLockHandle = {
  /**
   Lock directory this handle releases.
   */
  readonly lockPath: string;

  /**
   Releases the lock directory when the `await using` scope exits.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Reports whether the lock directory was left behind by a killed process.

 @param lockPath - Lock directory to inspect

 @returns whether the lock is older than {@link LOCK_STALE_MS}

 @example
 ```ts
 await isLockStale({ lockPath: '/state/shadow.jsonl.lock' });
 ```
 */
async function isLockStale(
  {
    lockPath,
  }: {
    readonly lockPath: string;
  },
): Promise<boolean> {
  try {
    /**
     Lock directory metadata, whose mtime is the take time.
     */
    const lockStat = await stat(lockPath,);
    return (Date.now() - lockStat.mtimeMs) > LOCK_STALE_MS;
  } catch (error) {
    loggerForLock.debug(`lock vanished while inspected: ${String(error,)}`,);
    return false;
  }
}

/**
 Removes the lock directory, tolerating one a peer already reclaimed.

 @param lockPath - Lock directory to remove

 @example
 ```ts
 await releaseLock({ lockPath: '/state/shadow.jsonl.lock' });
 ```
 */
async function releaseLock(
  {
    lockPath,
  }: {
    readonly lockPath: string;
  },
): Promise<void> {
  try {
    await rmdir(lockPath,);
  } catch (error) {
    loggerForLock.warn(`lock directory did not release cleanly: ${String(error,)}`,);
  }
}

/**
 Runs one take attempt: create the lock directory,
 or reclaim and report a retry when a stale lock blocks it.

 @param lockPath - Lock directory to take

 @returns whether this attempt now holds the lock

 @example
 ```ts
 await tryTakeLock({ lockPath: '/state/shadow.jsonl.lock' });
 ```
 */
async function tryTakeLock(
  {
    lockPath,
  }: {
    readonly lockPath: string;
  },
): Promise<boolean> {
  try {
    await mkdir(lockPath,);
    return true;
  } catch (error) {
    loggerForLock.debug(`lock take failed: ${String(error,)}`,);
    if (await isLockStale({ lockPath, },)) {
      loggerForLock.debug('reclaiming an abandoned log lock',);
      await releaseLock({ lockPath, },);
    }
    return false;
  }
}

/**
 Runs the critical section with a taken lock held,
 releasing the lock when the section settles.

 @param lockPath - Lock directory the section holds

 @param work - Critical section to run

 @returns whatever the critical section returns

 @example
 ```ts
 await runSectionUnderLock({ lockPath: '/state/shadow.jsonl.lock', work: append });
 ```
 */
async function runSectionUnderLock<TWorkResult,>(
  {
    lockPath,
    work,
  }: {
    readonly lockPath: string;
    readonly work: () => Promise<TWorkResult>;
  },
): Promise<TWorkResult> {
  /**
   Held lock, released when this scope exits.
   */
  await using _held: ShadowLogLockHandle = {
    lockPath,
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseLock({ lockPath, },);
    },
  };
  loggerForLock.debug(`shadow log section running under the lock ${lockPath}`,);
  return await work();
}

/**
 Runs one shadow log critical section under the log's cross-process lock.

 @param logPath - Shadow log whose section to serialize

 @param work - Critical section to serialize

 @returns whatever the critical section returns

 @example
 ```ts
 await withShadowLogLock({ logPath: '/state/shadow.jsonl', work: append });
 ```
 */
async function withShadowLogLock<TWorkResult,>(
  {
    logPath,
    work,
  }: {
    readonly logPath: string;
    readonly work: () => Promise<TWorkResult>;
  },
): Promise<TWorkResult> {
  /**
   Lock directory identity, derived from the log it protects.
   */
  const lockPath = `${logPath}${LOCK_PATH_SUFFIX}`;
  /**
   When the first take started, for the retry budget check.
   */
  const startedAt = Date.now();
  while ((Date.now() - startedAt) < LOCK_RETRY_BUDGET_MS) {
    /* oxlint-disable eslint/no-await-in-loop -- take attempt N+1 must wait for attempt N's stale check and pause. */
    /**
     Whether this attempt now holds the lock.
     */
    const taken = await tryTakeLock({ lockPath, },);
    /* oxlint-enable eslint/no-await-in-loop */
    if (taken) return runSectionUnderLock({
      lockPath,
      work,
    },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- retry attempt N+1 must wait for attempt N's backoff pause.
    await delay(LOCK_RETRY_INTERVAL_MS,);
  }
  loggerForLock.warn(
    `log lock still unavailable after ${String(LOCK_RETRY_BUDGET_MS,)}ms; running the section unlocked`,
  );
  return await work();
}

export {
  LOCK_RETRY_BUDGET_MS,
  LOCK_RETRY_INTERVAL_MS,
  LOCK_STALE_MS,
  withShadowLogLock,
};
