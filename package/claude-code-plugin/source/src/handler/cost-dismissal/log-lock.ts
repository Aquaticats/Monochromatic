/**
 Cross-process lock around the shadow log's read, deduplicate, append and trim.

 Hook invocations overlap once a host runs them asynchronously,
 so two same-event records can scan the log before either appends.
 The lock serializes that section across processes;
 when it cannot be taken in time the section does not run and the caller is told
 by {@link ShadowLogLockUnavailableError}. No section runs unlocked, so an
 append and a trim never race each other.

 The lock is a directory beside the log holding the record of the process that
 took it. A lock is taken over only when that recorded process is proven gone,
 never because the lock looks old, and a removal moves the directory aside and
 checks it is still the judged one before discarding it, so a live holder's
 lock is never deleted by a peer's reclaim.

 The Pi writer of the same log (`package-paused/pi-plugin/cost-dismissal`) imports
 this module, so a change here changes both writers. The DeepSeek Harness plugin
 is loaded as plain files with no build step and holds its own copy
 (`package-paused/dsh-plugin/cost-dismissal/shadow-log-lock.cjs`).

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { lstat, } from 'node:fs/promises';

import {
  createSelfOwnerRecord,
  PLATFORM_ABSENT,
  sameOwnerRecord,
  type LockOwnerRecord,
} from './log-lock-owner.ts';
import {
  inspectLock,
  takeOver,
} from './log-lock-reclaim.ts';
import {
  readOwnerRecord,
  takeDirectoryLock,
} from './log-lock-records.ts';
import { removeJudgedEntry, } from './log-lock-removal.ts';
import { ShadowLogLockUnavailableError, } from './log-lock-unavailable-error.ts';

/**
 Module logger for lock takes and releases.
 */
const loggerForLock = tagged({ tag: 'cost-dismissal-log-lock', },);

/**
 Suffix appended to the log path to name its lock directory.
 */
const LOCK_PATH_SUFFIX = '.lock' as const;

/**
 Age past which a lock directory without an owner record counts as abandoned,
 kept for directories an older writer left behind.
 */
const LOCK_STALE_MS = 5_000;

/**
 Longest total wait for the lock before the section is refused.

 Twice {@link LOCK_STALE_MS} so a waiting run outlives a legacy stale directory.
 */
const LOCK_RETRY_BUDGET_MS = 10_000;

/**
 Pause between lock take attempts.
 */
const LOCK_RETRY_INTERVAL_MS = 25;

/**
 Timing bounds of a lock take.
 */
type ShadowLogLockBounds = {
  /**
   Age past which an ownerless lock directory counts as abandoned.
   */
  readonly staleMs: number;

  /**
   Longest total wait before the section is refused.
   */
  readonly retryBudgetMs: number;

  /**
   Pause between take attempts.
   */
  readonly retryIntervalMs: number;
};

/**
 Production lock bounds: staleness {@link LOCK_STALE_MS},
 budget {@link LOCK_RETRY_BUDGET_MS},
 interval {@link LOCK_RETRY_INTERVAL_MS}.
 */
const PRODUCTION_LOCK_BOUNDS: ShadowLogLockBounds = {
  staleMs: LOCK_STALE_MS,
  retryBudgetMs: LOCK_RETRY_BUDGET_MS,
  retryIntervalMs: LOCK_RETRY_INTERVAL_MS,
};

/**
 Handle for one held lock, whose disposal releases the lock directory it names.
 */
type ShadowLogLockHandle = {
  /**
   Lock directory this handle releases.
   */
  readonly lockPath: string;

  /**
   Record naming this holding.
   */
  readonly owner: LockOwnerRecord;

  /**
   Releases the lock directory when the `await using` scope exits.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Releases a held lock directory only when it still carries this holding's record.

 @param lockPath - lock directory to release

 @param owner - record this holding wrote

 @example
 ```ts
 await releaseOwnLock({ lockPath, owner });
 ```
 */
async function releaseOwnLock(
  {
    lockPath,
    owner,
  }: {
    readonly lockPath: string;
    readonly owner: LockOwnerRecord;
  },
): Promise<void> {
  try {
    /**
     Metadata of the lock directory before conditional removal.
     */
    const lockStat = await lstat(lockPath,);
    /**
     Owner record the directory currently carries, or the absent sentinel.
     */
    const current = await readOwnerRecord(lockPath,);
    if (!sameOwnerRecord({
      left: current,
      right: owner,
    },)) {
      loggerForLock.debug(`lock ${lockPath} no longer carries this holding's record`,);
      return;
    }
    await removeJudgedEntry({
      path: lockPath,
      kind: 'lock',
      expected: {
        ino: lockStat.ino,
        dev: lockStat.dev,
        mtimeMs: lockStat.mtimeMs,
        owner,
      },
    },);
  } catch (error) {
    loggerForLock.debug(`lock ${lockPath} was already gone: ${String(error,)}`,);
  }
}

/**
 Builds the disposable handle for a taken lock.

 @param lockPath - lock directory this handle releases

 @param owner - record this holding wrote

 @returns handle whose disposal releases only its own lock

 @example
 ```ts
 await using lock = createLockHandle({ lockPath, owner });
 ```
 */
function createLockHandle(
  {
    lockPath,
    owner,
  }: {
    readonly lockPath: string;
    readonly owner: LockOwnerRecord;
  },
): ShadowLogLockHandle {
  return {
    lockPath,
    owner,
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseOwnLock({
        lockPath,
        owner,
      },);
    },
  };
}

/**
 Runs one take attempt: create the lock directory, or reclaim one whose holder is proven gone.

 @param lockPath - lock directory to take

 @param owner - record this attempt would write

 @param staleMs - age bound for ownerless legacy directories

 @returns the owner record when this attempt holds the lock, otherwise the absent sentinel

 @example
 ```ts
 await tryTakeLock({ lockPath: '/state/shadow.jsonl.lock', owner, staleMs: 5_000 });
 ```
 */
async function tryTakeLock(
  {
    lockPath,
    owner,
    staleMs,
  }: {
    readonly lockPath: string;
    readonly owner: LockOwnerRecord;
    readonly staleMs: number;
  },
): Promise<LockOwnerRecord | typeof PLATFORM_ABSENT> {
  if (await takeDirectoryLock({
    lockPath,
    owner,
  },)) return owner;
  /**
   What is now found at the lock path.
   */
  const inspection = await inspectLock({
    lockPath,
    staleMs,
  },);
  if (inspection.shape === 'held') {
    loggerForLock.debug(
      `lock ${lockPath} is held${inspection.owner === undefined ? '' : ` by process ${String(inspection.owner
        .pid,)}`}`,
    );
    return PLATFORM_ABSENT;
  }
  if (inspection.shape !== 'gone') {
    if (inspection.shape === 'unknown') loggerForLock.warn(`lock ${lockPath} cannot be judged: ${inspection.what}`,);
    return PLATFORM_ABSENT;
  }
  loggerForLock.debug(`reclaiming lock ${lockPath} whose holder is proven gone`,);
  if (!(await takeOver({
    lockPath,
    inspection,
    owner,
    staleMs,
  },))) return PLATFORM_ABSENT;
  return owner;
}

/**
 Reports whether a take sequence's retry budget still allows another attempt.

 @param startedAt - when the first take started

 @param budgetMs - longest total wait before the section is refused

 @returns whether another attempt fits inside the budget

 @example
 ```ts
 takeBudgetRemains({ startedAt: Date.now(), budgetMs: 10_000 });
 ```
 */
function takeBudgetRemains(
  {
    startedAt,
    budgetMs,
  }: {
    readonly startedAt: number;
    readonly budgetMs: number;
  },
): boolean {
  return (Date.now() - startedAt) < budgetMs;
}

/**
 Runs the critical section with a held lock, releasing it when the section settles.

 @param lockPath - lock directory the section holds

 @param owner - record this holding wrote

 @param work - critical section to run

 @returns whatever the critical section returns

 @example
 ```ts
 await runSectionUnderLock({ lockPath, owner, work: append });
 ```
 */
async function runSectionUnderLock<TWorkResult,>(
  {
    lockPath,
    owner,
    work,
  }: {
    readonly lockPath: string;
    readonly owner: LockOwnerRecord;
    readonly work: () => Promise<TWorkResult> | TWorkResult;
  },
): Promise<TWorkResult> {
  /**
   Held lock, disposed at scope exit.
   */
  await using lock = createLockHandle({
    lockPath,
    owner,
  },);
  loggerForLock.debug(`shadow log section running under the lock ${lock.lockPath}`,);
  return await work();
}

/**
 Runs one shadow log critical section under the shadow log's cross-process lock.

 The lock is a directory beside the log, taken with an atomic mkdir and carrying
 the holder's record. Takes wait out a live holder and reclaim only a lock proven
 abandoned; when the retry budget expires the section does not run and throws
 {@link ShadowLogLockUnavailableError}, so no section ever runs unlocked.

 @param logPath - shadow log whose section to serialize

 @param work - critical section to serialize

 @param bounds - timing bounds, for tests and disposable runs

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
    bounds,
  }: {
    readonly logPath: string;
    readonly work: () => Promise<TWorkResult> | TWorkResult;
    readonly bounds?: ShadowLogLockBounds;
  },
): Promise<TWorkResult> {
  /**
   Lock directory derived from the log it protects.
   */
  const lockPath = `${logPath}${LOCK_PATH_SUFFIX}`;
  /**
   Timing bounds in force: production defaults unless a caller overrides.
   */
  const activeBounds = bounds ?? PRODUCTION_LOCK_BOUNDS;
  /**
   When the first take started, for the retry budget check.
   */
  const startedAt = Date.now();
  /**
   Record this run writes into the lock it takes.
   */
  const owner = await createSelfOwnerRecord();
  while (takeBudgetRemains({
    startedAt,
    budgetMs: activeBounds.retryBudgetMs,
  },)) {
    /* oxlint-disable eslint/no-await-in-loop -- take attempt N+1 must wait for attempt N's check and pause. */
    /**
     Record of the lock when this attempt holds it, otherwise the absent sentinel.
     */
    const held = await tryTakeLock({
      lockPath,
      owner,
      staleMs: activeBounds.staleMs,
    },);
    /* oxlint-enable eslint/no-await-in-loop */
    if (held !== PLATFORM_ABSENT) {
      return runSectionUnderLock({
        lockPath,
        owner: held,
        work,
      },);
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- retry attempt N+1 must wait for attempt N's backoff pause.
    await wait(activeBounds.retryIntervalMs,);
  }
  loggerForLock.warn(
    `log lock still unavailable after ${String(activeBounds.retryBudgetMs,)}ms; refusing the section`,
  );
  throw new ShadowLogLockUnavailableError({
    lockPath,
    retryBudgetMs: activeBounds.retryBudgetMs,
  },);
}

export type { ShadowLogLockBounds, };

export { ShadowLogLockUnavailableError, } from './log-lock-unavailable-error.ts';

export {
  LOCK_RETRY_BUDGET_MS,
  LOCK_RETRY_INTERVAL_MS,
  LOCK_STALE_MS,
  withShadowLogLock,
};
