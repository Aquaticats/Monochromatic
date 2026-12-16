/**
 Waiting, bounded, for the record another start is writing to become the files on disk, so a start that met a build in flight starts
 on what that build left rather than on what was there before it.

 Every start of a batch asks `./bringing-the-drivers-built-files-up-to-date.ts` whether this package's built files are the ones the
 checkout's commit produces, and a build already running is what a start meets after a merge two starts saw at once. The wait is the same
 shape the plugin refresh waits with: the record and the built files are read again after a short pause, and the bound is
 `CLAIM_WAIT_SECONDS` unless the caller names its own.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';
import {
  type DriversBuiltFilesRecord,
  DRIVERS_BUILT_FILES_STAMP_FILE_NAME,
  isCurrent,
  printsIn,
} from './the-drivers-built-files.ts';
import { stampIn, } from './the-record-and-the-claim-of-a-pi-plugins-refresh.ts';

/**
 How long between two looks at the record another start is writing, which is a question of a file and costs one read of a small folder.
 */
const LOOK_AGAIN_MILLISECONDS = 100;

/**
 The wait between two looks at another start's record.

 @example
 ```ts
 await waitBetweenTheLooks();
 ```
 */
export async function waitBetweenTheLooks(): Promise<void> {
  await wait(LOOK_AGAIN_MILLISECONDS,);
}

/**
 Waits, bounded, for the record another start is writing to become the files on disk.

 @param checkoutFolder - the checkout the other start is building

 @param head - the commit both starts want the files at

 @param builtFolder - the folder both builds write

 @param waitBetweenLooks - how the wait between two looks is made

 @param claimWaitMilliseconds - how long this start waits

 @returns whether the files on disk are the commit's before the bound ran out

 @example
 ```ts
 const built = await waitForAnotherStartsBuild({ checkoutFolder: '/repo', head, builtFolder: '/repo/p/dist/final/node', waitBetweenLooks, claimWaitMilliseconds: 0, });
 ```
 */
export async function waitForAnotherStartsBuild({
  checkoutFolder,
  head,
  builtFolder,
  waitBetweenLooks,
  claimWaitMilliseconds,
}: {
  readonly checkoutFolder: string;
  readonly head: string;
  readonly builtFolder: string;
  readonly waitBetweenLooks: () => Promise<void>;
  readonly claimWaitMilliseconds: number;
},): Promise<boolean> {
  /**
   When this start stops waiting for the other one.
   */
  const deadline = Date.now() + claimWaitMilliseconds;
  /**
   How many looks fit before that instant, so the loop says of itself when it ends.
   */
  const looks = Math.max(
    1,
    Math.ceil(claimWaitMilliseconds / LOOK_AGAIN_MILLISECONDS),
  );
  for (let look = 0; look < looks; look += 1) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a look, then one wait, then the next look is the whole point: the other start's answer is a file this one reads again after waiting; see doc/lint/sequential-awaits.md
    await waitBetweenLooks();
    /* oxlint-disable eslint/no-await-in-loop -- the look itself is the record and the built files, and the second answers what the first said; see doc/lint/sequential-awaits.md */
    /**
     What the checkout's record says now.
     */
    const record: DriversBuiltFilesRecord = await stampIn({
      mainCheckout: checkoutFolder,
      file: DRIVERS_BUILT_FILES_STAMP_FILE_NAME,
    },);
    /**
     What the built files hold now.
     */
    const prints = await printsIn({ builtFolder, },);
    /* oxlint-enable eslint/no-await-in-loop */
    if (isCurrent({
      record,
      head,
      prints,
    },)) {
      return true;
    }
    if (Date.now() >= deadline) {
      break;
    }
  }
  return false;
}
