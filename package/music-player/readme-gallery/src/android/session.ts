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
} from './setups.ts';
import type {
  AndroidStep,
  AndroidViewName,
  LabelMatch,
} from './steps.ts';
import type { CapturedAndroidPng, } from './capture-types.ts';
import { shoot, } from './shoot.ts';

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

  for (const args of [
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
  await wait(START_SETTLE_MS,);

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
  if (step.does === 'text') {
    await adbShell({
      target: adb,
      args: [
        'input',
        'text',
        step.text,
      ],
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
  /**
   The node the tap names.
   */
  const node = await findLabel({
    adb,
    label: step.label,
    sessionLabel: entry.label,
  },);
  if (step.does === 'tap') {
    await adbShell({
      target: adb,
      args: [
        'input',
        'tap',
        String(Math.round((node.rect
          .left
          + node.rect
            .right) / 2,),),
        String(Math.round((node.rect
          .top
          + node.rect
            .bottom) / 2,),),
      ],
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

/**
 Waits for one label to appear in the app's accessibility tree.

 @param adb - the target that reaches the emulator

 @param label - the control to wait for

 @param sessionLabel - the session's label, which a timeout names

 @param timeoutMs - how long the wait may take

 @throws CheckFailureError when the label never appears

 @example
 ```ts
 await waitForLabel({ adb, label: text('Fields',), sessionLabel: 'fold-cover-light', timeoutMs: 5_000, },);
 ```
 */
async function waitForLabel(
  {
    adb,
    label,
    sessionLabel,
    timeoutMs,
  }: {
    readonly adb: AdbTarget;
    readonly label: LabelMatch;
    readonly sessionLabel: string;
    readonly timeoutMs: number;
  },
): Promise<void> {
  /**
   One look at the tree.
   
   @returns whether the label is there
   */
  async function look(): Promise<boolean> {
    /**
     The tree as the app publishes it.
     */
    const nodes = await uiNodes({ target: adb, },);
    return nodes.some(function matches(node,): boolean {
      return labelMatches({
        label,
        node,
      },);
    },);
  }
  /**
   Whether the label arrived in time.
   */
  const arrived = await pollUntilDeadline({
    timeoutMs,
    intervalMs: LABEL_POLL_MS,
    check: look,
  },);
  if (arrived)
    return;
  /**
   What the tree held instead, which says whether the app is on another page or drew nothing.
   */
  const instead = (await uiNodes({ target: adb, },))
    .map(function textOf(node,): string {
      return node.description === '' ? node.text : `[${node.description}]`;
    },)
    .slice(0, LABEL_DUMPED_NODES,);
  throw new CheckFailureError(
    `session ${sessionLabel}: no "${label.value}" appeared within ${String(timeoutMs,)} ms; the tree held: ${
      instead.join(' | ',)
    }`,
  );
}

/**
 Finds the first node of the app's accessibility tree that a tap names.

 @param adb - the target that reaches the emulator

 @param label - the control to find

 @param sessionLabel - the session's label, which a failure names

 @returns the node

 @throws CheckFailureError when no node matches

 @example
 ```ts
 await findLabel({ adb, label: description('Settings',), sessionLabel: 'fold-cover-light', },);
 ```
 */
async function findLabel(
  {
    adb,
    label,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly label: LabelMatch;
    readonly sessionLabel: string;
  },
): Promise<UiNode> {
  /**
   The tree as the app publishes it.
   */
  const nodes = await uiNodes({ target: adb, },);
  /**
   The node the label names.
   */
  const found = nodes.find(function matches(node,): boolean {
    return labelMatches({
      label,
      node,
    },);
  },);
  if (found === undefined) {
    throw new CheckFailureError(
      `session ${sessionLabel}: no node carries "${label.value}", so it cannot be tapped`,
    );
  }
  return found;
}

/**
 Tells whether one accessibility node matches a label.

 @param label - the label a step names

 @param node - one node of the tree

 @returns whether the node is the control

 @example
 ```ts
 labelMatches({ label: description('Settings',), node, },);
 ```
 */
export function labelMatches(
  {
    label,
    node,
  }: {
    readonly label: LabelMatch;
    readonly node: UiNode;
  },
): boolean {
  /**
   What the node itself says, in the attribute the label names.
   */
  const own = label.kind === 'text' ? node.text : node.description;
  if (label.match === 'exact')
    return own === label.value;
  if (label.match === 'prefix')
    return own.startsWith(label.value,);
  return own.includes(label.value,);
}
