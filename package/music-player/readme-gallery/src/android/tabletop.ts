/**
 The one check that decides whether the tabletop views are shot: does the app under test draw the hinge band E3 adds?

 E3 is built on a branch that is not on main, so the task declares the tabletop views and shoots them only when the app
 it installed logs a hinge band. An app without E3 logs none, and the sessions are skipped rather than shot on a layout
 the app does not draw.

 @example
 ```ts
 import { drawsTabletopBand, } from './tabletop.ts';

 await drawsTabletopBand({ adb, setup },); // false on an app without E3
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  type AdbTarget,
  adbShell,
} from './driver.ts';
import { applySetup, } from './device.ts';
import {
  APP_ID,
  CREASE_SETTLE_MS,
  DISPLAY_SETTLE_MS,
  MAIN_COMPONENT,
  TABLETOP_MARKER,
} from './paths.ts';
import type { AndroidSetup, } from './setups.ts';

/**
 Tells whether the app under test draws the tabletop hinge band, by starting it in the tabletop posture and reading its
 own crease line.

 @param adb - the target that reaches the emulator

 @param setup - the tabletop setup, which the guest is put into before the app starts

 @returns whether the app logged a hinge band

 @example
 ```ts
 await drawsTabletopBand({ adb, setup: SETUPS['fold-tabletop'], },);
 ```
 */
export async function drawsTabletopBand(
  {
    adb,
    setup,
    rotations,
  }: {
    readonly adb: AdbTarget;
    readonly rotations: number;
    readonly setup: AndroidSetup;
  },
): Promise<boolean> {
  /**
   The rotations the tabletop setup asks for, which the guest is left at afterwards.
   */
  const wanted = setup.rotations ?? rotations;
  await applySetup({
    adb,
    rotations,
    scheme: 'light',
    setup,
  },);
  /**
   Puts the guest back the way the caller had it, so a check that finds no hinge band leaves nothing changed.
   
   @returns nothing, once the rotation is back
   */
  async function restore(): Promise<void> {
    for (let turn = wanted; turn !== rotations; turn = (turn + 1) % 4) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- each rotation moves the display before the next
      await adbShell({
        target: adb,
        args: [
          'emu',
          'rotate',
        ],
      },);
      // oxlint-disable-next-line eslint/no-await-in-loop -- the display settles between two rotations
      await wait(DISPLAY_SETTLE_MS,);
    }
  }
  for (const args of [
    [
      'logcat',
      '-c',
    ],
    [
      'am',
      'force-stop',
      APP_ID,
    ],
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
  await wait(CREASE_SETTLE_MS,);
  /**
   What the app logged about the crease.
   */
  const log = await adbShell({
    target: adb,
    args: [
      'logcat',
      '-d',
      '-s',
      'PlayerCrease',
    ],
  },);
  await restore();
  return log.includes(TABLETOP_MARKER,);
}
