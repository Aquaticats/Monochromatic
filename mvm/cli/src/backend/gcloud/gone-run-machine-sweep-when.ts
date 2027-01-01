/**
 When the Google Cloud gone-run machine sweep is due: at most once in ten
 minutes for one data folder, decided by the time of a small stamp file before
 any worker process starts.

 The ten minutes and its reason are the owner's: a machine left standing ten
 more minutes costs a sixth of its hourly price, which is cents, while a sweep
 on every command keeps this computer's disk busy for nothing. A stamp claimed
 under an atomic lock lets two commands at the same moment start one sweep.

 @module
 */

import {
  mkdir,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';

import { providerRecordsDir, } from '../provider-records.ts';
import {
  acquireRunCommitLock,
  RunCommitMachineBusyError,
} from '../run-commit/run-commit-lock.ts';
import { RUN_SWEEP_LOCK_DIRECTORY_NAME, } from '../run-owned-machines.ts';

//region Constants

/**
 Minutes between two Google Cloud gone-run machine sweeps for one data folder.
 */
const SWEEP_INTERVAL_MINUTES = 10;

/**
 Shortest time between two sweeps: ten minutes; a machine standing ten more
 minutes costs a sixth of its hourly price, which is cents.
 */
export const GCLOUD_GONE_RUN_SWEEP_INTERVAL_MS: number =
  SWEEP_INTERVAL_MINUTES * MS_PER_MINUTE;

/**
 Small file whose modification time records the last sweep decision.
 */
export const GCLOUD_GONE_RUN_SWEEP_STAMP_FILE = 'gcloud-gone-run-sweep-at';

/**
 Lock name that keeps two commands from starting one sweep at the same moment.
 */
const GCLOUD_GONE_RUN_SWEEP_CLAIM_LOCK = 'claim-gcloud-gone-run';

/**
 Sentinal answering that another command holds the claim lock now.
 */
const NO_CLAIM: unique symbol = Symbol('another command holds the sweep claim');

//endregion Constants

//region Timing

/**
 Folder holding the sweep stamp.

 @returns folder path

 @example
 ```ts
 gcloudGoneRunSweepStampPath();
 ```
 */
export function gcloudGoneRunSweepStampPath(): string {
  return join(
    providerRecordsDir(),
    GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  );
}

/**
 Whether the stamp file stands no older than the sweep interval.

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns whether the last sweep decision is still fresh
 */
async function stampIsFresh(nowMs: number,): Promise<boolean> {
  try {
    /**
     Stat of the stamp file.
     */
    const stamp = await stat(gcloudGoneRunSweepStampPath(),);
    return (nowMs - stamp.mtimeMs) < GCLOUD_GONE_RUN_SWEEP_INTERVAL_MS;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Decides whether this command starts a sweep now, updates the stamp when it
 does, and answers whether a sweep is due. Two commands at the same moment
 start one sweep: the loser of the claim lock starts none.

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns whether a worker may start

 @example
 ```ts
 if (await gcloudGoneRunSweepIsDue()) startGcloudGoneRunMachineSweep();
 ```
 */
export async function gcloudGoneRunSweepIsDue({
  nowMs = Date.now(),
}: {
  readonly nowMs?: number;
} = {},): Promise<boolean> {
  if (await stampIsFresh(nowMs,))
    return false;
  /**
   Folder this data folder's provider records and sweep locks live in.
   */
  const directory = providerRecordsDir();
  await mkdir(
    directory,
    {
      mode: 0o700,
      recursive: true,
    },
  );
  /**
   Claim lock held while deciding and touching the stamp, or the sentinel when
   another command is deciding now.
   */
  const claim = await (async function claimed(): Promise<
    Awaited<ReturnType<typeof acquireRunCommitLock>> | typeof NO_CLAIM
    > {
    try {
      return await acquireRunCommitLock({
        lockDirectory: join(
          directory,
          RUN_SWEEP_LOCK_DIRECTORY_NAME,
        ),
        name: GCLOUD_GONE_RUN_SWEEP_CLAIM_LOCK,
      },);
    }
    catch (error: unknown) {
      if (error instanceof RunCommitMachineBusyError)
        return NO_CLAIM;
      throw error;
    }
  })();
  if ((typeof claim) === 'symbol')
    return false;
  /**
   Held claim lock, let go once the stamp is written.
   */
  await using _claim = claim;
  if (await stampIsFresh(Date.now(),))
    return false;
  await writeFile(
    gcloudGoneRunSweepStampPath(),
    '',
    { mode: 0o600, },
  );
  return true;
}

//endregion Timing
