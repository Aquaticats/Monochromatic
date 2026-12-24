/**
 One local dev-tools bake per image at a time: a lock file claimed by an
 exclusive create, released by its owner, and reclaimed when the process that
 took it is gone.

 The local dev-tools writers (Windows and Ubuntu template bakes, and the Podman
 image build) share this module. An exclusive create (`O_EXCL`) is the claim, so
 a second bake does not wait and no second lock is needed (rule `NLK`).

 @module
 */

import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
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
 Start of the lock file name one template bake holds.
 */
const LOCK_FILE_PREFIX = '.dev-tools-template-bake-';

/**
 Ending of the lock file name one template bake holds.
 */
const LOCK_FILE_SUFFIX = '.lock';

/**
 Most claim attempts made when a stale lock is found: one claim, and one retry
 after removing a lock whose owner is gone.
 */
const CLAIM_ATTEMPTS = 2;

/**
 Milliseconds between checks while update waits for another bake of its image
 to release the lock; half a second keeps a waiting update cheap.
 */
const CLAIM_WAIT_POLL_MS = 500;

//endregion Constants

//region Shapes

/**
 What one lock file records about its holder.

 @example
 ```ts
 const holder: DevToolsTemplateBakeLockHolder = { image: 'windows', ownerPid: 1234, startedAtMs: 1_700_000_000_000 };
 ```
 */
export type DevToolsTemplateBakeLockHolder = {
  /**
   Image whose template the bake makes.
   */
  readonly image: string;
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
 The answer to one attempt to claim a template bake lock.

 @example
 ```ts
 const claim = await claimDevToolsTemplateBake({ directory: imagesDir, image: 'windows', nowMs: Date.now() });
 ```
 */
export type DevToolsTemplateBakeClaim =
  | {
    /**
     This caller holds the lock and must release it when its bake ends.
     */
    readonly [Symbol.asyncDispose]: () => Promise<void>;
    /**
     This caller holds the lock and must release it when its bake ends.
     */
    readonly claimed: true;
    /**
     Removes the lock file when this caller still holds it.
     */
    readonly release: () => Promise<void>;
  }
    | {
      /**
       Nothing to release; lets a caller hold either answer with `await using`.
       */
      readonly [Symbol.asyncDispose]: () => Promise<void>;
      /**
       Another bake already holds this image's lock.
       */
      readonly claimed: false;
      /**
       What the standing lock file records, when it could be read.
       */
      readonly holder?: DevToolsTemplateBakeLockHolder;
    };

//endregion Shapes

//region Helpers

/**
 Path of one image's template bake lock file under a directory.

 @param image - image name, such as `windows`

 @param directory - folder the lock file lives in

 @returns the lock file path

 @example
 ```ts
 devToolsTemplateBakeLockPath({ directory: '/cache/mvm/images', image: 'windows' });
 // '/cache/mvm/images/.dev-tools-template-bake-windows.lock'
 ```
 */
export function devToolsTemplateBakeLockPath({
  directory,
  image,
}: {
  readonly directory: string;
  readonly image: string;
},): string {
  return join(
    directory,
    `${LOCK_FILE_PREFIX}${image}${LOCK_FILE_SUFFIX}`,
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
export function isProcessAlive(pid: number,): boolean {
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
function isHolder(value: unknown,): value is DevToolsTemplateBakeLockHolder {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (!('image' in value))
    return false;
  if (!('ownerPid' in value))
    return false;
  if (!('startedAtMs' in value))
    return false;
  if ((typeof value.image) !== 'string')
    return false;
  if ((typeof value.ownerPid) !== 'number')
    return false;
  return (typeof value.startedAtMs) === 'number';
}

/**
 Releases a held lock when the lock file still records this holder.

 @param lockPath - lock file path

 @param record - holder record this claim wrote

 @param rl - logger the read reports through

 @example
 ```ts
 await releaseDevToolsTemplateBakeLock({ lockPath, record, rl });
 ```
 */
async function releaseDevToolsTemplateBakeLock({
  lockPath,
  record,
  rl,
}: {
  readonly lockPath: string;
  readonly record: DevToolsTemplateBakeLockHolder;
  readonly rl: { readonly debug: (message: string,) => void; };
},): Promise<void> {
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
}

/**
 Does nothing, for a claim that was refused and has no lock to release.

 @example
 ```ts
 await nothingToRelease();
 ```
 */
function nothingToRelease(): Promise<void> {
  return Promise.resolve();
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
},): Promise<{ readonly holder?: DevToolsTemplateBakeLockHolder; }> {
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
    rl.debug(`the dev-tools template bake lock ${lockPath} holds no readable record; treating it as held`,);
    return {};
  }
  catch (error: unknown) {
    rl.debug(`the dev-tools template bake lock ${lockPath} could not be read: ${String(error)}`,);
    return {};
  }
}

//endregion Helpers

//region Claim and release

/**
 Claims one image's template bake lock if no live bake holds it, reclaiming a
 lock whose owning process is gone.

 @param directory - folder the lock file lives in

 @param image - image name the lock is per

 @param nowMs - current time in milliseconds since the Unix epoch

 @param ownerPid - process number recorded as owner, defaulting to this process

 @returns the claim and, when claimed, the release to call when the bake ends

 @throws Error when the directory cannot be made or the lock file cannot be written for another reason

 @example
 ```ts
 const claim = await claimDevToolsTemplateBake({ directory, image: 'windows', nowMs: Date.now() });
 if (claim.claimed) await claim.release();
 ```
 */
export async function claimDevToolsTemplateBake({
  directory,
  image,
  nowMs,
  ownerPid = process.pid,
}: {
  readonly directory: string;
  readonly image: string;
  readonly nowMs: number;
  readonly ownerPid?: number;
},): Promise<DevToolsTemplateBakeClaim> {
  /**
   Logger scoped to the claim so lock conflicts are attributable.
   */
  const rl = tagged({
    tag: claimDevToolsTemplateBake.name,
    l,
  },);
  await mkdir(
    directory,
    { recursive: true, },
  );
  /**
   Path of this image's lock file.
   */
  const lockPath = devToolsTemplateBakeLockPath({
    directory,
    image,
  },);
  /**
   Record written into the lock file for this caller.
   */
  const record: DevToolsTemplateBakeLockHolder = {
    image,
    ownerPid,
    startedAtMs: nowMs,
  };
  for (let attempt = 0; attempt < CLAIM_ATTEMPTS; attempt += 1) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one claim attempt after the other
      await writeFile(
        lockPath,
        JSON.stringify(record,),
        { flag: 'wx', },
      );
      return {
        [Symbol.asyncDispose](): Promise<void> {
          return releaseDevToolsTemplateBakeLock({
            lockPath,
            record,
            rl,
          },);
        },
        claimed: true,
        release(): Promise<void> {
          return releaseDevToolsTemplateBakeLock({
            lockPath,
            record,
            rl,
          },);
        },
      };
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      if (!('code' in error))
        throw error;
      if (error.code !== 'EEXIST')
        throw error;
      /**
       Holder the standing lock names, when readable.
       */
      // oxlint-disable-next-line no-await-in-loop -- one read after the refused exclusive create
      const { holder } = await readLockHolder({
        lockPath,
        rl,
      },);
      if ((holder !== undefined) && (!isProcessAlive(holder.ownerPid,))) {
        rl.debug(`removing a stale dev-tools template bake lock held by process ${String(holder.ownerPid,)}`,);
        // oxlint-disable-next-line no-await-in-loop -- one retry removes the stale lock
        await rm(
          lockPath,
          { force: true, },
        );
        continue;
      }
      rl.debug(`another dev-tools template bake holds ${lockPath}`,);
      return {
        [Symbol.asyncDispose]: nothingToRelease,
        claimed: false,
        ...((holder === undefined) ? {} : { holder, }),
      };
    }
  }
  return {
    [Symbol.asyncDispose]: nothingToRelease,
    claimed: false,
  };
}

/**
 Claims one image's bake lock, waiting until another live bake releases it.

 @param directory - folder the lock file lives in

 @param image - image name the lock is per

 @returns the held claim, disposed when its bake ends

 @throws Error when the directory cannot be made or the lock file cannot be written for another reason

 @example
 ```ts
 await using claim = await waitForDevToolsTemplateBake({ directory, image: 'windows' });
 ```
 */
export async function waitForDevToolsTemplateBake({
  directory,
  image,
}: {
  readonly directory: string;
  readonly image: string;
},): Promise<Extract<DevToolsTemplateBakeClaim, { readonly claimed: true; }>> {
  for (;;) {
    // oxlint-disable-next-line no-await-in-loop -- polls until the running bake releases the lock
    const claim = await claimDevToolsTemplateBake({
      directory,
      image,
      nowMs: Date.now(),
    },);
    if (claim.claimed)
      return claim;
    // oxlint-disable-next-line no-await-in-loop -- short wait before asking for the lock again
    await wait(CLAIM_WAIT_POLL_MS,);
  }
}

//endregion Claim and release
