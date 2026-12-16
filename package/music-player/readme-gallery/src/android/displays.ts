/**
 The display side of an emulator: which physical display ids it reports, and the `screencap` words that read one of
 them.

 The ids are not indices but stable per-display ports, so a capture names the display it wants and never reads the wrong
 panel's pixels.

 @example
 ```ts
 import { displayIds, } from './displays.ts';

 await displayIds(adb,); // ['4619827259835644672', '4619827551948147201']
 ```

 @packageDocumentation
 */

import {
  CheckFailureError,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import {
  type AdbTarget,
  adbShell,
} from './driver.ts';

/**
 The `adb shell` words that read one display's own pixels into a file on the device.

 @param displayId - the physical display id `screencap -d` takes

 @param path - where the device writes the capture

 @returns the shell command's words

 @example
 ```ts
 screencapWords({ displayId: '4619827259835644672', path: '/sdcard/shot.png', },);
 ```
 */
export function screencapWords(
  {
    displayId,
    path,
  }: {
    readonly displayId: string;
    readonly path: string;
  },
): readonly string[] {
  return [
    'screencap',
    '-p',
    '-d',
    displayId,
    path,
  ];
}

/**
 The physical display ids one emulator reports, in the order `dumpsys SurfaceFlinger --display-id` prints them.

 The ids are not indices: they are stable per display port, and a capture names the one whose port belongs to the
 display it wants, so a cover capture never reads the inner panel's pixels.

 @param adb - the target that reaches the emulator

 @returns the display ids, largest port last

 @throws CheckFailureError when the guest reports no display

 @example
 ```ts
 await displayIds(adb,); // ['4619827259835644672', '4619827551948147201']
 ```
 */
export async function displayIds(adb: AdbTarget,): Promise<readonly string[]> {
  /**
   What the display service printed.
   */
  const listing = await adbShell({
    target: adb,
    args: [
      'dumpsys',
      'SurfaceFlinger',
      '--display-id',
    ],
  },);
  /**
   Every display the guest has, with its port.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- one fixed line per display, read in one pass
  const found = [...listing.matchAll(/^Display (?<id>\d+) \(HWC display (?<port>\d+)\)/gmu),]
    .map(function rowOf(match,): {
      readonly id: string;
      readonly port: number
    } {
      return {
        id: match.groups
          ?.id
          ?? '',
        port: Number(match.groups
          ?.port,),
      };
    },)
    .toSorted(function byPort(
      left,
      right,
    ) {
      return left.port - right.port;
    },);
  if (found.length === 0)
    throw new CheckFailureError(`no display was listed by dumpsys SurfaceFlinger --display-id:\n${listing}`,);
  return found.map(function idOf(row,) {
    return row.id;
  },);
}
