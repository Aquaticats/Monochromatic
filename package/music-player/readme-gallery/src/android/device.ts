/**
 Preparing one emulator's guest for a capture: the corpus removed, the APK installed, the permissions granted, demo mode
 on, and the library pushed and rescanned.

 @example
 ```ts
 import { prepareDevice, } from './device.ts';

 await prepareDevice({ adb, apkPath },);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import type { Scheme, } from '../capture-plan.ts';
import {
  type AdbTarget,
  adbRun,
  adbShell,
} from './driver.ts';
import {
  APP_ID,
  DEVICE_LIBRARY_PATH,
  DISPLAY_SETTLE_MS,
  MODE_SETTLE_MS,
  OWNED_CORPUS_PATH,
  ROTATION_CYCLE,
} from './paths.ts';
import type { AndroidSetup, } from './setups.ts';
import type { AndroidLibrary, } from './sessions.ts';

/**
 Prepares one emulator's guest for a capture: removes the corpus the owned AVD carries, installs the debug APK, grants
 the two permissions the gallery needs, and turns demo mode on.

 @param adb - the target that reaches the emulator

 @param apkPath - the debug APK to install

 @throws CheckFailureError when the install fails

 @example
 ```ts
 await prepareDevice({ adb, apkPath: '../android-app/app/build/outputs/apk/debug/app-debug.apk', },);
 ```
 */
export async function prepareDevice(
  {
    adb,
    apkPath,
  }: {
    readonly adb: AdbTarget;
    readonly apkPath: string;
  },
): Promise<void> {
  for (const args of [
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
      'rm',
      '-rf',
      OWNED_CORPUS_PATH,
    ],
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the guest answers one command at a time
    await adbShell({
      target: adb,
      args,
    },);
  }
  /**
   What the install printed and how it ended.
   */
  const installed = await adbRun({
    target: adb,
    args: [
      'install',
      '-r',
      apkPath,
    ],
    timeoutMs: 300_000,
  },);
  if (installed.status !== 0)
    throw new CheckFailureError(`adb install failed: ${installed.stderr}${installed.stdout}`,);
  for (const permission of [
    'android.permission.READ_MEDIA_AUDIO',
    'android.permission.POST_NOTIFICATIONS',
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- two grants, one call each
    await adbShell({
      target: adb,
      args: [
        'pm',
        'grant',
        APP_ID,
        permission,
      ],
    },);
  }
  await adbShell({
    target: adb,
    args: [
      'settings',
      'put',
      'global',
      'sysui_demo_allowed',
      '1',
    ],
  },);
  for (const broadcast of demoModeBroadcasts()) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the system UI takes one demo broadcast at a time
    await adbShell({
      target: adb,
      args: [
        'am',
        'broadcast',
        '-a',
        'com.android.systemui.demo',
        ...broadcast,
      ],
    },);
  }
  await wait(MODE_SETTLE_MS,);
}

/**
 The demo-mode broadcasts the recorded gallery sent: a fixed clock, a full battery, one Wi-Fi icon and no notification
 icons. Demo mode is the second layer under the crop, which removes the bars anyway.

 @returns each broadcast's own arguments, in the order they are sent

 @example
 ```ts
 demoModeBroadcasts()[0]; // ['-e', 'command', 'enter']
 ```
 */
export function demoModeBroadcasts(): readonly (readonly string[])[] {
  return [
    [
      '-e',
      'command',
      'enter',
    ],
    [
      '-e',
      'command',
      'clock',
      '-e',
      'hhmm',
      '1200',
    ],
    [
      '-e',
      'command',
      'battery',
      '-e',
      'level',
      '100',
      '-e',
      'plugged',
      'false',
    ],
    [
      '-e',
      'command',
      'network',
      '-e',
      'wifi',
      'show',
      '-e',
      'level',
      '4',
      '-e',
      'mobile',
      'hide',
    ],
    [
      '-e',
      'command',
      'notifications',
      '-e',
      'visible',
      'false',
    ],
  ];
}

/**
 Puts one emulator in a setup's device state: the Fold's cover or inner display, the phone's rotation, and the session's
 colour scheme.

 @param adb - the target that reaches the emulator

 @param setup - the setup to reach

 @param scheme - the colour scheme the session draws

 @param rotations - the rotations the emulator was already given, modulo four

 @returns the rotations the emulator has now, modulo four

 @throws CheckFailureError when the platform refuses the posture the setup asks for

 @example
 ```ts
 await applySetup({ adb, setup: SETUPS['phone-landscape'], scheme: 'dark', rotations: 0, },);
 ```
 */
export async function applySetup(
  {
    adb,
    setup,
    scheme,
    rotations,
  }: {
    readonly adb: AdbTarget;
    readonly rotations: number;
    readonly scheme: Scheme;
    readonly setup: AndroidSetup;
  },
): Promise<number> {
  /**
   Tagged logger naming the state change.
   */
  const rl = tagged({
    tag: applySetup.name,
    l: logger,
  },);
  if (setup.baseState !== undefined) {
    await adbShell({
      target: adb,
      args: [
        'cmd',
        'device_state',
        'base-state',
        String(setup.baseState,),
      ],
    },);
    await wait(DISPLAY_SETTLE_MS,);
  }
  if (setup.posture !== undefined) {
    await adbShell({
      target: adb,
      args: [
        'emu',
        'posture',
        String(setup.posture,),
      ],
    },);
    await wait(DISPLAY_SETTLE_MS,);
    /**
     What the device state manager says the posture is now.
     */
    const state = await adbShell({
      target: adb,
      args: [
        'cmd',
        'device_state',
        'print-state',
      ],
    },);
    expect({
      condition: state.includes('HALF_OPENED',),
      message: `the platform did not take the half-opened posture: ${state}`,
    },);
    rl.info(`posture confirmed as HALF_OPENED for ${String(setup.widthPx,)} by ${String(setup.heightPx,)}`,);
  }
  /**
   The rotations the setup asks for, or the ones already given when it asks for none.
   */
  const wanted = setup.rotations ?? rotations;
  if (wanted !== rotations) {
    for (let turn = rotations; turn !== wanted; turn = (turn + 1) % ROTATION_CYCLE) {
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
    rotations = wanted;
  }
  await adbShell({
    target: adb,
    args: [
      'cmd',
      'uimode',
      'night',
      scheme === 'dark' ? 'yes' : 'no',
    ],
  },);
  await wait(MODE_SETTLE_MS,);
  return rotations;
}
