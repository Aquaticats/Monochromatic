/**
 The check the tabletop sessions run before they shoot: does the app under test draw the hinge band E3 adds?

 E3 keeps every row's text off the hinge band, and its own reading of the fold is what the app logs. An app that logs no
 band is an app without E3, and a session that shot it would show a layout the README does not describe, so the check
 fails the run instead.

 @example
 ```ts
 import { drawsTabletopBand, } from './tabletop.ts';

 await drawsTabletopBand({ adb, setup },); // false on an app without E3
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { expect, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import {
  type AdbTarget,
  adbShell,
} from './driver.ts';
import { applySetup, } from './device.ts';
import {
  APP_ID,
  CREASE_SETTLE_MS,
  DISPLAY_SETTLE_MS,
  LABEL_DUMPED_NODES,
  MAIN_COMPONENT,
  ROTATION_CYCLE,
  TABLETOP_MARKER,
} from './paths.ts';
import type { AndroidSetup, } from './setups.ts';

/**
 Proves the app under test draws the tabletop hinge band, by starting it in the tabletop posture and reading its own
 crease line.

 @param adb - the target that reaches the emulator

 @param setup - the tabletop setup, which the guest is put into before the app starts

 @throws CheckFailureError when the app logs no hinge band, which means the installed build has no E3

 @example
 ```ts
 await assertTabletopBand({ adb, rotations: 0, setup: SETUPS['fold-tabletop'], },);
 ```
 */
export async function assertTabletopBand(
  {
    adb,
    setup,
    rotations,
  }: {
    readonly adb: AdbTarget;
    readonly rotations: number;
    readonly setup: AndroidSetup;
  },
): Promise<void> {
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
   */
  async function restore(): Promise<void> {
    for (let turn = wanted; turn !== rotations; turn = (turn + 1) % ROTATION_CYCLE) {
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
  expect({
    condition: log.includes(TABLETOP_MARKER,),
    message: `the app logged no "${TABLETOP_MARKER}", so the installed build draws no hinge band; `
      + `build it from a tree that holds E3. What the crease tag logged: ${
        log.slice(
          0,
          LABEL_DUMPED_NODES,
        )
      }`,
  },);
}
