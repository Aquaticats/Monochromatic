/**
 One Android session: the app started from cold, each step run, and each shot written as the app's own rectangle.

 The steps name the app's accessibility labels, so the taps and the waits work on every setup rather than only on the
 display the coordinates were first measured on.

 @example
 ```ts
 import { runOneAndroidSession, } from './session.ts';
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import {
  APP_ID,
  MAIN_COMPONENT,
  START_SETTLE_MS,
} from './paths.ts';
import {
  type AdbTarget,
  adbShell,
} from './driver.ts';
import { displayIds, } from './displays.ts';
import type { AndroidSession, } from './sessions.ts';
import {
  type AndroidDevice,
  SETUPS,
} from './setups.ts';
import type { CapturedAndroidPng, } from './capture-types.ts';
import { runAndroidStep, } from './step-runner.ts';
import { expectTabletopBand, } from './tabletop.ts';

/**
 Runs one Android session: starts the app from cold, runs each step, and returns the PNGs it wrote.

 @param adb - the target that reaches the emulator

 @param device - the device the session runs on, which decides the display ids it may read

 @param entry - the session

 @param pngDirectory - where the stripped PNGs go

 @param shotDirectory - where the raw display captures go

 @returns the PNGs this session wrote, in the order it shot them

 @throws CheckFailureError when a step fails or a shot is not the rectangle the platform's insets describe

 @example
 ```ts
 await runOneAndroidSession({ adb, device: 'fold', entry, pngDirectory, shotDirectory, },);
 ```
 */
export async function runOneAndroidSession(
  {
    adb,
    device,
    entry,
    pngDirectory,
    shotDirectory,
  }: {
    readonly adb: AdbTarget;
    readonly device: AndroidDevice;
    readonly entry: AndroidSession;
    readonly pngDirectory: string;
    readonly shotDirectory: string;
  },
): Promise<readonly CapturedAndroidPng[]> {
  /**
   Tagged logger naming the session.
   */
  const rl = tagged({
    tag: runOneAndroidSession.name,
    l: logger,
  },);
  rl.info(`session ${entry.label}: ${SETUPS[entry.setup]
    .why}`,);
  /**
   The physical display ids this guest reports, in port order.
   */
  const ids = await displayIds(adb,);
  rl.debug(`session ${entry.label}: ${device} reports displays ${ids.join(', ',)}`,);
  /**
   The display id of the setup's own display: the Fold's cover panel is its second display (`port=1`), its inner panel
   the first, and the phone has one display, which is the first.
   */
  const displayId = SETUPS[entry.setup]
    .display
    === 'cover' ? ids[1] : ids[0];
  if (displayId === undefined)
    throw new CheckFailureError(`${entry.label} names a display this guest does not report`,);

  /**
   Whether this session runs on a half-opened Fold, which is the only state whose build must draw a hinge band.
   */
  const tabletop = SETUPS[entry.setup]
    .posture
    !== undefined;
  for (const args of [
    // The device's lock screen is enabled by the device preparation, because the media card is drawn there, and its
    // screen turns itself off while a library is pushed: a session wakes the guest and dismisses the keyguard before it
    // starts the app, so every shot is of the app rather than of the lock screen the guest left up.
    [
      'input',
      'keyevent',
      'KEYCODE_WAKEUP',
    ],
    [
      'wm',
      'dismiss-keyguard',
    ],
    [
      'am',
      'force-stop',
      APP_ID,
    ],
    ...(tabletop
      ? [[
        'logcat',
        '-c',
      ],]
      : []),
    [
      'am',
      'start',
      '-n',
      MAIN_COMPONENT,
    ],
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the guest answers one command at a time
    await adbShell({
      target: adb,
      args,
    },);
  }
  await wait(START_SETTLE_MS,);
  if (tabletop) {
    await expectTabletopBand({
      adb,
      sessionLabel: entry.label,
    },);
  }

  /**
   Every PNG this session wrote.
   */
  const written: CapturedAndroidPng[] = [];
  for (const step of entry.steps) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a session's steps reach the app in the order it needs them
    written.push(...await runAndroidStep({
      adb,
      displayId,
      entry,
      pngDirectory,
      shotDirectory,
      step,
    },),);
  }
  return written;
}
