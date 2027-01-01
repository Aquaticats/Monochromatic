/**
 Shooting the media card the platform draws from the app's playback session: opening the surface that shows it,
 cropping the display to the card's own rectangle, and putting the platform back.

 The card is the platform's own drawing of the app's `MediaSession`, so its rectangle is the part of the shade or the
 lock screen the app owns; everything else on those surfaces belongs to the platform and is never kept.

 @example
 ```ts
 import { shootOneCard, } from './shoot-card-surface.ts';

 await shootOneCard({ adb, displayId, entry, pngDirectory, shotDirectory, surface: 'notification', view: 'notification', },);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { findMediaCard, } from './labels.ts';
import { MAIN_COMPONENT, } from './paths.ts';
import type { AndroidSession, } from './sessions.ts';
import type { CapturedAndroidPng, } from './capture-types.ts';
import {
  type AdbTarget,
  adbShell,
} from './driver.ts';
import { shootCard, } from './shoot.ts';
import {
  type AndroidViewName,
  CARD_SETTLE_MS,
  type CardSurface,
  PANEL_SETTLE_MS,
  SLEEP_SETTLE_MS,
} from './steps.ts';

/**
 Shoots the media card from one platform surface: opens it, waits for the card the platform draws from the app's
 session, captures the display and crops it to the card's own rectangle, then puts the platform back.

 @param adb - the target that reaches the emulator

 @param displayId - the display a shot reads

 @param entry - the session whose label a failure names

 @param pngDirectory - where the stripped PNGs go

 @param shotDirectory - where the raw display captures go

 @param surface - which platform surface to open

 @param view - the view to shoot

 @returns the PNG that was written

 @throws CheckFailureError when the card never appears or the file is not the card's rectangle

 @example
 ```ts
 await shootOneCard({ adb, displayId, entry, pngDirectory, shotDirectory, surface: 'notification', view: 'notification', },);
 ```
 */
export async function shootOneCard(
  {
    adb,
    displayId,
    entry,
    pngDirectory,
    shotDirectory,
    surface,
    view,
  }: {
    readonly adb: AdbTarget;
    readonly displayId: string;
    readonly entry: AndroidSession;
    readonly pngDirectory: string;
    readonly shotDirectory: string;
    readonly surface: CardSurface;
    readonly view: AndroidViewName;
  },
): Promise<CapturedAndroidPng> {
  if (surface === 'notification') {
    await adbShell({
      target: adb,
      args: [
        'cmd',
        'statusbar',
        'expand-notifications',
      ],
    },);
  }
  else {
    await adbShell({
      target: adb,
      args: [
        'input',
        'keyevent',
        'KEYCODE_SLEEP',
      ],
    },);
    await wait(SLEEP_SETTLE_MS,);
    await adbShell({
      target: adb,
      args: [
        'input',
        'keyevent',
        'KEYCODE_WAKEUP',
      ],
    },);
  }
  await wait(CARD_SETTLE_MS,);
  /**
   The card's node, whose rectangle is the part of the surface the app owns.
   */
  const card = await findMediaCard({
    adb,
    sessionLabel: entry.label,
  },);
  /**
   The PNG this shot wrote.
   */
  const written = await shootCard({
    adb,
    card: card.rect,
    displayId,
    entry,
    pngDirectory,
    shotDirectory,
    view,
  },);
  if (surface === 'notification') {
    await adbShell({
      target: adb,
      args: [
        'cmd',
        'statusbar',
        'collapse',
      ],
    },);
  }
  else {
    await adbShell({
      target: adb,
      args: [
        'wm',
        'dismiss-keyguard',
      ],
    },);
    await wait(SLEEP_SETTLE_MS,);
    await adbShell({
      target: adb,
      args: [
        'am',
        'start',
        '-n',
        MAIN_COMPONENT,
      ],
    },);
  }
  await wait(PANEL_SETTLE_MS,);
  return written;
}
