/**
 Waiting until a container provider's listing has dropped a machine for a
 settled number of reads in a row.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

//region Waiting

/**
 Waits until `check` reports the machine gone `settledReads` times in a row,
 an interval apart.

 @param check - reads one provider listing and answers whether the machine still stands

 @param intervalMs - milliseconds between two reads

 @param settledReads - how many reads in a row must find it gone

 @example
 ```ts
 await waitUntilGone({ check: async () => false, intervalMs: 1, settledReads: 2 });
 ```
 */
export async function waitUntilGone({
  check,
  intervalMs,
  settledReads,
}: {
  readonly check: () => Promise<boolean>;
  readonly intervalMs: number;
  readonly settledReads: number;
},): Promise<void> {
  await (async function poll(): Promise<void> {
    /**
     Consecutive reads that found the machine gone.
     */
    let goneReads = 0;
    for (;;) {
      // oxlint-disable-next-line no-await-in-loop -- one bounded poll waits for the provider listing to drop the machine
      const standing = await check();
      if (standing) {
        goneReads = 0;
      }
      else {
        goneReads += 1;
        if (goneReads >= settledReads)
          return;
      }
      // oxlint-disable-next-line no-await-in-loop -- interval between two reads
      await wait(intervalMs,);
    }
  })();
}

//endregion Waiting
