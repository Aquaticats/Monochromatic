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
  adbEmu,
  adbRun,
  adbShell,
} from './driver.ts';
import {
  APP_ID,
  DEVICE_LIBRARY_PATH,
  DEVICE_STATE_QUOTED_CHARS,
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
  await adbShell({
    target: adb,
    args: [
      'pm',
      'clear',
      APP_ID,
    ],
  },);
  // The guest's screen otherwise turns itself off mid-capture and the next tap lands on the lock screen.
  await adbShell({
    target: adb,
    args: [
      'svc',
      'power',
      'stayon',
      'true',
    ],
  },);
  // The lock screen is where the media card the gallery shoots from is drawn, and the owned AVD disables it; the guest
  // has no credential, so the wake after a sleep shows the card instead of asking for one.
  await adbShell({
    target: adb,
    args: [
      'locksettings',
      'set-disabled',
      'false',
    ],
  },);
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
  // The cover stayed sideways after the tabletop rotation. Return the private guest to its natural cover
  // orientation before opening the player. Free the rotation for the inner display and the tabletop turn.
  if (setup.device === 'fold') {
    await adbShell({
      target: adb,
      args: [
        'wm',
        'user-rotation',
        ...setup.display === 'cover'
          ? [
            'lock',
            '0',
          ]
          : ['free',],
      ],
    },);
  }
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
  /**
   The rotations the setup asks for, which is upright when it asks for none: a setup that names no rotation is a session
   whose display must not carry the rotation the session before it left behind.
   */
  const wanted = setup.rotations ?? 0;
  if (wanted !== rotations) {
    for (let turn = rotations; turn !== wanted; turn = (turn + 1) % ROTATION_CYCLE) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- each rotation moves the display before the next
      await adbEmu({
        target: adb,
        args: ['rotate',],
      },);
      // oxlint-disable-next-line eslint/no-await-in-loop -- the display settles between two rotations
      await wait(DISPLAY_SETTLE_MS,);
    }
    rotations = wanted;
  }
  if (setup.posture !== undefined)
    await applyPosture({
      adb,
      setup,
      rl,
    },);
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

/**
 Puts the Fold in the posture a setup names, after the rotations, and proves the platform committed it.

 The rotations come first because `emu rotate` makes the platform commit the fully-opened state again, so a posture set
 before a rotation is gone by the time the app starts. The posture command is skipped when the platform already reports
 the half-opened state, because the console accepts a repeated command without changing anything.

 @param adb - the target that reaches the emulator

 @param setup - the setup whose posture is applied

 @param rl - the logger that names the posture it confirmed

 @throws CheckFailureError when the platform does not report the half-opened state afterwards

 @example
 ```ts
 await applyPosture({ adb, setup: SETUPS['fold-tabletop'], rl, },);
 ```
 */
async function applyPosture(
  {
    adb,
    setup,
    rl,
  }: {
    readonly adb: AdbTarget;
    readonly rl: ReturnType<typeof tagged>;
    readonly setup: AndroidSetup;
  },
): Promise<void> {
  /**
   What the device state manager says about itself before the command, whose committed state is the fold the app will
   see.
   */
  const before = await deviceState(adb,);
  if (!(before.includes(HALF_OPENED_STATE,) || before.includes(HALF_OPENED_REPORT,))) {
    /**
     What the console answered, which is `OK` when it accepted the command and nothing about the platform.
     */
    const answered = await adbEmu({
      target: adb,
      args: [
        'posture',
        String(setup.posture,),
      ],
    },);
    rl.debug(`the console answered the posture command with "${answered}"`,);
    await wait(DISPLAY_SETTLE_MS,);
  }
  /**
   What the device state manager says after the command.
   */
  const after = await deviceState(adb,);
  expect({
    condition: after.includes(HALF_OPENED_STATE,) || after.includes(HALF_OPENED_REPORT,),
    message: `the platform did not take the half-opened posture: ${
      after.slice(
        0,
        DEVICE_STATE_QUOTED_CHARS,
      )
    }`,
  },);
  rl.info(`posture confirmed as ${HALF_OPENED_STATE} for ${String(setup.widthPx,)} by ${String(setup.heightPx,)}`,);
}

/**
 Reads the device state service's own dump, which is the only report that names the committed fold state.

 `cmd device_state print-state` prints the state's identifier instead, and `posture` means what the console accepted, not
 what the platform committed.

 @param adb - the target that reaches the emulator

 @returns the dump

 @example
 ```ts
 await deviceState(adb,);
 ```
 */
function deviceState(adb: AdbTarget,): Promise<string> {
  return adbShell({
    target: adb,
    args: [
      'dumpsys',
      'device_state',
    ],
  },);
}

/**
 The half-opened state's own name, as the device state service's dump prints it.
 */
const HALF_OPENED_STATE = "name='HALF_OPENED'";

/**
 The fold the emulator reports to the platform, which is `1` for the half-opened state in the provider's own line: the
 committed state can name the fully opened state while the device reports a half-open fold, and the app lays itself out
 from the fold.
 */
const HALF_OPENED_REPORT = 'mLastReportedState = 1';
