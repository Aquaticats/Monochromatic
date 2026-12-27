/**
 Waits for one of several logcat lines the app writes, so an Android capture can wait for a dialog that logs one line
 when its facts are ready and another while a slow drive is being read.

 @example
 ```ts
 import { waitForAnyLog, } from './log-wait.ts';

 await waitForAnyLog({ adb, markers: ['file details shown', 'file details reading'], sessionLabel: 'fold-cover-light', timeoutMs: 180_000, },);
 ```

 @packageDocumentation
 */

import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pollUntilDeadline, } from '@monochromatic-dev/music-player-desktop-e2e/ts/poll.ts';

import {
  type AdbTarget,
  adbShell,
} from './driver.ts';
import { LABEL_POLL_MS, } from './paths.ts';

/**
 How many last lines of logcat a timeout message quotes.
 */
const LOG_TAIL_LINES = 20;

/**
 Waits for any one of several lines the app writes to logcat.

 @param adb - the target that reaches the emulator

 @param markers - texts any line of the log may hold

 @param sessionLabel - the session's label, which a failure names

 @param timeoutMs - how long the log is polled

 @throws CheckFailureError when none of the lines arrives in time

 @example
 ```ts
 await waitForAnyLog({ adb, markers: ['file details shown', 'file details reading'], sessionLabel: 'fold-cover-light', timeoutMs: 180_000, },);
 ```
 */
export async function waitForAnyLog(
  {
    adb,
    markers,
    sessionLabel,
    timeoutMs,
  }: {
    readonly adb: AdbTarget;
    readonly markers: readonly string[];
    readonly sessionLabel: string;
    readonly timeoutMs: number;
  },
): Promise<void> {
  /**
   The last log read, quoted in a timeout message.
   */
  let log = '';
  /**
   One look at the guest's logcat for any marker.

   @returns whether one marker is there
   */
  async function look(): Promise<boolean> {
    log = await adbShell({
      target: adb,
      args: [
        'logcat',
        '-d',
      ],
    },);
    return markers.some(function matches(marker,): boolean {
      return log.includes(marker,);
    },);
  }
  /**
   Whether one marker arrived in time.
   */
  const arrived = await pollUntilDeadline({
    timeoutMs,
    intervalMs: LABEL_POLL_MS,
    check: look,
  },);
  if (arrived)
    return;
  throw new CheckFailureError(
    `session ${sessionLabel}: logcat held none of "${markers.join('", "',)}" within ${String(timeoutMs,)} ms; its `
      + `last lines:\n${log.split('\n',).slice(-LOG_TAIL_LINES,).join('\n',)}`,
  );
}
