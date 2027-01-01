/**
 Waiting until a container provider's listing has dropped a machine for a
 settled number of reads in a row.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

//region Waiting

/**
 Waits until `check` reports the machine gone `settledReads` times in a row,
 an interval apart, and ends after `timeoutMs` when that never happens.

 @param check - reads one provider listing and answers whether the machine still stands

 @param intervalMs - milliseconds between two reads

 @param machine - full name the failure gives the machine

 @param remedy - sentence of the failure saying what may still stand and how to look and end it

 @param settledReads - how many reads in a row must find it gone

 @param timeoutMs - milliseconds after which a wait without that confirmation ends

 @throws Error naming the machine, what the last read showed and the remedy when `timeoutMs` pass unconfirmed

 @example
 ```ts
 await waitUntilGone({ check: async () => false, intervalMs: 1, machine: 'mvm-dev', remedy: 'List it again.', settledReads: 2, timeoutMs: 1_000 });
 ```
 */
export async function waitUntilGone({
  check,
  intervalMs,
  machine,
  remedy,
  settledReads,
  timeoutMs,
}: {
  readonly check: () => Promise<boolean>;
  readonly intervalMs: number;
  readonly machine: string;
  readonly remedy: string;
  readonly settledReads: number;
  readonly timeoutMs: number;
},): Promise<void> {
  /**
   Moment the wait ends, on a clock no time change moves.
   */
  const deadline = performance.now() + timeoutMs;
  await (async function poll(): Promise<void> {
    /**
     Consecutive reads that found the machine gone.
     */
    let goneReads = 0;
    /**
     What the last read showed, in the words of the failure.
     */
    let reason = `the listing gave no confirming answer within ${String(timeoutMs,)}ms`;
    while (performance.now() < deadline) {
      /**
       Whether this read still found the machine.
       */
      // oxlint-disable-next-line no-await-in-loop -- each read follows the interval after the one before it
      const standing = await check();
      goneReads = standing ? 0 : goneReads + 1;
      if (goneReads >= settledReads)
        return;
      reason = standing
        ? `the listing still showed it after ${String(timeoutMs,)}ms`
        : `the listing gave no confirming answer within ${String(timeoutMs,)}ms`;
      // oxlint-disable-next-line no-await-in-loop -- interval between two reads
      await wait(intervalMs,);
    }
    throw new Error(`the destroy of ${machine} did not confirm it gone: ${reason}. ${remedy}`,);
  })();
}

//endregion Waiting
