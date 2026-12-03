/**
 The three commands the package's tasks run: write the invented library, capture the desktop gallery, and search the AVIF
 settings of each capture.

 Each command reads and writes the paths `gallery-paths.ts` names, so a task started from anywhere lands in the same
 places, and the list of captures is written by the AVIF command from both records.

 @example
 ```ts
 import { runCapture, } from './gallery-run.ts';

 await runCapture({ only: '', },);
 ```

 @packageDocumentation
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { installedCompositorPath, } from '@monochromatic-dev/music-player-desktop-e2e/ts/compositor-path.ts';
import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pathExists, } from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';

import { searchSettings, } from './avif-search.ts';
import {
  avifFileName,
  describeMeasurement,
  type Measurement,
  settingsName,
} from './avif-settings.ts';
import { bytesOf, } from './capture-files.ts';
import {
  LIBRARY_DIRECTORY,
  LOOSE_LIBRARY_DIRECTORY,
  PNG_DIRECTORY,
} from './capture-run.ts';
import { captureDesktopGallery, } from './capture.ts';
import {
  type CaptureRunSummary,
  type ListedImage,
  renderCaptureList,
} from './capture-list.ts';
import { expectedImages, } from './capture-sessions.ts';
import { galleryPaths, } from './gallery-paths.ts';
import {
  buildLibrary,
  galleryEntries,
  looseOnlyEntries,
} from './library.ts';

/**
 Directory the AVIF candidate files are worked in, below the build root.
 */
export const AVIF_WORK_DIRECTORY = 'avif-work';

/**
 Number of characters of the commit the records name.
 */
export const SHORT_COMMIT_LENGTH = 12;

/**
 The record the capture command writes and the AVIF command reads.
 */
export type CapturesRecord = {
  readonly compositor: string;
  readonly commit: string;
  readonly images: readonly ListedImage[];
};

/**
 The record the AVIF command writes: what every capture was measured with and what was kept.
 */
export type AvifRecord = {
  readonly images: readonly {
    readonly chosen: Measurement;
    readonly measurements: readonly Measurement[];
    readonly name: string;
  }[];
};

/**
 Writes the invented library: the gallery library and the loose-only library the template editor capture needs.

 @throws CheckFailureError when `ffmpeg` fails on a file

 @example
 ```ts
 await runLibrary();
 ```
 */
export async function runLibrary(): Promise<void> {
  /**
   Tagged logger naming the command.
   */
  const rl = tagged({
    tag: runLibrary.name,
    l: logger,
  },);
  /**
   The paths this command writes.
   */
  const paths = galleryPaths();
  /**
   The gallery library's files, written one at a time.
   */
  const gallery = await buildLibrary({
    entries: galleryEntries(),
    root: join(
      paths.scratchRoot,
      LIBRARY_DIRECTORY,
    ),
  },);
  /**
   The loose-only library's files.
   */
  const loose = await buildLibrary({
    entries: looseOnlyEntries(),
    root: join(
      paths.scratchRoot,
      LOOSE_LIBRARY_DIRECTORY,
    ),
  },);
  rl.info(`wrote ${String(gallery.length,)} gallery tones and ${String(loose.length,)} loose ones`,);
}

/**
 The short commit the app was built from.

 The repository's own Git wrapper refuses a call from anywhere but the root of the tree ("not at the root of the git
 repository", `require-root`), so the call is made from the root and the folder argument is only what the root is
 looked up from.

 @param directory - a folder inside the repository

 @returns the abbreviated commit

 @example
 ```ts
 await shortCommit(packageRoot,); // '1d83d06e33'
 ```
 */
async function shortCommit(directory: string,): Promise<string> {
  /**
   What git answered.
   */
  const answer = await runCommand({
    command: 'git',
    args: [
      '-C',
      join(
        directory,
        '..',
        '..',
        '..',
      ),
      'rev-parse',
      `--short=${String(SHORT_COMMIT_LENGTH,)}`,
      'HEAD',
    ],
    cwd: directory,
  },);
  if (answer.status !== 0)
    throw new CheckFailureError(`git rev-parse failed: ${answer.stderr}`);
  return answer.stdout
    .trim();
}

/**
 The version line of the compositor the sessions are hosted by.

 @param searchPath - the `PATH` to find it on

 @returns its first version line

 @example
 ```ts
 await compositorVersion(process.env.PATH ?? '',);
 ```
 */
async function compositorVersion(searchPath: string,): Promise<string> {
  /**
   The compositor the toolchain installed.
   */
  const compositorPath = await installedCompositorPath({ searchPath, },);
  /**
   What it printed for `--version`.
   */
  const version = await runCommand({
    command: compositorPath,
    args: ['--version',],
  },);
  return version.stdout
    .trim()
    .split('\n',)[0]
    ?? compositorPath;
}

/**
 Captures the desktop gallery and writes the record the AVIF command reads.

 @param only - session label to run alone, or the empty string

 @throws CheckFailureError when the app is not built, the library is not written, or a view is not what the table
 promises

 @example
 ```ts
 await runCapture({ only: '', },);
 ```
 */
export async function runCapture({ only, }: { readonly only: string },): Promise<void> {
  /**
   Tagged logger naming the command.
   */
  const rl = tagged({
    tag: runCapture.name,
    l: logger,
  },);
  /**
   The paths this command uses.
   */
  const paths = galleryPaths();
  /**
   The PNGs the capture wrote.
   */
  const captured = await captureDesktopGallery({
    appDir: paths.appDirectory,
    only,
    outRoot: paths.buildRoot,
    scratchRoot: paths.scratchRoot,
  },);
  /**
   What the app was built from and which compositor hosted it, for the record and the list.
   */
  const summary = {
    commit: await shortCommit(paths.packageRoot,),
    compositor: await compositorVersion(process.env
      .PATH
      ?? '',),
  };
  /**
   The record's images, with the size of each PNG.
   */
  const images = await Promise.all(captured.map(async function listed(png,) {
    /**
     The table's entry for the image this PNG was shot for.
     */
    const image = expectedImages()
      .find(function isNamed(candidate,): boolean {
        return candidate.name === png.name;
      },);
    if (image === undefined)
      throw new CheckFailureError(`the capture wrote ${png.file}, which the table does not name`,);
    return {
      ...image,
      pngBytes: await bytesOf(png.file,),
    };
  },),);
  /**
   The record itself.
   */
  const record: CapturesRecord = {
    ...summary,
    images,
  };
  await mkdir(
    dirname(paths.capturesRecord,),
    { recursive: true, },
  );
  await writeFile(
    paths.capturesRecord,
    `${JSON.stringify(
      record,
      null,
      2,
    )}\n`,
  );
  rl.info(`wrote ${String(images.length,)} images and ${paths.capturesRecord}`,);
}

/**
 Reads the capture record.

 @param path - the record's file

 @returns the record

 @throws CheckFailureError when it is not there or is not readable as a record

 @example
 ```ts
 const record = await readCapturesRecord('/work/captures.json',);
 ```
 */
export async function readCapturesRecord(path: string,): Promise<CapturesRecord> {
  if (!await pathExists(path,))
    throw new CheckFailureError(
      `${path} is not there; capture the gallery first with `
        + '"mise run //package/music-player/readme-gallery:capture:desktop"',
    );
  /**
   The record as parsed JSON, whose shape the fields are read against by `narrowCapturesRecord`.
   */
  const parsed: unknown = JSON.parse(await readFile(
    path,
    'utf8',
  ),);
  if (!isCapturesRecord(parsed,))
    throw new CheckFailureError(`${path} is not a capture record: it holds no images list`,);
  return parsed;
}

/**
 Tells whether a decoded JSON value has the shape of a capture record.

 @param value - what `JSON.parse` returned

 @returns whether it holds the record's own fields

 @example
 ```ts
 isCapturesRecord({ commit: 'a', compositor: 'b', images: [], },); // true
 ```
 */
export function isCapturesRecord(value: unknown,): value is CapturesRecord {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return ('commit' in value)
    && ('compositor' in value)
    && ('images' in value)
    && Array.isArray(value.images,);
}

/**
 Searches the AVIF settings of every captured PNG, writes the AVIFs into the gallery's asset folder, records every
 candidate measured, and writes the list of captures.

 @param only - image name to search alone, or the empty string

 @throws CheckFailureError when the capture record is missing, a capture's PNG is missing, or no candidate reaches the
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
   What the capture recorded.
   */
  const captures = await readCapturesRecord(paths.capturesRecord,);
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
   Every image the search ran on, in the order of the capture.
   */
  const searched: {
    chosen: Measurement;
    measurements: readonly Measurement[];
    name: string;
  }[] = [];
  /**
   The capture's images, with what the search kept for each.
   */
  const listed: ListedImage[] = [];
  for (const image of captures.images) {
    if ((only !== '') && (image.name !== only))
      continue;
    /**
     The PNG capture this image came from.
     */
    const input = join(
      paths.buildRoot,
      PNG_DIRECTORY,
      `${image.name}.png`,
    );
    /**
     Whether the capture's PNG is there.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one capture's search at a time holds one capped job
    const present = await pathExists(input,);
    expect({
      condition: present,
      message: `${input} is not there; the capture that writes it must run first`,
    },);
    /**
     What the search measured and kept.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one capture at a time holds one capped job
    const report = await searchSettings({
      input,
      output: join(
        paths.assetDirectory,
        avifFileName(image.name,),
      ),
      workRoot,
    },);
    rl.info(`${image.name}: ${describeMeasurement(report.chosen,)}`,);
    searched.push({
      chosen: report.chosen,
      measurements: report.measurements,
      name: image.name,
    },);
    listed.push({
      ...image,
      avifBytes: report.chosen
        .bytes,
      avifScore: report.chosen
        .score,
      avifSettings: settingsName(report.chosen
        .settings,),
    },);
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
   Every image of the capture, with the ones this run measured replaced.
   */
  const all = captures.images
    .map(function withSearch(image,) {
      return listed.find(function isMeasured(candidate,): boolean {
        return candidate.name === image.name;
      },) ?? image;
    },);
  /**
   What the list names at its head.
   */
  const summary: CaptureRunSummary = {
    avifSearched: all.every(function hasAvif(image,): boolean {
      return image.avifBytes !== undefined;
    },),
    commit: captures.commit,
    compositor: captures.compositor,
  };
  await mkdir(
    dirname(paths.capturesDocument,),
    { recursive: true, },
  );
  await writeFile(
    paths.capturesDocument,
    renderCaptureList({
      images: all,
      summary,
    },),
  );
  rl.info(`searched ${String(searched.length,)} images and wrote ${paths.capturesDocument}`,);
}

/**
 The images the capture table promises whose PNG is not there yet, which says whether a capture is complete.

 @param pngDirectory - the directory the PNGs are in

 @returns the names of the missing PNGs

 @example
 ```ts
 await missingCaptures('/work/png',);
 ```
 */
export async function missingCaptures(pngDirectory: string,): Promise<readonly string[]> {
  /**
   Whether each promised image's PNG is there, in order.
   */
  const present = await Promise.all(expectedImages()
    .map(function probe(image,) {
      return pathExists(join(
        pngDirectory,
        `${image.name}.png`,
      ),);
    },),);
  return expectedImages()
    .filter(function isMissing(
      _image,
      index,
    ) {
      return present[index] !== true;
    },)
    .map(function nameOf(image,) {
      return image.name;
    },);
}
