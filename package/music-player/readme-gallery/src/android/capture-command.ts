/**
 The `capture-android` command: captures the Android gallery and writes the record the AVIF command reads.

 @example
 ```ts
 import { runAndroidCapture, } from './capture-command.ts';

 await runAndroidCapture({ only: '', },);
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
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import { bytesOf, } from '../capture-files.ts';
import { androidRecordImages, } from '../capture-record-images.ts';
import {
  LIBRARY_DIRECTORY,
  LOOSE_LIBRARY_DIRECTORY,
} from '../capture-run.ts';
import { writeCaptureList, } from '../captures-document.ts';
import { galleryPaths, } from '../gallery-paths.ts';
import {
  type AndroidCapturesRecord,
  SHORT_COMMIT_LENGTH,
} from '../records.ts';
import { emulatorSdkRoot, } from './avd.ts';
import { captureAndroidGallery, } from './capture.ts';
import type { CapturedAndroidPng, } from './capture-types.ts';
import { expectedAndroidImages, } from './sessions.ts';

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
   The record's images: the entries the file already held for the frames this run did not shoot, in the table's order,
   then the ones it shot.
   */
  const recordImages = await androidRecordImages({
    images,
    path: paths.androidCapturesRecord,
  },);
  /**
   What the app was built from and which emulators hosted the sessions, for the record and the list.
   */
  const record: AndroidCapturesRecord = {
    commit: await shortCommit(paths.packageRoot,),
    host: await emulatorVersion(),
    images: recordImages,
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
      + `keeping ${String(recordImages.length - images.length,)} it did not shoot`,
  );
}
