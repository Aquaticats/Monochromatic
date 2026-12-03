/**
 The images each capture table promises whose PNG is not there yet, which says whether a capture is complete.

 @example
 ```ts
 import { missingCaptures, } from './missing.ts';

 await missingCaptures('/work/png',);
 ```

 @packageDocumentation
 */

import { join, } from 'node:path';

import { pathExists, } from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';

import { expectedAndroidImages, } from './android/sessions.ts';
import { expectedImages, } from './capture-sessions.ts';

/**
 The names of the promised images whose PNG a capture has not written.

 @param promised - the names the table promises

 @param pngDirectory - the directory the PNGs are in

 @returns the names of the missing PNGs

 @example
 ```ts
 await missingOf({ promised: ['a'], pngDirectory: '/work/png', },);
 ```
 */
async function missingOf(
  {
    promised,
    pngDirectory,
  }: {
    readonly pngDirectory: string;
    readonly promised: readonly string[];
  },
): Promise<readonly string[]> {
  /**
   Each promised image with whether its PNG is there, in the table's order.
   */
  const probed: readonly {
    readonly name: string;
    readonly present: boolean
  }[] = await Promise.all(
    promised.map(async function probe(name,): Promise<{
      readonly name: string;
      readonly present: boolean
    }> {
      return {
        name,
        present: await pathExists(join(
          pngDirectory,
          `${name}.png`,
        ),),
      };
    },),
  );
  return probed
    .filter(function isMissing(entry,): boolean {
      return !entry.present;
    },)
    .map(function nameOf(entry,) {
      return entry.name;
    },);
}

/**
 The desktop images the capture table promises whose PNG is not there yet.

 @param pngDirectory - the directory the PNGs are in

 @returns the names of the missing PNGs

 @example
 ```ts
 await missingCaptures('/work/png',);
 ```
 */
export async function missingCaptures(pngDirectory: string,): Promise<readonly string[]> {
  return missingOf({
    pngDirectory,
    promised: expectedImages()
      .map(function nameOf(image,) {
        return image.name;
      },),
  },);
}

/**
 The Android images the capture table promises whose PNG is not there yet.

 @param pngDirectory - the directory the Android PNGs are in

 @returns the names of the missing PNGs

 @example
 ```ts
 await missingAndroidCaptures('/work/android-png',);
 ```
 */
export async function missingAndroidCaptures(pngDirectory: string,): Promise<readonly string[]> {
  return missingOf({
    pngDirectory,
    promised: expectedAndroidImages()
      .map(function nameOf(image,) {
        return image.name;
      },),
  },);
}
