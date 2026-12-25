/**
 Whether a disk belongs to a `run-commit` that is still going on this computer.

 A run creates its boot disk before the machine that uses it, so for that time no
 machine names the disk although nothing about it was left behind.

 @module
 */

import { isRunCommitLockHeld, } from '../run-commit/run-commit-lock.ts';
import {
  isRunCommitDiskOfThisHost,
  RUN_COMMIT_RUN_LABEL,
} from './run-commit-disk-owner.ts';
import type { GcloudDisk, } from './types.ts';

/**
 Whether a run of this data folder that still holds its lock made a disk.

 A disk of another computer or data folder is never one: its run cannot be
 looked up here.

 @param disk - disk read from the listing

 @param hostMark - mark of this data folder

 @param lockDirectory - folder of the run locks, defaulting to this data folder's own

 @returns whether the disk's run is still going here

 @example
 ```ts
 if (await isDiskOfALivingRun({ disk, hostMark }))
   continue;
 ```
 */
export async function isDiskOfALivingRun({
  disk,
  hostMark,
  lockDirectory,
}: {
  readonly disk: GcloudDisk;
  readonly hostMark: string;
  readonly lockDirectory?: string;
},): Promise<boolean> {
  /**
   Run the disk names, or empty text when it names none.
   */
  const runName = disk.labels[RUN_COMMIT_RUN_LABEL] ?? '';
  return (runName !== '')
    && isRunCommitDiskOfThisHost({
      disk,
      hostMark,
      runName,
    },)
    && (await isRunCommitLockHeld({
      name: runName,
      ...((lockDirectory === undefined) ? {} : { lockDirectory, }),
    },));
}
