/**
 Shooting one view: the display's own pixels, cropped to the rectangle the platform's insets describe, with the crop
 checked against the file that was written.

 @example
 ```ts
 import { shoot, } from './shoot.ts';

 await shoot({ adb, displayId, entry, pngDirectory, shotDirectory, view: 'library', },);
 ```

 @packageDocumentation
 */

import { join, } from 'node:path';

import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import { cropPng, } from '../capture-files.ts';
import { displayWidthCss, } from '../capture-plan.ts';
import { readPngFacts, } from '../png.ts';
import type { CapturedAndroidPng, } from './capture-types.ts';
import {
  type AdbTarget,
  adbRun,
  adbShell,
} from './driver.ts';
import { screencapWords, } from './displays.ts';
import {
  appContentRect,
  cropGeometry,
  parseInsetsState,
  type PixelRect,
} from './insets.ts';
import { DEVICE_SHOT_PATH, } from './paths.ts';
import {
  type AndroidImage,
  type AndroidSession,
  expectedAndroidImages,
} from './sessions.ts';
import type { AndroidViewName, } from './steps.ts';

/**
 Capture the display and check its orientation before either crop can hide a rotated guest.

 @param adb - emulator target

 @param displayId - display selected for the current posture

 @param image - dimensions promised by the session table

 @param raw - private path for the full frame

 @throws CheckFailureError when the pull fails or the display disagrees with the setup
 */
async function captureDisplay(
  {
    adb,
    displayId,
    image,
    raw,
  }: {
    readonly adb: AdbTarget;
    readonly displayId: string;
    readonly image: AndroidImage;
    readonly raw: string;
  },
): Promise<void> {
  await adbShell({
    target: adb,
    args: screencapWords({
      displayId,
      path: DEVICE_SHOT_PATH,
    }),
    timeoutMs: 120_000,
  },);
  /**
   What the pull printed and how it ended.
   */
  const pulled = await adbRun({
    target: adb,
    args: [
      'pull',
      DEVICE_SHOT_PATH,
      raw,
    ],
    timeoutMs: 120_000,
  },);
  if (pulled.status !== 0)
    throw new CheckFailureError(`adb pull failed: ${pulled.stderr}${pulled.stdout}`,);
  /**
   The uncropped display can be sideways even when a crop fits inside its edges.
   */
  const actual = await readPngFacts(raw,);
  expect({
    condition: (actual.width === image.displayWidthPx) && (actual.height === image.displayHeightPx),
    message: `${image.name} captured ${String(actual.width,)} by ${String(actual.height,)} pixels. `
      + `Expected ${String(image.displayWidthPx,)} by ${String(image.displayHeightPx,)}. Check the emulator rotation.`,
  },);
}

/**
 Shoots one view the platform draws in the app's own card: the display's own pixels, cropped to the rectangle the
 accessibility tree gives the card, with the crop checked against the file that was written.

 @param adb - the target that reaches the emulator

 @param displayId - the display to read

 @param entry - the session the shot belongs to

 @param pngDirectory - where the stripped PNG goes

 @param shotDirectory - where the raw display capture goes

 @param view - the view to shoot

 @param card - the card's rectangle in the display's own pixels

 @returns the PNG that was written, with its rectangle

 @throws CheckFailureError when the pull fails or the file is not the card's rectangle

 @example
 ```ts
 await shootCard({ adb, displayId, entry, pngDirectory, shotDirectory, view: 'notification', card, },);
 ```
 */
export async function shootCard(
  {
    adb,
    displayId,
    entry,
    pngDirectory,
    shotDirectory,
    view,
    card,
  }: {
    readonly adb: AdbTarget;
    readonly card: PixelRect;
    readonly displayId: string;
    readonly entry: AndroidSession;
    readonly pngDirectory: string;
    readonly shotDirectory: string;
    readonly view: AndroidViewName;
  },
): Promise<CapturedAndroidPng> {
  /**
   The table's promise about this shot.
   */
  const image = expectedAndroidImages()
    .find(function isThisShot(candidate,): boolean {
      return (candidate.view === view)
        && (candidate.setup === entry.setup)
        && (candidate.scheme === entry.scheme);
    },);
  if (image === undefined)
    throw new CheckFailureError(`the table promises no image for ${view} of ${entry.label}`,);
  /**
   Where this shot's raw display capture goes.
   */
  const raw = join(
    shotDirectory,
    `${image.name}.png`,
  );
  await captureDisplay({
    adb,
    displayId,
    image,
    raw,
  },);
  /**
   The strip the README links to.
   */
  const file = join(
    pngDirectory,
    `${image.name}.png`,
  );
  await cropPng({
    geometry: cropGeometry(card,),
    input: raw,
    output: file,
  },);
  /**
   What the stripped file holds, which is what the checks read.
   */
  const facts = await readPngFacts(file,);
  expect({
    condition: (facts.width === (card.right - card.left)) && (facts.height === (card.bottom - card.top)),
    message: `${file} is ${String(facts.width,)} by ${String(facts.height,)} but the card's rectangle is ${
      cropGeometry(card,)
    }`,
  },);
  expect({
    condition: facts.chunks
      .every(function isKept(chunk,): boolean {
        return [
          'IHDR',
          'IDAT',
          'IEND',
        ].includes(chunk,);
      },),
    message: `${file} holds more than IHDR, IDAT and IEND: ${facts.chunks
      .join(', ',)}`,
  },);
  return {
    crop: cropGeometry(card,),
    displayWidthCss: displayWidthCss({ pixels: facts.width, },),
    file,
    name: image.name,
    pixelHeight: facts.height,
    pixelWidth: facts.width,
  };
}

/**
 Shoots one view: the display's own pixels, cropped to the rectangle the platform's insets describe, with the crop
 checked against the file that was written.

 @param adb - the target that reaches the emulator

 @param displayId - the display to read

 @param entry - the session the shot belongs to

 @param pngDirectory - where the stripped PNG goes

 @param shotDirectory - where the raw display capture goes

 @param view - the view to shoot

 @returns the PNG that was written, with its rectangle

 @throws CheckFailureError when the pull fails, the insets cannot be read, or the file is not the cropped rectangle

 @example
 ```ts
 await shoot({ adb, displayId, entry, pngDirectory, shotDirectory, view: 'library', },);
 ```
 */
export async function shoot(
  {
    adb,
    displayId,
    entry,
    pngDirectory,
    shotDirectory,
    view,
  }: {
    readonly adb: AdbTarget;
    readonly displayId: string;
    readonly entry: AndroidSession;
    readonly pngDirectory: string;
    readonly shotDirectory: string;
    readonly view: AndroidViewName;
  },
): Promise<CapturedAndroidPng> {
  /**
   The table's promise about this shot.
   */
  const image = expectedAndroidImages()
    .find(function isThisShot(candidate,): boolean {
      return (candidate.view === view)
        && (candidate.setup === entry.setup)
        && (candidate.scheme === entry.scheme);
    },);
  if (image === undefined)
    throw new CheckFailureError(`the table promises no image for ${view} of ${entry.label}`,);
  /**
   Where this shot's raw display capture goes.
   */
  const raw = join(
    shotDirectory,
    `${image.name}.png`,
  );
  await captureDisplay({
    adb,
    displayId,
    image,
    raw,
  },);
  /**
   The rectangle the app draws in, as the platform reports it at this moment.
   */
  const rect = appContentRect(
    parseInsetsState(await adbShell({
      target: adb,
      args: [
        'dumpsys',
        'window',
      ],
      timeoutMs: 120_000,
    },),),
  );
  /**
   The strip the README links to.
   */
  const file = join(
    pngDirectory,
    `${image.name}.png`,
  );
  await cropPng({
    geometry: cropGeometry(rect,),
    input: raw,
    output: file,
  },);
  /**
   What the stripped file holds, which is what the checks read.
   */
  const facts = await readPngFacts(file,);
  expect({
    condition: (facts.width === (rect.right - rect.left)) && (facts.height === (rect.bottom - rect.top)),
    message: `${file} is ${String(facts.width,)} by ${String(facts.height,)} but the crop kept ${
      cropGeometry(rect,)
    }`,
  },);
  expect({
    condition: facts.chunks
      .every(function isKept(chunk,): boolean {
        return [
          'IHDR',
          'IDAT',
          'IEND',
        ].includes(chunk,);
      },),
    message: `${file} holds more than IHDR, IDAT and IEND: ${facts.chunks
      .join(', ',)}`,
  },);
  return {
    crop: cropGeometry(rect,),
    displayWidthCss: displayWidthCss({ pixels: facts.width, },),
    file,
    name: image.name,
    pixelHeight: facts.height,
    pixelWidth: facts.width,
  };
}
