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
import { join, } from 'node:path';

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
import {
  createConcurrencyGate,
  hostAvifConcurrency,
  sortByPixelAreaDesc,
} from './avif-concurrency-limit.ts';
import { searchSettings, } from './avif-search.ts';
import {
  avifFileName,
  describeMeasurement,
  type Measurement,
  settingsName,
} from './avif-settings.ts';
import { renderCaptureList, } from './capture-list.ts';
import { writeCapturesDocument, } from './captures-document.ts';
import { PNG_DIRECTORY, } from './capture-run.ts';
import { galleryPaths, } from './gallery-paths.ts';
import { carriedAvifRecord, } from './avif-record-merge.ts';
import {
  AVIF_WORK_DIRECTORY,
} from './records.ts';
import {
  readAndroidCapturesRecord,
  readAvifRecordOrNone,
  readCapturesRecord,
} from './records-readers.ts';

import { selectedGalleryNames, } from './selected-gallery-names.ts';

export { carriedAvifRecord, } from './avif-record-merge.ts';

/**
 Searches the AVIF settings of every captured PNG of both halves, writes the AVIFs into the gallery's asset folder,
 records every candidate measured, and writes the list of captures.

  @param concurrency - optional override for the shared candidate slot cap; defaults to the host's CPU count and
 available memory budget (1 GiB per slot)

 @param only - comma-separated names to refresh together or an empty string to search the whole gallery

 @throws CheckFailureError when a capture's PNG is missing, the earlier record is unreadable, or no candidate reaches the
 threshold

 @example
 ```ts
 await runAvif({ only: '', },);
 ```
 */
export async function runAvif(
  {
    concurrency,
    only,
  }: {
    readonly concurrency?: number;
    readonly only: string;
  },
): Promise<void> {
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
  /**
   Every image of both captures, in the order of the two captures, with the PNG each comes from and its dimensions.
   */
  const entries: readonly {
    readonly input: string;
    readonly name: string;
    readonly pixelHeight: number;
    readonly pixelWidth: number;
  }[] = [
    ...(desktop?.images ?? []).map(function desktopEntry(image,) {
      return {
        input: join(
          paths.buildRoot,
          PNG_DIRECTORY,
          `${image.name}.png`,
        ),
        name: image.name,
        pixelHeight: image.pixelHeight,
        pixelWidth: image.pixelWidth,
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
        pixelHeight: image.pixelHeight,
        pixelWidth: image.pixelWidth,
      };
    },),
  ];
  /**
   What an earlier run measured, which a run narrowed by `only` keeps for every image it does not search again.
   */
  const previous = await readAvifRecordOrNone(paths.avifRecord,);
  /**
   Entries requested by this run. Use the same ordering for the final record.
   */
  const names = entries.map(function nameOf(entry,) {
    return entry.name;
  },);
  /**
   Capture names selected for measurement.
   */
  const selected = new Set(selectedGalleryNames({
    names,
    only,
  },),);
  /**
   Each input has a different output and owns a private candidate directory.
   Largest images start first so none finishes alone at the tail of the run.
   */
  const inputs = sortByPixelAreaDesc(entries.filter(function wanted(entry,) {
    return selected.has(entry.name,);
  },),);
  /**
   Shared slot cap across all images and their concurrent widening candidates.
   */
  const limit = concurrency ?? await hostAvifConcurrency();
  /**
   Shared gate with no batch barrier: as soon as any candidate ends, the next waiting candidate starts.
   */
  const runLimited = createConcurrencyGate(limit,);
  rl.info(`searching ${String(inputs.length,)} images with up to ${String(limit,)} concurrent candidates`,);
  /**
   One measurement per file. Only this function writes the shared record.
   */
  const results = await Promise.allSettled(inputs.map(async function measure(entry,) {
    /**
     Whether the capture's PNG is there.
     */
    const present = await pathExists(entry.input,);
    expect({
      condition: present,
      message: `${entry.input} is missing. Run the capture that writes it first.`,
    },);
    /**
     What the search measured and kept.
     */
    const report = await searchSettings({
      input: entry.input,
      output: join(
        paths.assetDirectory,
        avifFileName(entry.name,),
      ),
      runLimited,
      workRoot,
    },);
    rl.info(`${entry.name}: ${describeMeasurement(report.chosen,)}`,);
    return {
      chosen: report.chosen,
      measurements: report.measurements,
      name: entry.name,
    };
  },),);
  for (const result of results) {
    if (result.status === 'rejected')
      throw result.reason;
    searched.push(result.value,);
  }

  /**
   The record of every candidate measured, this run's and, for the images it did not search, the earlier run's.
   */
  const record = carriedAvifRecord({
    names,
    previous,
    searched,
  },);
  for (const image of record.images) {
    listed.set(
      image.name,
      {
        avifBytes: image.chosen
          .bytes,
        avifScore: image.chosen
          .score,
        avifSettings: settingsName(image.chosen
          .settings,),
      },
    );
  }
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
  await writeCapturesDocument({
    path: paths.capturesDocument,
    markdown: renderCaptureList({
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
  },);
  rl.info(`searched ${String(searched.length,)} images and wrote ${paths.capturesDocument}`,);
}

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
  await writeCapturesDocument({
    path: paths.capturesDocument,
    markdown: renderCaptureList({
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
  },);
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
