/**
 Waits in a test until a process that was ended is gone.

 The system keeps an ended process for a moment, until the one above it has taken its answer, so asking once right after
 the end is right on an idle machine and wrong on a busy one.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

/**
 Longest a wait may take before the case gives up.
 */
const LAST_RESORT_MILLISECONDS = 120_000;

/**
 Pause between two looks.
 */
const LOOK_INTERVAL_MILLISECONDS = 50;

/**
 Waits for a process to be gone.

 @param pid - its number

 @returns whether it went before the last resort

 @example
 ```ts
 expect(await waitUntilProcessIsGone(holder,),).toBe(true,);
 ```
 */
export async function waitUntilProcessIsGone(pid: number,): Promise<boolean> {
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MILLISECONDS;
  while (Date.now() < deadline) {
    try {
      process.kill(
        pid,
        0,
      );
    }
    catch (error) {
      if (
        Error.isError(error,)
          && ('code' in error)
          && (error.code === 'ESRCH')
      ) return true;
      throw error;
    }
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    await delay(LOOK_INTERVAL_MILLISECONDS,);
  }
  return false;
}
