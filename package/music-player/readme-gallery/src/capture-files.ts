/**
 Writing and measuring one gallery file: stripping a compositor screenshot's metadata and reading the size it came out
 at.

 @example
 ```ts
 import { stripPng, } from './capture-files.ts';

 await stripPng({ input: '/work/shots/raw.png', output: '/work/png/stripped.png', },);
 ```

 @packageDocumentation
 */

import {
  mkdir,
  stat,
} from 'node:fs/promises';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import { PROGRAMS, } from './programs.ts';

/**
 Strips a screenshot's metadata with the system ImageMagick, the way the recorded gallery did, so the committed file
 holds no date, time or device table.

 The color type is fixed at 6 (truecolour with alpha) rather than left to ImageMagick, which writes a paletted file for
 an image of 256 colours or fewer and then adds a `PLTE` chunk: a page that is mostly one flat surface, such as the
 Licenses page, came out that way, and the gallery's chunk check keeps only `IHDR`, `IDAT` and `IEND`.

 @param input - the compositor's own PNG

 @param output - the file to write

 @throws CheckFailureError when ImageMagick fails

 @example
 ```ts
 await stripPng({ input: '/work/shots/raw.png', output: '/work/png/stripped.png', },);
 ```
 */
export async function stripPng(
  {
    input,
    output,
  }: {
    readonly input: string;
    readonly output: string;
  },
): Promise<void> {
  /**
   What ImageMagick printed.
   */
  const stripped = await runCommand({
    command: PROGRAMS.magick,
    args: [
      input,
      '-strip',
      '-define',
      'png:exclude-chunks=date,time',
      '-define',
      'png:color-type=6',
      output,
    ],
  },);
  if (stripped.status !== 0)
    throw new CheckFailureError(
      `${PROGRAMS.magick} failed with status ${String(stripped.status,)} stripping ${input}: ${stripped.stderr}`,
    );
}

/**
 The size of one file in bytes, which the capture list reports.

 @param path - the file

 @returns its size in bytes

 @example
 ```ts
 await bytesOf('/work/png/desktop-library-two-pane-light.png',);
 ```
 */
export async function bytesOf(path: string,): Promise<number> {
  return (await stat(path,)).size;
}

/**
 Makes the directory a capture writes its files into.

 @param directory - the directory

 @example
 ```ts
 await makeDirectory('/work/png',);
 ```
 */
export async function makeDirectory(directory: string,): Promise<void> {
  await mkdir(
    directory,
    { recursive: true, },
  );
}

/**
 Crops a device screenshot to the app's own rectangle and strips its metadata: what the Android gallery keeps, with the
 status bar, the display cutout and the navigation bar outside the kept rectangle.

 @param input - the device's own PNG of the whole display

 @param output - the file to write

 @param geometry - the crop geometry `cropGeometry` built from the platform's insets, `<width>x<height>+<x>+<y>`

 @throws CheckFailureError when ImageMagick fails

 @example
 ```ts
 await cropPng({ input: '/work/shots/inner.png', output: '/work/png/android.png', geometry: '2076x1938+0+136', },);
 ```
 */
export async function cropPng(
  {
    input,
    output,
    geometry,
  }: {
    readonly geometry: string;
    readonly input: string;
    readonly output: string;
  },
): Promise<void> {
  /**
   What ImageMagick printed.
   */
  const cropped = await runCommand({
    command: PROGRAMS.magick,
    args: [
      input,
      '-crop',
      geometry,
      '+repage',
      '-strip',
      '-define',
      'png:exclude-chunks=date,time',
      '-define',
      'png:color-type=6',
      output,
    ],
  },);
  if (cropped.status !== 0)
    throw new CheckFailureError(
      `${PROGRAMS.magick} failed with status ${String(cropped.status,)} cropping ${input}: ${cropped.stderr}`,
    );
}
