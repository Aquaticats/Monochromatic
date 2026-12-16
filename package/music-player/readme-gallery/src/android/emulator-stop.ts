/**
 Ending one emulator the way the emulator skill records: `sync`, an eight-second wait, `sync`, then `adb emu kill`, and
 then waiting until the unit has gone.

 A unit that ignores the kill is stopped by its own name, which the skill allows for a unit the run started; the
 fallback is named in the log rather than passed over.

 @example
 ```ts
 import { stopUnit, } from './emulator-stop.ts';

 await stopUnit({ adb, unitName: 'readme-gallery-fold-emulator-1234', },);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pollUntilDeadline, } from '@monochromatic-dev/music-player-desktop-e2e/ts/poll.ts';

import {
  SHUTDOWN_SYNC_WAIT_MS,
  STOP_POLL_MS,
  STOP_TIMEOUT_MS,
} from './avd.ts';
import {
  type AdbTarget,
  adbRun,
  ADB_TIMEOUT_MS,
} from './driver.ts';

/**
 Ends one emulator the way the emulator skill records: `sync`, an eight-second wait, `sync`, then `adb emu kill`, and
 then waits until the unit has gone.

 @param adb - the target that reaches the emulator

 @param unitName - the unit that started it

 @throws CheckFailureError when the unit is still active after the bound

 @example
 ```ts
 await stopUnit({ adb, unitName: 'readme-gallery-fold-emulator-1234', },);
 ```
 */
export async function stopUnit(
  {
    adb,
    unitName,
  }: {
    readonly adb: AdbTarget;
    readonly unitName: string;
  },
): Promise<void> {
  /**
   Tagged logger naming the shutdown.
   */
  const rl = tagged({
    tag: stopUnit.name,
    l: logger,
  },);
  /**
   The first flush, which the emulator skill requires before the kill so nothing the guest wrote is lost.
   */
  await adbRun({
    target: adb,
    args: [
      'shell',
      'sync',
    ],
    timeoutMs: ADB_TIMEOUT_MS,
  },);
  await wait(SHUTDOWN_SYNC_WAIT_MS,);
  await adbRun({
    target: adb,
    args: [
      'shell',
      'sync',
    ],
    timeoutMs: ADB_TIMEOUT_MS,
  },);
  /**
   What the console answered the kill.
   */
  const killed = await adbRun({
    target: adb,
    args: [
      'emu',
      'kill',
    ],
    timeoutMs: ADB_TIMEOUT_MS,
  },);
  if (killed.status !== 0)
    rl.warn(`adb emu kill exited ${String(killed.status,)}: ${killed.stdout}${killed.stderr}`,);

  /**
   One look at whether the unit is still running.
   
   @returns whether the unit has gone
   */
  async function gone(): Promise<boolean> {
    /**
     What `systemctl` printed about the unit.
     */
    const state = await runCommand({
      command: 'systemctl',
      args: [
        '--user',
        '--no-ask-password',
        'is-active',
        unitName,
      ],
      timeoutMs: 20_000,
    },);
    return state.stdout
      .trim()
      !== 'active';
  }
  /**
   Whether the unit left inside the bound.
   */
  const stopped = await pollUntilDeadline({
    timeoutMs: STOP_TIMEOUT_MS,
    intervalMs: STOP_POLL_MS,
    check: gone,
  },);
  /**
   What the private adb server is left as: stopped, so the next capture starts its own.
   */
  await adbRun({
    target: adb,
    args: ['kill-server',],
    timeoutMs: 20_000,
  },);
  if (stopped) {
    rl.info(`${unitName} is gone`,);
    return;
  }
  /**
   What the fallback stop printed, which the emulator skill allows only for this run's own unit.
   */
  const forced = await runCommand({
    command: 'systemctl',
    args: [
      '--user',
      '--no-ask-password',
      'stop',
      unitName,
    ],
    timeoutMs: 60_000,
  },);
  if (forced.status !== 0)
    throw new CheckFailureError(
      `${unitName} is still active after ${String(STOP_TIMEOUT_MS,)} ms and could not be stopped: ${forced.stderr}`,
    );
  rl.warn(`${unitName} ignored adb emu kill, so the run stopped its own unit with systemctl --user stop`,);
  /**
   Whether the unit went after the fallback stop.
   */
  const goneAfterStop = await pollUntilDeadline({
    timeoutMs: STOP_TIMEOUT_MS,
    intervalMs: STOP_POLL_MS,
    check: gone,
  },);
  if (!goneAfterStop)
    throw new CheckFailureError(`${unitName} is still active after systemctl --user stop`,);
}
