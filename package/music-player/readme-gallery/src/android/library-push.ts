/**
 Putting one library into the guest: the Music folder emptied and written again, MediaStore rescanned twice, the rows
 checked against the files the guest holds, and the music permission granted or refused.

 The guest's Music folder is emptied because MediaStore merges every folder it scans, and the two scans are the recorded
 method's: one file pushed to an emulator needs `scan_volume --arg external_primary` and a second scan before `is_music`
 and `duration` are filled, or the app reports an empty library.

 @example
 ```ts
 import { holdLibrary, } from './library-push.ts';

 await holdLibrary({ adb, library: 'gallery', galleryLibrary, looseLibrary },);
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

import {
  type AdbTarget,
  adbRun,
  adbShell,
} from './driver.ts';
import {
  APP_ID,
  DEVICE_LIBRARY_PATH,
  DISPLAY_SETTLE_MS,
} from './paths.ts';
import type { AndroidLibrary, } from './sessions.ts';

/**
 Makes the guest hold one library: the gallery library, the loose-only library, or no library at all, which is the
 device with its music permission refused.

 The guest's own Music folder is emptied and written again, because MediaStore merges every folder it scans, and the
 permission is revoked or granted after the files are in place.

 @param adb - the target that reaches the emulator

 @param library - which library the guest must hold afterwards

 @param galleryLibrary - the gallery library on this machine

 @param looseLibrary - the loose-only library on this machine

 @throws CheckFailureError when the push fails or MediaStore holds rows the pushed library does not name

 @example
 ```ts
 await holdLibrary({ adb, library: 'gallery', galleryLibrary: '/work/library', looseLibrary: '/work/loose-library', },);
 ```
 */
export async function holdLibrary(
  {
    adb,
    library,
    galleryLibrary,
    looseLibrary,
  }: {
    readonly adb: AdbTarget;
    readonly galleryLibrary: string;
    readonly library: AndroidLibrary;
    readonly looseLibrary: string;
  },
): Promise<void> {
  /**
   Tagged logger naming the library change.
   */
  const rl = tagged({
    tag: holdLibrary.name,
    l: logger,
  },);
  for (const args of [
    [
      'am',
      'force-stop',
      APP_ID,
    ],
    [
      'rm',
      '-rf',
      DEVICE_LIBRARY_PATH,
    ],
    [
      'mkdir',
      '-p',
      DEVICE_LIBRARY_PATH,
    ],
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the guest answers one command at a time
    await adbShell({
      target: adb,
      args,
    },);
  }
  if (library === 'none') {
    await adbShell({
      target: adb,
      args: [
        'pm',
        'revoke',
        APP_ID,
        'android.permission.READ_MEDIA_AUDIO',
      ],
    },);
    rl.info('the guest holds no library: the music permission is refused',);
    return;
  }
  /**
   The library this machine wrote, which the guest is given.
   */
  const source = library === 'gallery' ? galleryLibrary : looseLibrary;
  /**
   What the push printed and how it ended.
   */
  const pushed = await adbRun({
    target: adb,
    args: [
      'push',
      `${source}/.`,
      `${DEVICE_LIBRARY_PATH}/`,
    ],
    timeoutMs: 600_000,
  },);
  if (pushed.status !== 0)
    throw new CheckFailureError(`adb push failed: ${pushed.stderr}${pushed.stdout}`,);
  for (const scan of [
    1,
    2
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the recorded method's two scans, one after the other
    await adbShell({
      target: adb,
      args: [
        'content',
        'call',
        '--uri',
        'content://media/external_primary',
        '--method',
        'scan_volume',
        '--arg',
        'external_primary',
      ],
    },);
    rl.debug(`scan ${String(scan,)} sent`,);
  }
  await wait(DISPLAY_SETTLE_MS,);
  /**
   The names MediaStore answers with.
   */
  /**
   The `Row: n name=x` line `content query` prints for each row MediaStore holds.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- `content query` prints one fixed `Row: n name=x` line per row
  const rowPattern = /Row: \d+ _display_name=(?<name>[^,\n]+)/gu;
  /**
   The display names MediaStore answered with, one per row it holds.
   */
  const held = [...(await adbShell({
    target: adb,
    args: [
      'content',
      'query',
      '--uri',
      'content://media/external_primary/audio/media',
      '--projection',
      '_display_name',
    ],
    timeoutMs: 120_000,
  },)).matchAll(rowPattern,),]
    .map(function nameOf(match,) {
      return match[1] ?? '';
    },);
  /**
   The file names the guest holds, read from the guest's own copy so the check compares what was pushed.
   */
  const pushedFiles = await pushedNames({ adb, },);
  expect({
    condition: (held.length === pushedFiles.length)
      && pushedFiles.every(function isHeld(name,): boolean {
        return held.includes(name,);
      },),
    message: `MediaStore holds ${String(held.length,)} rows for ${String(pushedFiles.length,)} pushed files`,
  },);
  await adbShell({
    target: adb,
    args: [
      'pm',
      'grant',
      APP_ID,
      'android.permission.READ_MEDIA_AUDIO',
    ],
  },);
  rl.info(`the guest holds ${String(pushedFiles.length,)} files of the ${library} library`,);
}

/**
 The `.flac` file names the guest holds in its Music folder.

 @param adb - the target that reaches the emulator

 @returns the file names, as the guest lists them

 @throws CheckFailureError when the guest lists no file

 @example
 ```ts
 await pushedNames({ adb, },);
 ```
 */
async function pushedNames({ adb, }: { readonly adb: AdbTarget },): Promise<readonly string[]> {
  /**
   What the guest listed.
   */
  const listed = await adbShell({
    target: adb,
    args: [
      'find',
      DEVICE_LIBRARY_PATH,
      '-name',
      '*.flac',
      '-type',
      'f',
    ],
    timeoutMs: 120_000,
  },);
  /**
   The names of the files the guest holds.
   */
  const names = listed.split('\n',)
    .map(function nameOf(path,) {
      return path.slice(path.lastIndexOf('/',) + 1,);
    },)
    .filter(function isNamed(name,): boolean {
      return name !== '';
    },);
  if (names.length === 0)
    throw new CheckFailureError(`the guest holds no .flac file under ${DEVICE_LIBRARY_PATH}`,);
  return names;
}
