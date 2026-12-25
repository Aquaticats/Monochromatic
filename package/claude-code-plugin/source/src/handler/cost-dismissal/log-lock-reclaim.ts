/**
 Inspection and proof-based takeover of the cost-dismissal shadow log lock.

 A lock is taken over only when its recorded holder is proven gone, and a
 removal moves the entry aside and checks it is still the judged one before
 discarding it or putting it back.
 .
 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';
import {
  lstat,
  unlink,
} from 'node:fs/promises';

import {
  holderState,
  PLATFORM_ABSENT,
  sameOwnerRecord,
  type LockOwnerRecord,
} from './log-lock-owner.ts';
import {
  createExclusiveRecord,
  readOwnerRecord,
  readTakeoverRecord,
  takeDirectoryLock,
  takeoverPathFor,
} from './log-lock-records.ts';
import { removeJudgedEntry, } from './log-lock-removal.ts';

/**
 Module logger for lock inspection and reclaim decisions.
 */
const loggerForReclaim = tagged({ tag: 'cost-dismissal-log-lock-reclaim', },);

/**
 What one inspection found at a lock path.
 */
type LockInspection =
  | { readonly shape: 'absent'; }
    | {
      readonly shape: 'held';
      readonly owner?: LockOwnerRecord;
      readonly ino: number;
      readonly dev: number;
      readonly mtimeMs: number
    }
    | {
      readonly shape: 'gone';
      readonly owner?: LockOwnerRecord;
      readonly ino: number;
      readonly dev: number;
      readonly mtimeMs: number
    }
    | {
      readonly shape: 'unknown';
      readonly what: string
    };

/**
 One stat result, or the sentinel that no entry exists or it could not be read.

 @param path - path to inspect

 @param staleMs - age bound for an ownerless legacy directory

 @returns stat result with the lock's kind, inode, device and age fields, or the sentinel

 @example
 ```ts
 await lockStatOrAbsent('/state/shadow.jsonl.lock');
 ```
 */
async function lockStatOrAbsent(
  {
    path,
    staleMs,
  }: {
    readonly path: string;
    readonly staleMs: number;
  },
): Promise<LockInspection | {
  readonly shape: 'stats';
  readonly ino: number;
  readonly dev: number;
  readonly mtimeMs: number;
  readonly isDirectory: boolean;
  readonly isFile: boolean
}> {
  try {
    /**
     Metadata of the entry standing at the path.
     */
    const stats = await lstat(path,);
    return {
      shape: 'stats',
      ino: stats.ino,
      dev: stats.dev,
      mtimeMs: stats.mtimeMs,
      isDirectory: stats.isDirectory(),
      isFile: stats.isFile(),
    };
  } catch (error) {
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },)) return { shape: 'absent', };
    return {
      shape: 'unknown',
      what: `could not stat ${path} with stale bound ${String(staleMs,)}: ${String(error,)}`,
    };
  }
}

/**
 Inspects a lock directory and judges whether its holder is alive, proven gone, or unknown.

 @param lockPath - lock path to inspect

 @param staleMs - age bound for ownerless legacy directories

 @returns what is there and whether it may be taken over

 @example
 ```ts
 await inspectLock({ lockPath: '/state/shadow.jsonl.lock', staleMs: 5_000 });
 ```
 */
async function inspectLock(
  {
    lockPath,
    staleMs,
  }: {
    readonly lockPath: string;
    readonly staleMs: number;
  },
): Promise<LockInspection> {
  /**
   Metadata of the lock path, or a reason it could not be read.
   */
  const inspected = await lockStatOrAbsent({
    path: lockPath,
    staleMs,
  },);
  if (inspected.shape !== 'stats') return inspected;
  if (!inspected.isDirectory) {
    return {
      shape: 'unknown',
      what: 'an entry that is not a lock directory',
    };
  }
  /**
   Owner record inside the lock directory, or the absent sentinel.
   */
  const owner = await readOwnerRecord(lockPath,);
  if (owner === PLATFORM_ABSENT) {
    /**
     Age of the ownerless directory in milliseconds.
     */
    const ownerlessAge = Date.now() - inspected.mtimeMs;
    if (ownerlessAge > staleMs) {
      return {
        shape: 'gone',
        ino: inspected.ino,
        dev: inspected.dev,
        mtimeMs: inspected.mtimeMs,
      };
    }
    return {
      shape: 'held',
      ino: inspected.ino,
      dev: inspected.dev,
      mtimeMs: inspected.mtimeMs,
    };
  }
  /**
   What this process can tell about the recorded holder.
   */
  const state = await holderState(owner,);
  if (state === 'unknown') {
    return {
      shape: 'unknown',
      what: 'a lock record whose holder cannot be judged from here',
    };
  }
  return {
    shape: state === 'gone' ? 'gone' : 'held',
    owner,
    ino: inspected.ino,
    dev: inspected.dev,
    mtimeMs: inspected.mtimeMs,
  };
}

/**
 Inspects a takeover record file and judges whether its owner is alive or gone.

 @param takeoverPath - takeover record path to inspect

 @returns what is there and whether it may be cleared

 @example
 ```ts
 await inspectTakeover({ takeoverPath });
 ```
 */
async function inspectTakeover(
  {
    takeoverPath,
  }: {
    readonly takeoverPath: string;
  },
): Promise<LockInspection> {
  /**
   Metadata of the takeover path, or a reason it could not be read.
   */
  const inspected = await lockStatOrAbsent({
    path: takeoverPath,
    staleMs: 0,
  },);
  if (inspected.shape !== 'stats') return inspected;
  if (!inspected.isFile) {
    return {
      shape: 'unknown',
      what: 'a takeover record that is not a file',
    };
  }
  /**
   Owner record of the takeover file, or the absent sentinel.
   */
  const owner = await readTakeoverRecord(takeoverPath,);
  if (owner === PLATFORM_ABSENT) {
    return {
      shape: 'unknown',
      what: 'a takeover record whose bytes are not an owner record',
    };
  }
  /**
   What this process can tell about the takeover record's holder.
   */
  const state = await holderState(owner,);
  if (state === 'unknown') {
    return {
      shape: 'unknown',
      what: 'a takeover record whose holder cannot be judged from here',
    };
  }
  return {
    shape: state === 'gone' ? 'gone' : 'held',
    owner,
    ino: inspected.ino,
    dev: inspected.dev,
    mtimeMs: inspected.mtimeMs,
  };
}

/**
 Claims the right to take one dead lock over, so two takers cannot both replace it.

 @param takeoverPath - arbitration record path

 @param lockPath - lock path being taken over

 @param owner - taker's record

 @returns whether this caller may proceed with the takeover

 @example
 ```ts
 await claimTakeover({ takeoverPath, lockPath, owner });
 ```
 */
async function claimTakeover(
  {
    takeoverPath,
    lockPath,
    owner,
  }: {
    readonly takeoverPath: string;
    readonly lockPath: string;
    readonly owner: LockOwnerRecord;
  },
): Promise<boolean> {
  if (await createExclusiveRecord({
    path: takeoverPath,
    owner,
  },)) return true;
  /**
   Inspection of the takeover record another caller left.
   */
  const existing = await inspectTakeover({ takeoverPath, },);
  if (existing.shape === 'absent') return false;
  if (existing.shape === 'held') return false;
  if (existing.shape !== 'gone') {
    loggerForReclaim.warn(`takeover record for ${lockPath} cannot be judged: ${existing.what}`,);
    return false;
  }
  if (existing.owner === undefined) return false;
  /**
   Whether the dead takeover record was cleared.
   */
  const cleared = await removeJudgedEntry({
    path: takeoverPath,
    kind: 'takeover',
    expected: existing,
  },);
  if (!cleared) return false;
  return await createExclusiveRecord({
    path: takeoverPath,
    owner,
  },);
}

/**
 Drops the takeover record this caller wrote once the lock it arbitrated is settled.

 @param takeoverPath - arbitration record path

 @param owner - this taker's record

 @example
 ```ts
 await dropTakeover({ takeoverPath, owner });
 ```
 */
async function dropTakeover(
  {
    takeoverPath,
    owner,
  }: {
    readonly takeoverPath: string;
    readonly owner: LockOwnerRecord;
  },
): Promise<void> {
  /**
   Owner record now standing at the takeover path.
   */
  const current = await readTakeoverRecord(takeoverPath,);
  if (!sameOwnerRecord({
    left: current,
    right: owner,
  },)) return;
  try {
    await unlink(takeoverPath,);
  } catch (error) {
    loggerForReclaim.debug(`takeover record ${takeoverPath} was not removed: ${String(error,)}`,);
  }
}

/**
 Replaces one lock whose holder is proven gone, under the takeover record that
 makes this caller the only one attempting it.

 @param lockPath - lock path to take over

 @param inspection - inspection that proved the holder gone

 @param owner - taker's record

 @param staleMs - age bound for ownerless legacy directories

 @returns whether the takeover landed and now holds the lock

 @example
 ```ts
 await takeOver({ lockPath, inspection, owner, staleMs });
 ```
 */
async function takeOver(
  {
    lockPath,
    inspection,
    owner,
    staleMs,
  }: {
    readonly lockPath: string;
    readonly inspection: {
      readonly shape: 'gone';
      readonly owner?: LockOwnerRecord;
      readonly ino: number;
      readonly dev: number;
      readonly mtimeMs: number
    };
    readonly owner: LockOwnerRecord;
    readonly staleMs: number;
  },
): Promise<boolean> {
  /**
   Arbitration record path for this takeover.
   */
  const takeoverPath = takeoverPathFor(lockPath,);
  if (!(await claimTakeover({
    takeoverPath,
    lockPath,
    owner,
  },))) return false;
  /**
   Disposable that drops this taker's takeover record when the take settles.
   */
  await using _releaseTakeover: AsyncDisposable = {
    async [Symbol.asyncDispose]() {
      await dropTakeover({
        takeoverPath,
        owner,
      },);
    },
  };
  /**
   Fresh inspection of the lock path after claiming the takeover.
   */
  const current = await inspectLock({
    lockPath,
    staleMs,
  },);
  if (current.shape !== 'gone') return false;
  if ((current.ino !== inspection.ino) || (current.dev !== inspection.dev)
    || (current.mtimeMs !== inspection.mtimeMs))
    return false;
  /**
   Owner record of the freshly inspected lock, or the absent sentinel.
   */
  const currentOwner = current.owner ?? PLATFORM_ABSENT;
  /**
   Owner record the first inspection judged gone, or the absent sentinel.
   */
  const judgedOwner = inspection.owner ?? PLATFORM_ABSENT;
  if (!sameOwnerRecord({
    left: currentOwner,
    right: judgedOwner,
  },)) return false;
  if (!(await removeJudgedEntry({
    path: lockPath,
    kind: 'lock',
    expected: current,
  },))) return false;
  return await takeDirectoryLock({
    lockPath,
    owner,
  },);
}

export type { LockInspection, };

export {
  inspectLock,
  inspectTakeover,
  takeOver,
};
