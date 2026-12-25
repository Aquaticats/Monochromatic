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

import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pollUntilDeadline, } from '@monochromatic-dev/music-player-desktop-e2e/ts/poll.ts';

import { cropPng, } from '../capture-files.ts';
import { displayWidthCss, } from '../capture-plan.ts';
import { readPngFacts, } from '../png.ts';
import {
  ANDROID_PNG_DIRECTORY,
  ANDROID_SHOT_DIRECTORY,
  APP_ID,
  DEVICE_SHOT_PATH,
  LABEL_DUMPED_NODES,
  LABEL_POLL_MS,
  MAIN_COMPONENT,
  START_SETTLE_MS,
} from './paths.ts';
import {
  type AdbTarget,
  adbRun,
  adbShell,
  type UiNode,
  uiNodes,
} from './driver.ts';
import {
  displayIds,
  screencapWords,
} from './displays.ts';
import {
  appContentRect,
  cropGeometry,
  parseInsetsState,
} from './insets.ts';
import {
  type AndroidSession,
  expectedAndroidImages,
} from './sessions.ts';
import {
  type AndroidDevice,
  SETUPS,
  usesCoverLayout,
} from './setups.ts';
import {
  type AndroidStep,
  type AndroidViewName,
  LABEL_WAIT_MS,
  type LabelMatch,
} from './steps.ts';
import type { CapturedAndroidPng, } from './capture-types.ts';
import {
  closeKeyboard,
  ensurePlaying,
  longPressNode,
  refusePermissionDialog,
  tapNode,
  typeIntoSearch,
} from './actions.ts';
import {
  findLabel,
  matchingNodes,
  waitForLabel,
} from './labels.ts';
import { shootOneCard, } from './shoot-card-surface.ts';
import { shoot, } from './shoot.ts';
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

/**
 Runs one step of an Android session.

 @param adb - the target that reaches the emulator

 @param displayId - the display a shot reads

 @param entry - the session whose label a failure names

 @param pngDirectory - where the stripped PNGs go

 @param shotDirectory - where the raw display captures go

 @param step - the step

 @returns the PNG the step wrote, or nothing when the step wrote none

 @throws CheckFailureError when the step's wait times out or its shot is the wrong size

 @example
 ```ts
 await runAndroidStep({ adb, displayId, entry, pngDirectory, shotDirectory, step: entry.steps[0], },);
 ```
 */
async function runAndroidStep(
  {
    adb,
    displayId,
    entry,
    pngDirectory,
    shotDirectory,
    step,
  }: {
    readonly adb: AdbTarget;
    readonly displayId: string;
    readonly entry: AndroidSession;
    readonly pngDirectory: string;
    readonly shotDirectory: string;
    readonly step: AndroidStep;
  },
): Promise<readonly CapturedAndroidPng[]> {
  if (step.does === 'wait') {
    await wait(step.ms,);
    return [];
  }
  if (step.does === 'waitFor') {
    await waitForLabel({
      adb,
      label: step.label,
      sessionLabel: entry.label,
      timeoutMs: step.timeoutMs,
    },);
    return [];
  }
  if (step.does === 'key') {
    await adbShell({
      target: adb,
      args: [
        'input',
        'keyevent',
        step.key,
      ],
    },);
    return [];
  }
  if (step.does === 'chord') {
    await adbShell({
      target: adb,
      args: [
        'input',
        'keycombination',
        ...step.mods,
        step.key,
      ],
    },);
    return [];
  }
  if (step.does === 'typeIntoSearch') {
    await typeIntoSearch({
      adb,
      query: step.text,
      sessionLabel: entry.label,
    },);
    return [];
  }
  if (step.does === 'closeKeyboard') {
    await closeKeyboard({
      adb,
      sessionLabel: entry.label,
    },);
    return [];
  }
  if (step.does === 'longPress') {
    await longPressNode({
      adb,
      node: await findLabel({
        adb,
        label: step.label,
        sessionLabel: entry.label,
      },),
      sessionLabel: entry.label,
    },);
    return [];
  }
  if (step.does === 'ensurePlaying') {
    await ensurePlaying({
      adb,
      sessionLabel: entry.label,
    },);
    return [];
  }
  if (step.does === 'refusePermissionDialog') {
    await refusePermissionDialog({
      adb,
      sessionLabel: entry.label,
    },);
    return [];
  }
  if (step.does === 'shot') {
    return [await shoot({
      adb,
      displayId,
      entry,
      pngDirectory,
      shotDirectory,
      view: step.view,
    },),];
  }
  if (step.does === 'shootCard') {
    return [await shootOneCard({
      adb,
      displayId,
      entry,
      pngDirectory,
      shotDirectory,
      surface: step.surface,
      view: step.view,
    },),];
  }
  if (step.does === 'tapIfPresent') {
    /**
     The tree as the app publishes it.
     */
    const nodes = await uiNodes({ target: adb, },);
    /**
     The control the step names, when the current screen shows it.
     */
    const [present,] = matchingNodes({
      label: step.label,
      nodes,
    },);
    if (present !== undefined) {
      await tapNode({
        adb,
        node: present,
      },);
    }
    return [];
  }
  if (step.does === 'scrollListToTop') {
    /**
     The setup's own display size, which places the swipes across the track list.
     */
    const { heightPx, widthPx, } = SETUPS[entry.setup];
    /**
     Whether the setup shows the cover layout, whose track list spans the whole width; the two-pane layouts keep it
     in the right pane.
     */
    const cover = usesCoverLayout(entry.setup,);
    /**
     The x coordinate of the track list.
     */
    const x = Math.round(widthPx * (cover ? 0.5 : 0.75),);
    /**
     Top of the drag within the list.
     */
    const fromY = Math.round(heightPx * 0.32,);
    /**
     Bottom of the drag, above the deck on the cover layout.
     */
    const toY = Math.round(heightPx * (cover ? 0.62 : 0.78),);
    for (let swipe = 0; swipe < step.swipes; swipe += 1) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- swipes reach the list one after another
      await adbShell({
        target: adb,
        args: [
          'input',
          'swipe',
          String(x,),
          String(fromY,),
          String(x,),
          String(toY,),
          '200',
        ],
      },);
    }
    await wait(700,);
    return [];
  }
  if (step.does === 'swipeUp') {
    /**
     The setup's own display size, which places the swipe across the page.
     */
    const { heightPx, widthPx, } = SETUPS[entry.setup];
    /**
     The x coordinate of the page that scrolls: the whole width on the cover layout, the left settings pane on the
     two-pane layouts.
     */
    const x = Math.round(widthPx * (usesCoverLayout(entry.setup,) ? 0.5 : 0.25),);
    await adbShell({
      target: adb,
      args: [
        'input',
        'swipe',
        String(x,),
        String(Math.round(heightPx * step.fromYFraction,),),
        String(x,),
        String(Math.round(heightPx * step.toYFraction,),),
        '300',
      ],
    },);
    return [];
  }
  /**
   The node the tap names.
   */
  const node = await findLabel({
    adb,
    label: step.label,
    sessionLabel: entry.label,
  },);
  if (step.does === 'tap') {
    await tapNode({
      adb,
      node,
    },);
    return [];
  }
  await adbShell({
    target: adb,
    args: [
      'input',
      'tap',
      String(Math.round(node.rect
        .left
        + ((node.rect
          .right
          - node.rect
            .left) * step.fraction),),),
      String(Math.round((node.rect
        .top
        + node.rect
          .bottom) / 2,),),
    ],
  },);
  return [];
}
