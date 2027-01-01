/**
 The provider-neutral rule keeping one dev-tools image bake per cloud backend at
 a time: a lock file claimed by an exclusive create, released by its owner, and
 reclaimed when the process that took it is gone.

 The lock holds no provider call and names no provider: a backend passes its
 own name and directory, so Beam and every cloud backend share the rule. An
 exclusive create (`O_EXCL`) is the claim, so no second lock or wait is needed
 (rule `NLK`).

 @module
 */

import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Suffix and prefix of the lock file one backend's bake holds.
 */
const LOCK_FILE_PREFIX = 'stored-image-bake-';

/**
 Suffix of the lock file one backend's bake holds.
 */
const LOCK_FILE_SUFFIX = '.lock';

/**
 Most claim attempts made when a stale lock is found: one claim, and one retry
 after removing a lock whose owner is gone.
 */
const CLAIM_ATTEMPTS = 2;

//endregion Constants

//region Shapes

/**
 What one lock file records about its holder.

 @example
 ```ts
 const holder: StoredImageBakeLockHolder = { backend: 'gcloud', ownerPid: 1234, startedAtMs: 1_700_000_000_000 };
 ```
 */
export type StoredImageBakeLockHolder = {
  /**
   Backend the bake runs for.
   */
  readonly backend: string;
  /**
   Process that took the lock.
   */
  readonly ownerPid: number;
  /**
   Time the lock was taken, in milliseconds since the Unix epoch.
   */
  readonly startedAtMs: number;
};

/**
 The answer to one attempt to claim a backend's bake lock.

 @example
 ```ts
 const claim = await claimStoredImageBake({ backend: 'gcloud', directory, nowMs });
 ```
 */
export type StoredImageBakeClaim =
  | {
    /**
     This caller holds the lock and must release it when its bake ends.
     */
    readonly claimed: true;
    /**
     Path of the lock file held.
     */
    readonly lockPath: string;
    /**
     Removes the lock file when this caller still holds it.
     */
    readonly release: () => Promise<void>;
  }
    | {
      /**
       Another bake already holds this backend's lock.
       */
      readonly claimed: false;
      /**
       What the standing lock file records, when it could be read.
       */
      readonly holder?: StoredImageBakeLockHolder;
    };

//endregion Shapes

//region Helpers

/**
 Path of one backend's bake lock file under a directory.

 @param backend - backend name, such as `gcloud`

 @param directory - folder the backend keeps its own files in

 @returns the lock file path

 @example
 ```ts
 storedImageBakeLockPath({ backend: 'gcloud', directory: '/var/lib/mvm' });
 // '/var/lib/mvm/stored-image-bake-gcloud.lock'
 ```
 */
export function storedImageBakeLockPath({
  backend,
  directory,
}: {
  readonly backend: string;
  readonly directory: string;
},): string {
  return join(
    directory,
    `${LOCK_FILE_PREFIX}${backend}${LOCK_FILE_SUFFIX}`,
  );
}

/**
 Whether a process number still names a running process.

 @param pid - process number from a lock file

 @returns whether the process exists and is visible to this user

 @example
 ```ts
 isProcessAlive(process.pid); // true
 ```
 */
function isProcessAlive(pid: number,): boolean {
  if ((!Number.isInteger(pid,)) || (pid <= 0))
    return false;
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error: unknown) {
    // `EPERM` means the process exists but belongs to another user; `ESRCH` means it is gone.
    if (Error.isError(error,) && ('code' in error))
      return error.code === 'EPERM';
    return false;
  }
}

/**
 Whether a parsed JSON value has the shape of a lock record.

 @param value - parsed JSON value

 @returns whether the value is a lock holder record
 */
function isHolder(value: unknown,): value is StoredImageBakeLockHolder {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if ((!('backend' in value)) || (!('ownerPid' in value))
    || (!('startedAtMs' in value)))
    return false;
  return ((typeof value.backend) === 'string')
    && ((typeof value.ownerPid) === 'number')
    && ((typeof value.startedAtMs) === 'number');
}

/**
 Reads the holder of one lock file, or nothing when it cannot be read.

 @param lockPath - lock file path

 @param rl - logger the read reports through

 @returns the holder the lock records, absent when unreadable

 @example
 ```ts
 const { holder } = await readLockHolder({ lockPath, rl });
 ```
 */
async function readLockHolder({
  lockPath,
  rl,
}: {
  readonly lockPath: string;
  readonly rl: { readonly debug: (message: string,) => void; };
},): Promise<{ readonly holder?: StoredImageBakeLockHolder; }> {
  try {
    /**
     Parsed contents of the lock file.
     */
    const parsed: unknown = JSON.parse(await readFile(
      lockPath,
      'utf8',
    ),);
    if (isHolder(parsed,))
      return { holder: parsed, };
    rl.debug(`the stored-image bake lock ${lockPath} holds no readable record; treating it as held`,);
    return {};
  }
  catch (error: unknown) {
    rl.debug(`the stored-image bake lock ${lockPath} could not be read: ${String(error)}`,);
    return {};
  }
}

//endregion Helpers

//region Claim and release

/**
 Claims one backend's bake lock if no live bake holds it, reclaiming a lock
 whose owning process is gone.

 @param backend - backend name the lock is per

 @param directory - folder the backend keeps its own files in

 @param nowMs - current time in milliseconds since the Unix epoch

 @param ownerPid - process number recorded as owner, defaulting to this process

 @returns the claim and, when claimed, the release to call when the bake ends

 @throws Error when the directory cannot be made or the lock file cannot be written for another reason

 @example
 ```ts
 const claim = await claimStoredImageBake({ backend: 'gcloud', directory, nowMs: Date.now() });
 if (claim.claimed) await claim.release();
 ```
 */
export async function claimStoredImageBake({
  backend,
  directory,
  nowMs,
  ownerPid = process.pid,
}: {
  readonly backend: string;
  readonly directory: string;
  readonly nowMs: number;
  readonly ownerPid?: number;
},): Promise<StoredImageBakeClaim> {
  /**
   Logger scoped to the claim so lock conflicts are attributable.
   */
  const rl = tagged({
    tag: claimStoredImageBake.name,
    l,
  },);
  await mkdir(
    directory,
    { recursive: true, },
  );
  /**
   Path of this backend's lock file.
   */
  const lockPath = storedImageBakeLockPath({
    backend,
    directory,
  },);
  /**
   Record written into the lock file for this caller.
   */
  const record: StoredImageBakeLockHolder = {
    backend,
    ownerPid,
    startedAtMs: nowMs,
  };
  for (let attempt = 0; attempt < CLAIM_ATTEMPTS; attempt += 1) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one claim attempt at a time, returning on the first that succeeds
      await writeFile(
        lockPath,
        JSON.stringify(record,),
        { flag: 'wx', },
      );
      return {
        claimed: true,
        lockPath,
        async release(): Promise<void> {
          /**
           Holder record currently in the lock file.
           */
          const { holder } = await readLockHolder({
            lockPath,
            rl,
          },);
          if ((holder === undefined)
            || (holder.ownerPid !== record.ownerPid)
            || (holder.startedAtMs !== record.startedAtMs))
            return;
          await rm(
            lockPath,
            { force: true, },
          );
        },
      };
    }
    catch (error: unknown) {
      if ((!(Error.isError(error,))) || (!('code' in error))
        || (error.code !== 'EEXIST'))
        throw error;
      /**
       Holder the standing lock names, when readable.
       */
      // oxlint-disable-next-line no-await-in-loop -- one stale-lock read before deciding whether to reclaim it
      const { holder } = await readLockHolder({
        lockPath,
        rl,
      },);
      if ((holder !== undefined) && (!isProcessAlive(holder.ownerPid,))) {
        rl.debug(`removing a stale stored-image bake lock held by process ${String(holder.ownerPid,)}`,);
        // oxlint-disable-next-line no-await-in-loop -- removing the one stale lock before retrying the claim
        await rm(
          lockPath,
          { force: true, },
        );
        continue;
      }
      rl.debug(`another stored-image bake holds ${lockPath}`,);
      return {
        claimed: false,
        ...((holder === undefined) ? {} : { holder, }),
      };
    }
  }
  return { claimed: false, };
}

//endregion Claim and release
