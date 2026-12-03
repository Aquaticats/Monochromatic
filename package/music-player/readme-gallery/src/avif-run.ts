/**
 Searching the AVIF settings of every captured PNG of both halves, writing the AVIFs into the gallery's asset folder,
 recording every candidate measured, and writing the list of captures.

 @example
 ```ts
 import { runAvif, } from './avif-run.ts';

 await runAvif({ only: '', },);
 ```

 @packageDocumentation
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pathExists, } from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';

import { ANDROID_PNG_DIRECTORY, } from './android/paths.ts';
import { searchSettings, } from './avif-search.ts';
import {
  avifFileName,
  describeMeasurement,
  type Measurement,
  settingsName,
} from './avif-settings.ts';
import { renderCaptureList, } from './capture-list.ts';
import { PNG_DIRECTORY, } from './capture-run.ts';
import { galleryPaths, } from './gallery-paths.ts';
import {
  AVIF_WORK_DIRECTORY,
  type AvifRecord,
} from './records.ts';
import {
  readAndroidCapturesRecord,
  readCapturesRecord,
} from './records-readers.ts';

/**
 Searches the AVIF settings of every captured PNG of both halves, writes the AVIFs into the gallery's asset folder,
 records every candidate measured, and writes the list of captures.

 @param only - image name to search alone, or the empty string

 @throws CheckFailureError when a capture's PNG is missing, or no candidate reaches the threshold

 @example
 ```ts
 await runAvif({ only: '', },);
 ```
 */
export async function runAvif({ only, }: { readonly only: string },): Promise<void> {
  /**
   Tagged logger naming the command.
   */
  const rl = tagged({
    tag: runAvif.name,
    l: logger,
  },);
  /**
   The paths this command reads and writes.
   */
  const paths = galleryPaths();
  /**
   The desktop capture's record, absent when that capture has not run.
   */
  const desktop = await pathExists(paths.capturesRecord,)
    ? await readCapturesRecord(paths.capturesRecord,)
    : undefined;
  /**
   The Android capture's record, absent when that capture has not run.
   */
  const android = await pathExists(paths.androidCapturesRecord,)
    ? await readAndroidCapturesRecord(paths.androidCapturesRecord,)
    : undefined;
  if ((desktop === undefined) && (android === undefined))
    throw new CheckFailureError(
      `${paths.capturesRecord} and ${paths.androidCapturesRecord} are both missing; run a capture first`,
    );
  /**
   Where the candidates are worked in.
   */
  const workRoot = join(
    paths.scratchRoot,
    AVIF_WORK_DIRECTORY,
  );
  await mkdir(
    workRoot,
    { recursive: true, },
  );
  await mkdir(
    paths.assetDirectory,
    { recursive: true, },
  );

  /**
   Every image the search ran on, in the order of the two captures.
   */
  const searched: {
    chosen: Measurement;
    measurements: readonly Measurement[];
    name: string;
  }[] = [];
  /**
   Every image of both captures, with the PNG each comes from and what the search kept.
   */
  const listed = new Map<string, {
    avifBytes: number;
    avifScore: number;
    avifSettings: string;
  }>();
  for (const entry of [
    ...(desktop?.images ?? []).map(function desktopEntry(image,) {
      return {
        input: join(
          paths.buildRoot,
          PNG_DIRECTORY,
          `${image.name}.png`,
        ),
        name: image.name,
      };
    },),
    ...(android?.images ?? []).map(function androidEntry(image,) {
      return {
        input: join(
          paths.buildRoot,
          ANDROID_PNG_DIRECTORY,
          `${image.name}.png`,
        ),
        name: image.name,
      };
    },),
  ]) {
    if ((only !== '') && (entry.name !== only))
      continue;
    /**
     Whether the capture's PNG is there.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one capture's search at a time holds one capped job
    const present = await pathExists(entry.input,);
    expect({
      condition: present,
      message: `${entry.input} is not there; the capture that writes it must run first`,
    },);
    /**
     What the search measured and kept.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one capture at a time holds one capped job
    const report = await searchSettings({
      input: entry.input,
      output: join(
        paths.assetDirectory,
        avifFileName(entry.name,),
      ),
      workRoot,
    },);
    rl.info(`${entry.name}: ${describeMeasurement(report.chosen,)}`,);
    searched.push({
      chosen: report.chosen,
      measurements: report.measurements,
      name: entry.name,
    },);
    listed.set(
      entry.name,
      {
        avifBytes: report.chosen
          .bytes,
        avifScore: report.chosen
          .score,
        avifSettings: settingsName(report.chosen
          .settings,),
      },
    );
  }

  /**
   The record of every candidate measured.
   */
  const record: AvifRecord = { images: searched, };
  await writeFile(
    paths.avifRecord,
    `${JSON.stringify(
      record,
      null,
      2,
    )}\n`,
  );

  /**
   Every image of each capture, with the ones this run measured replaced.
   */
  const desktopImages = (desktop?.images ?? []).map(function withSearch(image,) {
    return {
      ...image,
      ...listed.get(image.name,),
    };
  },);
  /**
   The Android images, with what the search kept for each.
   */
  const androidImages = (android?.images ?? []).map(function withSearch(image,) {
    return {
      ...image,
      ...listed.get(image.name,),
    };
  },);
  await mkdir(
    dirname(paths.capturesDocument,),
    { recursive: true, },
  );
  await writeFile(
    paths.capturesDocument,
    renderCaptureList({
      ...desktop === undefined ? {} : {
        desktop: {
          images: desktopImages,
          summary: {
            avifSearched: searchedEvery(desktopImages,),
            commit: desktop.commit,
            host: desktop.host,
          },
        },
      },
      ...android === undefined ? {} : {
        android: {
          images: androidImages,
          summary: {
            avifSearched: searchedEvery(androidImages,),
            commit: android.commit,
            host: android.host,
          },
        },
      },
    },),
  );
  rl.info(`searched ${String(searched.length,)} images and wrote ${paths.capturesDocument}`,);
}

/**
 Captures the Android gallery and writes the record the AVIF command reads.

 @param only - session label to run alone, or the empty string

 @throws CheckFailureError when the APK or a library is missing, or a view is not what the table promises

 @example
 ```ts
 await runAndroidCapture({ only: '', },);
 ```
 */

/**
 Writes the list of captures from whichever capture records exist: the desktop half, the Android half, or both.

 Each capture writes the list when it finishes, so a reader who runs one platform's task gets that platform's images
 recorded with their pixel sizes and the width the README must give them, and the AVIF search rewrites it with the
 settings it kept.

 @throws CheckFailureError when no capture record exists at all

 @example
 ```ts
 await writeCaptureList();
 ```
 */
export async function writeCaptureList(): Promise<void> {
  /**
   The paths the list and the records live at.
   */
  const paths = galleryPaths();
  /**
   The desktop record, absent when that capture has not run.
   */
  const desktop = await pathExists(paths.capturesRecord,)
    ? await readCapturesRecord(paths.capturesRecord,)
    : undefined;
  /**
   The Android record, absent when that capture has not run.
   */
  const android = await pathExists(paths.androidCapturesRecord,)
    ? await readAndroidCapturesRecord(paths.androidCapturesRecord,)
    : undefined;
  if ((desktop === undefined) && (android === undefined))
    throw new CheckFailureError(
      `${paths.capturesRecord} and ${paths.androidCapturesRecord} are both missing; run a capture first`,
    );
  await mkdir(
    dirname(paths.capturesDocument,),
    { recursive: true, },
  );
  await writeFile(
    paths.capturesDocument,
    renderCaptureList({
      ...desktop === undefined ? {} : {
        desktop: {
          images: desktop.images,
          summary: {
            avifSearched: desktop.images
              .every(function hasAvif(image,): boolean {
                return image.avifBytes !== undefined;
              },),
            commit: desktop.commit,
            host: desktop.host,
          },
        },
      },
      ...android === undefined ? {} : {
        android: {
          images: android.images,
          summary: {
            avifSearched: android.images
              .every(function hasAvif(image,): boolean {
                return image.avifBytes !== undefined;
              },),
            commit: android.commit,
            host: android.host,
          },
        },
      },
    },),
  );
}

/**
 Whether the AVIF search measured every image of one half.

 @param images - that half's images

 @returns whether each image carries the size of the AVIF kept for it

 @example
 ```ts
 searchedEvery([{ avifBytes: 400, },]); // true
 ```
 */
function searchedEvery(images: readonly { readonly avifBytes?: number }[],): boolean {
  return images.every(function hasAvif(image,): boolean {
    return image.avifBytes !== undefined;
  },);
}
