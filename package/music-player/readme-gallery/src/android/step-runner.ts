/**
 Runs one Android session step: a wait, a labelled tap or a shot, against the session's app.

 The step vocabulary and the fractions it reads live here, beside the swipe geometry that turns display sizes into
 coordinates.

 @example
 ```ts
 import { runAndroidStep, } from './step-runner.ts';

 await runAndroidStep({ adb, displayId, entry, pngDirectory, shotDirectory, step: entry.steps[0], },);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  closeKeyboard,
  ensurePlaying,
  longPressNode,
  refusePermissionDialog,
  tapNode,
  typeIntoSearch,
} from './actions.ts';
import type { CapturedAndroidPng, } from './capture-types.ts';
import {
  type AdbTarget,
  adbShell,
  uiNodes,
} from './driver.ts';
import {
  findLabel,
  matchingNodes,
  waitForLabel,
} from './labels.ts';
import { waitForAnyLog, } from './log-wait.ts';
import type { AndroidSession, } from './sessions.ts';
import {
  SETUPS,
  usesCoverLayout,
} from './setups.ts';
import { shoot, } from './shoot.ts';
import { shootOneCard, } from './shoot-card-surface.ts';
import type { AndroidStep, } from './steps.ts';

/**
 Horizontal fraction of display width where the cover layout's track list sits.
 */
const COVER_LIST_X_FRACTION = 0.5;

/**
 Horizontal fraction of display width where the two-pane layout's track list sits.
 */
const TWO_PANE_LIST_X_FRACTION = 0.75;

/**
 Horizontal fraction of display width where the cover layout's settings page sits.
 */
const COVER_PAGE_X_FRACTION = 0.5;

/**
 Horizontal fraction of display width where the left settings pane sits on two-pane layouts.
 */
const TWO_PANE_PAGE_X_FRACTION = 0.25;

/**
 Vertical fraction of display height where a scroll-to-top drag starts, below the top bar.
 */
const LIST_SCROLL_FROM_Y_FRACTION = 0.32;

/**
 Vertical fraction of display height where a cover-layout scroll-to-top drag ends, above the deck.
 */
const COVER_LIST_SCROLL_TO_Y_FRACTION = 0.62;

/**
 Vertical fraction of display height where a two-pane scroll-to-top drag ends, inside the right pane.
 */
const TWO_PANE_LIST_SCROLL_TO_Y_FRACTION = 0.78;

/**
 Milliseconds each scroll-to-top swipe takes.
 */
const LIST_SCROLL_SWIPE_MS = 200;

/**
 Milliseconds the list takes to settle after the scroll-to-top drags, before the next step.
 */
const LIST_SCROLL_SETTLE_MS = 700;

/**
 Milliseconds the swipe-up takes.
 */
const SWIPE_UP_MS = 300;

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
export async function runAndroidStep(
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
  if (step.does === 'waitForAnyLog') {
    await waitForAnyLog({
      adb,
      markers: step.markers,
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
    const {
      heightPx,
      widthPx,
    } = SETUPS[entry.setup];
    /**
     Whether the setup shows the cover layout, whose track list spans the whole width; the two-pane layouts keep it
     in the right pane.
     */
    const cover = usesCoverLayout(entry.setup,);
    /**
     The x coordinate of the track list.
     */
    const x = Math.round(widthPx
      * (cover ? COVER_LIST_X_FRACTION : TWO_PANE_LIST_X_FRACTION),);
    /**
     Top of the drag within the list.
     */
    const fromY = Math.round(heightPx * LIST_SCROLL_FROM_Y_FRACTION,);
    /**
     Bottom of the drag, above the deck on the cover layout.
     */
    const toY = Math.round(heightPx
      * (cover ? COVER_LIST_SCROLL_TO_Y_FRACTION : TWO_PANE_LIST_SCROLL_TO_Y_FRACTION),);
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
          String(LIST_SCROLL_SWIPE_MS,),
        ],
      },);
    }
    await wait(LIST_SCROLL_SETTLE_MS,);
    return [];
  }
  if (step.does === 'swipeUp') {
    /**
     The setup's own display size, which places the swipe across the page.
     */
    const {
      heightPx,
      widthPx,
    } = SETUPS[entry.setup];
    /**
     The x coordinate of the page that scrolls: the whole width on the cover layout, the left settings pane on the
     two-pane layouts.
     */
    const x = Math.round(widthPx
      * (usesCoverLayout(entry.setup,)
        ? COVER_PAGE_X_FRACTION
        : TWO_PANE_PAGE_X_FRACTION),);
    await adbShell({
      target: adb,
      args: [
        'input',
        'swipe',
        String(x,),
        String(Math.round(heightPx * step.fromYFraction,),),
        String(x,),
        String(Math.round(heightPx * step.toYFraction,),),
        String(SWIPE_UP_MS,),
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
