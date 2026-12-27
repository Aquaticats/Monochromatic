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
  readdir,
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

import { startCaptureEnvironment, } from '../capture-environment.ts';
import { bytesOf, } from '../capture-files.ts';
import { androidRecordImages, } from '../capture-record-images.ts';
import {
  LIBRARY_DIRECTORY,
  LOOSE_LIBRARY_DIRECTORY,
} from '../capture-run.ts';
import { writeCaptureList, } from '../captures-document.ts';
import { galleryPaths, } from '../gallery-paths.ts';
import {
  missingPrograms,
  PROGRAMS,
} from '../programs.ts';
import type { AndroidCapturesRecord, } from '../records.ts';
import { shortCommit, } from '../short-commit.ts';
import {
  emulatorSdkRoot,
  ownedAvdHome,
} from './avd.ts';
import { captureAndroidGallery, } from './capture.ts';
import type { CapturedAndroidPng, } from './capture-types.ts';
import { expectedAndroidImages, } from './sessions.ts';

/**
 Finds the Wayland socket of the host session in its runtime directory.

 @param rl - logger naming the lookup

 @param runtimeParent - per-user runtime directory of the account

 @returns the socket path, or the empty string when the host has no Wayland socket
 */
async function findWaylandSocket(
  {
    rl,
    runtimeParent,
  }: {
    readonly rl: ReturnType<typeof tagged>;
    readonly runtimeParent: string;
  },
): Promise<string> {
  /**
   The display name the session named, when the environment names one.
   */
  const named = process.env
    .WAYLAND_DISPLAY;
  if ((named !== undefined) && (named !== ''))
    return join(
      runtimeParent,
      named,
    );
  try {
    /**
     Entries of the runtime directory.
     */
    const entries = await readdir(runtimeParent,);
    /**
     The first Wayland socket entry.
     */
    const entry = entries.find(function isWayland(name,) {
      return name.startsWith('wayland-',);
    },);
    return entry === undefined ? '' : join(
      runtimeParent,
      entry,
    );
  }
  catch (error: unknown) {
    rl.debug(`could not list the Wayland sockets under ${runtimeParent}: ${String(error,)}`,);
    return '';
  }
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
   The SDK the tools and emulator come from, read before the private home replaces the account home.
   */
  const sdk = await emulatorSdkRoot();
  process.env
    .ANDROID_HOME = sdk;
  process.env
    .ANDROID_SDK_ROOT = sdk;
  /**
   The owned AVD home, read before the private home replaces the account home.
   */
  process.env
    .ANDROID_AVD_HOME = ownedAvdHome();
  /**
   The owner's runtime directory, where the headful emulator finds the Wayland socket it draws on.
   */
  const runtimeParent = `/run/user/${String(process.getuid?.() ?? 0,)}`;
  /**
   The Wayland socket of the host session, when it has one.
   */
  const waylandSocketSource = await findWaylandSocket({
    rl,
    runtimeParent,
  },);
  /**
   The private addresses of every program this command starts; only the emulator unit links the host Wayland socket.
   */
  await using environment = await startCaptureEnvironment({
    scratchRoot: paths.scratchRoot,
    ...(waylandSocketSource === '') ? {} : { waylandSocketSource, },
  },);
  environment.apply();
  /**
   The programs this command cannot start.
   */
  const missing = await missingPrograms([
    PROGRAMS.magick,
    PROGRAMS.adb,
    PROGRAMS.monochromaticLint,
  ],);
  if (missing.length > 0)
    throw new CheckFailureError(
      `this machine cannot start ${missing.join(', ',)}. Install ImageMagick with the system package manager, the Android SDK `
        + `with "pants --no-pantsd export-codegen //:prepare.android", and ${PROGRAMS.monochromaticLint} with `
        + '"pants --no-pantsd run //:chromapm.install".',
    );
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
