/**
 Waits for one logcat line the app writes, so an Android capture can wait for a dialog's facts before taking a picture.

 @example
 ```ts
 import { waitForLog, } from './log-wait.ts';

 await waitForLog({ adb, marker: 'file details shown', sessionLabel: 'fold-cover-light', timeoutMs: 180_000, },);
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
 Waits for one line the app writes to logcat.

 @param adb - the target that reaches the emulator

 @param marker - text the log line must hold

 @param sessionLabel - the session's label, which a failure names

 @param timeoutMs - how long the log is polled

 @throws CheckFailureError when the line does not arrive in time

 @example
 ```ts
 await waitForLog({ adb, marker: 'file details shown', sessionLabel: 'fold-cover-light', timeoutMs: 180_000, },);
 ```
 */
export async function waitForLog(
  {
    adb,
    marker,
    sessionLabel,
    timeoutMs,
  }: {
    readonly adb: AdbTarget;
    readonly marker: string;
    readonly sessionLabel: string;
    readonly timeoutMs: number;
  },
): Promise<void> {
  /**
   The last log read, quoted in a timeout message.
   */
  const latest = { text: '', };
  /**
   One look at the guest's logcat for the marker.

   @returns whether the marker is there
   */
  async function look(): Promise<boolean> {
    latest.text = await adbShell({
      target: adb,
      args: [
        'logcat',
        '-d',
      ],
    },);
    return latest.text
      .includes(marker,);
  }
  /**
   Whether the marker arrived in time.
   */
  const arrived = await pollUntilDeadline({
    timeoutMs,
    intervalMs: LABEL_POLL_MS,
    check: look,
  },);
  if (arrived)
    return;
  throw new CheckFailureError(
    `session ${sessionLabel}: logcat held no "${marker}" within ${String(timeoutMs,)} ms; its last lines:\n${
      latest.text
        .split('\n',)
        .slice(-LOG_TAIL_LINES,)
        .join('\n',)
    }`,
  );
}
