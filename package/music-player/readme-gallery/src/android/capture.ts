/**
 The Android capture's own run: the libraries it opens, the emulators it drives per device, and the PNGs it promises.

 It is the Android half of `../capture.ts`: that module starts a compositor per session and shoots its window, and this
 one starts an emulator per device, prepares its guest, and hands each session to `./session.ts`.

 @example
 ```ts
 import { captureAndroidGallery, } from './capture.ts';

 const pngs = await captureAndroidGallery({
   apkPath: '../android-app/app/build/outputs/apk/debug/app-debug.apk',
   galleryLibrary: '/work/library',
   looseLibrary: '/work/loose-library',
   outRoot: 'target/gallery',
   scratchRoot: '/work/scratch',
   only: '',
 },);
 ```

 @packageDocumentation
 */

import { join, } from 'node:path';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import {
  ensureDirectory,
  pathExists,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';

import type {
  AndroidCaptureRequest,
  CapturedAndroidPng,
} from './capture-types.ts';
import {
  applySetup,
  prepareDevice,
} from './device.ts';
import { startEmulator, } from './emulator.ts';
import type { EmulatorRequest, } from './emulator-types.ts';
import { holdLibrary, } from './library-push.ts';
import {
  ANDROID_PNG_DIRECTORY,
  ANDROID_SHOT_DIRECTORY,
  TABLETOP_MARKER,
} from './paths.ts';
import { runOneAndroidSession, } from './session.ts';
import {
  type AndroidLibrary,
  type AndroidSession,
  expectedAndroidImages,
  sessionsOfDevice,
} from './sessions.ts';
import {
  ANDROID_DEVICES,
  SETUPS,
  SETUPS_WAITING_FOR_ANOTHER_ROUND,
} from './setups.ts';
import { drawsTabletopBand, } from './tabletop.ts';

/**
 Captures the Android gallery and returns the PNGs it wrote, in the order the table shot them.

 @param request - where the app and the libraries are, and where the files go

 @returns one entry per shot, with the rectangle the file kept

 @throws CheckFailureError when the APK or a library is missing, an emulator does not boot, the guest holds a library
 other than the invented one, a label never arrives, or a PNG is not the size the platform's own insets promise

 @example
 ```ts
 const pngs = await captureAndroidGallery(request,);
 ```
 */
export async function captureAndroidGallery(
  request: AndroidCaptureRequest,
): Promise<readonly CapturedAndroidPng[]> {
  /**
   Tagged logger naming the capture.
   */
  const rl = tagged({
    tag: captureAndroidGallery.name,
    l: logger,
  },);
  expect({
    condition: await pathExists(request.apkPath,),
    message: `the debug APK ${request.apkPath} does not exist; build it with `
      + '"mise run //package/music-player/android-app:build" before capturing',
  },);
  /**
   The first file of each library, which says the `library` task has run.
   */
  const firstFiles = [
    join(
      request.galleryLibrary,
      'Amber Hour.flac',
    ),
    join(
      request.looseLibrary,
      'Alder Frost.flac',
    ),
  ];
  /**
   Whether each of them is there.
   */
  const present = await Promise.all(firstFiles.map(function probe(path,) {
    return pathExists(path,);
  },),);
  firstFiles.forEach(function expectPresent(
    path,
    index,
  ) {
    expect({
      condition: present[index] === true,
      message: `the library holds no ${path}; write both with `
        + '"mise run //package/music-player/readme-gallery:library" before capturing',
    },);
  },);
  /**
   Where the stripped PNGs go.
   */
  const pngDirectory = join(
    request.outRoot,
    ANDROID_PNG_DIRECTORY,
  );
  /**
   Where the raw display captures and the emulator logs go.
   */
  const shotDirectory = join(
    request.outRoot,
    ANDROID_SHOT_DIRECTORY,
  );
  /**
   Where the emulators, their AVD copies and their private homes go.
   */
  const androidRoot = join(
    request.scratchRoot,
    'android',
  );
  await Promise.all([
    ensureDirectory(pngDirectory,),
    ensureDirectory(shotDirectory,),
    ensureDirectory(androidRoot,),
  ],);

  /**
   Every PNG the capture wrote, in order.
   */
  const captured: CapturedAndroidPng[] = [];
  for (const device of ANDROID_DEVICES) {
    /**
     The sessions of this device the caller asked for.
     */
    const sessions = sessionsToRun({
      only: request.only,
      sessions: sessionsOfDevice(device,),
    },);
    if (sessions.length === 0)
      continue;
    /**
     What this device's launch needs.
     */
    const launch: EmulatorRequest = {
      androidRoot,
      logDirectory: shotDirectory,
    };
    /**
     This device's emulator, which the block below ends when it finishes or throws.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one emulator at a time keeps a capture to one capped guest
    await using emulator = await startEmulator({
      device,
      request: launch,
    },);
    {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the guest is prepared once, before its sessions
      await prepareDevice({
        adb: emulator.adb,
        apkPath: request.apkPath,
      },);
      /**
       The library the guest holds right now, which a session changes only when it names another.
       */
      let held: AndroidLibrary | 'unset' = 'unset';
      /**
       The rotations already asked of the emulator, modulo four, so a later setup rotates the difference rather than
       assuming where it started.
       */
      let rotations = 0;
      for (const entry of sessions) {
        if (SETUPS_WAITING_FOR_ANOTHER_ROUND.includes(entry.setup,)) {
          /**
           Whether the installed app draws E3's hinge band, which decides if this session is shot at all.
           */
          // oxlint-disable-next-line eslint/no-await-in-loop -- the check starts the app once, before its sessions
          const drawsBand = await drawsTabletopBand({
            adb: emulator.adb,
            rotations,
            setup: SETUPS[entry.setup],
          },);
          if (!drawsBand) {
            rl.info(
              `session ${entry.label}: skipped, the app logs no "${TABLETOP_MARKER}" yet, so the tabletop views wait`,
            );
            continue;
          }
        }
        // oxlint-disable-next-line eslint/no-await-in-loop -- each session's state follows the one before it
        rotations = await applySetup({
          adb: emulator.adb,
          rotations,
          scheme: entry.scheme,
          setup: SETUPS[entry.setup],
        },);
        if (held !== entry.library) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- the guest holds one library at a time
          await holdLibrary({
            adb: emulator.adb,
            galleryLibrary: request.galleryLibrary,
            library: entry.library,
            looseLibrary: request.looseLibrary,
          },);
          held = entry.library;
        }
        // oxlint-disable-next-line eslint/no-await-in-loop -- one session at a time drives one emulator
        captured.push(...await runOneAndroidSession({
          adb: emulator.adb,
          device,
          entry,
          pngDirectory,
          shotDirectory,
        },),);
      }
    }
  }
  rl.info(`captured ${String(captured.length,)} Android views`,);
  return captured;
}

/**
 The sessions a run captures, filtered to one label when the caller named one.

 @param only - the label to run alone, or the empty string

 @param sessions - every session of the table for one device

 @returns the sessions to run

 @throws CheckFailureError when the label names no Android session at all

 @example
 ```ts
 sessionsToRun({ only: 'fold-cover-light', sessions: sessionsOfDevice('fold',), },).length; // 1
 ```
 */
export function sessionsToRun(
  {
    only,
    sessions,
  }: {
    readonly only: string;
    readonly sessions: readonly AndroidSession[];
  },
): readonly AndroidSession[] {
  if (only === '')
    return sessions;
  /**
   The sessions whose label the caller named.
   */
  const named = sessions.filter(function matchesLabel(entry,): boolean {
    return entry.label === only;
  },);
  /**
   Whether the name belongs to a session of another device, which is not this device's to run.
   */
  const elsewhere = expectedAndroidImages()
    .some(function isNamed(image,): boolean {
      return image.name === only;
    },);
  if ((named.length === 0) && elsewhere)
    return [];
  if (named.length === 0)
    throw new CheckFailureError(
      `no Android session is named ${only}; the labels of this device are ${
        sessions.map(function labelOf(entry,) {
          return entry.label;
        },)
          .join(', ',)
      }`,
    );
  return named;
}
