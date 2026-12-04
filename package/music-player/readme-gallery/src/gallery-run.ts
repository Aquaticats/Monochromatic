/**
 The commands the package's tasks run for the libraries and the two captures: write the invented library, capture the
 desktop gallery, and capture the Android gallery.

 The AVIF search lives in `./avif-run.ts`, and the records the two captures write are read there and in
 `./records-readers.ts`, so each file states what it does.

 @example
 ```ts
 import { runCapture, } from './gallery-run.ts';

 await runCapture({ only: '', },);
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

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { installedCompositorPath, } from '@monochromatic-dev/music-player-desktop-e2e/ts/compositor-path.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pathExists, } from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';

import { emulatorSdkRoot, } from './android/avd.ts';
import { writeCaptureList, } from './avif-run.ts';
import { captureAndroidGallery, } from './android/capture.ts';
import type { CapturedAndroidPng, } from './android/capture-types.ts';
import {
  type AndroidImage,
  expectedAndroidImages,
} from './android/sessions.ts';
import { bytesOf, } from './capture-files.ts';
import {
  LIBRARY_DIRECTORY,
  LOOSE_LIBRARY_DIRECTORY,
} from './capture-run.ts';
import { captureDesktopGallery, } from './capture.ts';
import { expectedImages, } from './capture-sessions.ts';
import { galleryPaths, } from './gallery-paths.ts';
import {
  buildLibrary,
  galleryEntries,
  looseOnlyEntries,
} from './library.ts';
import {
  type AndroidCapturesRecord,
  type CapturesRecord,
  SHORT_COMMIT_LENGTH,
} from './records.ts';
import { readAndroidCapturesRecord, } from './records-readers.ts';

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
    host: await compositorVersion(process.env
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
  await writeCaptureList();
  rl.info(`wrote ${String(images.length,)} images and ${paths.capturesRecord}`,);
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
export async function runAndroidCapture({ only, }: { readonly only: string },): Promise<void> {
  /**
   Tagged logger naming the command.
   */
  const rl = tagged({
    tag: runAndroidCapture.name,
    l: logger,
  },);
  /**
   The paths this command uses.
   */
  const paths = galleryPaths();
  /**
   The PNGs the capture wrote.
   */
  const captured = await captureAndroidGallery({
    apkPath: join(
      paths.androidAppDirectory,
      'app',
      'build',
      'outputs',
      'apk',
      'debug',
      'app-debug.apk',
    ),
    galleryLibrary: join(
      paths.scratchRoot,
      LIBRARY_DIRECTORY,
    ),
    looseLibrary: join(
      paths.scratchRoot,
      LOOSE_LIBRARY_DIRECTORY,
    ),
    only,
    outRoot: paths.buildRoot,
    scratchRoot: paths.scratchRoot,
  },);
  /**
   The record's images, with the size of each PNG and the rectangle it kept.
   */
  const images = await Promise.all(captured.map(async function listed(png: CapturedAndroidPng,) {
    /**
     The table's entry for the image this PNG was shot for.
     */
    const image = expectedAndroidImages()
      .find(function isNamed(candidate,): boolean {
        return candidate.name === png.name;
      },);
    if (image === undefined)
      throw new CheckFailureError(`the capture wrote ${png.file}, which the table does not name`,);
    return {
      ...image,
      crop: png.crop,
      displayWidthCss: png.displayWidthCss,
      pixelHeight: png.pixelHeight,
      pixelWidth: png.pixelWidth,
      pngBytes: await bytesOf(png.file,),
    };
  },),);
  /**
   The record's images this run did not re-shoot, which a run of one session leaves alone.
   */
  const unshot = await keptAndroidImages({
    images,
    path: paths.androidCapturesRecord,
  },);
  /**
   What the app was built from and which emulators hosted the sessions, for the record and the list.
   */
  const record: AndroidCapturesRecord = {
    commit: await shortCommit(paths.packageRoot,),
    host: await emulatorVersion(),
    images: [
      ...unshot,
      ...images,
    ],
  };
  await mkdir(
    dirname(paths.androidCapturesRecord,),
    { recursive: true, },
  );
  await writeFile(
    paths.androidCapturesRecord,
    `${JSON.stringify(
      record,
      null,
      2,
    )}\n`,
  );
  await writeCaptureList();
  rl.info(
    `wrote ${String(images.length,)} Android images and ${paths.androidCapturesRecord}, `
      + `keeping ${String(unshot.length,)} it did not shoot`,
  );
}

/**
 Reads the Android record's images that this run did not re-shoot.

 A run of one session writes only that session's images, and a reader of the record must still see every frame the last
 full run produced, so the record is the union of both: the file's own entries that this run did not shoot, in the
 table's order, followed by the images this run wrote.

 @param images - the images this run wrote

 @param path - the record's file, which may not exist yet

 @returns the file's other images, in the table's order

 @example
 ```ts
 await keptAndroidImages({ images, path: 'target/gallery/android-captures.json', },);
 ```
 */
async function keptAndroidImages(
  {
    images,
    path,
  }: {
    readonly images: readonly { readonly name: string }[];
    readonly path: string;
  },
): Promise<AndroidCapturesRecord['images']> {
  if (!await pathExists(path,))
    return [];
  /**
   The record as it was before this run.
   */
  const before = await readAndroidCapturesRecord(path,);
  /**
   The names this run wrote, which the file's copy of them no longer describes.
   */
  const shot = new Set(images.map(function nameOf(image,) {
    return image.name;
  },),);
  /**
   The file's own entries by name, which carry the sizes their runs measured.
   */
  const sized = new Map(before.images
    .map(function byName(image,) {
      return [
        image.name,
        image,
      ] as const;
    },),);
  return expectedAndroidImages()
    .filter(function isKept(image,): boolean {
      /**
       The file's own entry for this image, absent when no run recorded it.
       */
      const there = sized.get(image.name,);
      if (there === undefined)
        return false;
      return !shot.has(image.name,);
    },)
    .map(function keptImage(image,): AndroidCapturesRecord['images'][number] {
      /**
       The file's entry for this image, which the filter above has just proved is there.
       */
      const recorded = sized.get(image.name,);
      if (recorded === undefined)
        throw new CheckFailureError(`${path} holds no ${image.name}`,);
      return recorded;
    },);
}

/**
 The version line of the emulator the Android sessions were hosted by.

 @returns its first version line, or the emulator's path when it prints none

 @example
 ```ts
 await emulatorVersion();
 ```
 */
async function emulatorVersion(): Promise<string> {
  /**
   The SDK that holds the emulator.
   */
  const sdk = await emulatorSdkRoot();
  /**
   What it printed for `-version`.
   */
  const version = await runCommand({
    command: join(
      sdk,
      'emulator',
      'emulator',
    ),
    args: ['-version',],
    timeoutMs: 60_000,
  },);
  return version.stdout
    .split('\n',)
    .find(function isVersionLine(line,): boolean {
      return line.trim() !== '';
    },)
    ?.trim()
    ?? sdk;
}
