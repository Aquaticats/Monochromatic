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
import {
  AVIF_WORK_DIRECTORY,
  type AvifRecord,
} from './records.ts';
import {
  readAndroidCapturesRecord,
  readAvifRecordOrNone,
  readCapturesRecord,
} from './records-readers.ts';

/**
 Choose images in capture order so a narrowed update can reuse every other measurement.

 @param names - recorded captures

 @param only - comma-separated names to search together or an empty string to search the full gallery

 @returns each requested name once

 @throws CheckFailureError for an unknown name

 @example
 ```ts
 selectedImages({ names: ['day', 'night',], only: 'night', },);
 ```
 */
export function selectedImages(
  {
    names,
    only,
  }: {
    readonly names: readonly string[];
    readonly only: string;
  },
): readonly string[] {
  if (only === '')
    return names;
  /**
   Validate every name before writing a file. Duplicate requests use one search.
   */
  const known = new Set(names,);
  /**
   A selection can span both platform records.
   */
  const requested = new Set(only.split(',',),);
  for (const name of requested) {
    if (!known.has(name,))
      throw new CheckFailureError(`No capture named "${name}". Use names from the capture list without extensions.`,);
  }
  return names.filter(function included(name,) {
    return requested.has(name,);
  },);
}

/**
 The AVIF record a run writes: for each image of the two captures, in their order, what this run measured, or else what
 an earlier run's record holds for it, so a run narrowed to one image keeps every other image's measurements.

 An image that neither run measured has no entry, and an entry of the earlier record whose image no capture holds any
 more is dropped, so the record never names a file the captures do not.

 @param names - every image of both captures, in the order the run walks them

 @param previous - the record an earlier run wrote, with no images when none did

 @param searched - what this run measured, which replaces the earlier run's entry for the same image

 @returns the record to write

 @example
 ```ts
 carriedAvifRecord({ names: ['a', 'b',], previous: { images: [a1, b1,], }, searched: [a2,], },); // { images: [a2, b1,] }
 ```
 */
export function carriedAvifRecord(
  {
    names,
    previous,
    searched,
  }: {
    readonly names: readonly string[];
    readonly previous: AvifRecord;
    readonly searched: AvifRecord['images'];
  },
): AvifRecord {
  /**
   The earlier run's entries by image name.
   */
  const earlier = new Map(previous.images
    .map(function byName(image,) {
      return [
        image.name,
        image,
      ] as const;
    },),);
  /**
   This run's entries by image name.
   */
  const fresh = new Map(searched.map(function byName(image,) {
    return [
      image.name,
      image,
    ] as const;
  },),);
  return {
    images: names.flatMap(function entryOf(name,) {
      /**
       The entry this image keeps: this run's, else the earlier run's, else none.
       */
      const kept = fresh.get(name,) ?? earlier.get(name,);
      return kept === undefined ? [] : [kept,];
    },),
  };
}

/**
 Searches the AVIF settings of every captured PNG of both halves, writes the AVIFs into the gallery's asset folder,
 records every candidate measured, and writes the list of captures.

 @param only - comma-separated names to refresh together or an empty string to search the whole gallery

 @throws CheckFailureError when a capture's PNG is missing, the earlier record is unreadable, or no candidate reaches the
 threshold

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
  /**
   Every image of both captures, in the order of the two captures, with the PNG each comes from.
   */
  const entries: readonly {
    readonly input: string;
    readonly name: string
  }[] = [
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
  const selected = new Set(selectedImages({
    names,
    only,
  },),);
  /**
   Each input has a different output and the search owns a private candidate directory.
   */
  const inputs = entries.filter(function wanted(entry,) {
    return selected.has(entry.name,);
  },);
  /**
   Keep full runs serial. In a named batch a single portrait scorer used 883296 KiB on 2026-12-18.
   Four such scorers fit within the 4 GiB set aside for scoring on the gallery host.
   */
  const batchSize = only === '' ? 1 : 4;
  for (let start = 0; start < inputs.length; start += batchSize) {
    /**
     Finish all encoders in this group before starting more or reporting a failed measurement.
     */
    const batch = inputs.slice(
      start,
      start + batchSize,
    );
    /**
     One measurement per file. Only this function writes the shared record.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- limit concurrent image searches to the current batch
    const results = await Promise.allSettled(batch.map(async function measure(entry,) {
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
