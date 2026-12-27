/**
 The `capture` command: captures the desktop gallery and writes the record the AVIF command reads.

 @example
 ```ts
 import { runCapture, } from './capture-command.ts';

 await runCapture({ only: '', },);
 ```

 @packageDocumentation
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { installedCompositorPath, } from '@monochromatic-dev/music-player-desktop-e2e/ts/compositor-path.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import { startCaptureEnvironment, } from './capture-environment.ts';
import { bytesOf, } from './capture-files.ts';
import { desktopRecordImages, } from './capture-record-images.ts';
import { captureDesktopGallery, } from './capture.ts';
import { expectedImages, } from './capture-sessions.ts';
import { writeCaptureList, } from './captures-document.ts';
import { galleryPaths, } from './gallery-paths.ts';
import {
  missingPrograms,
  PROGRAMS,
} from './programs.ts';
import type { CapturesRecord, } from './records.ts';
import { shortCommit, } from './short-commit.ts';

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
   The private addresses of every program this command starts; leaving the scope ends its private bus and restores
   the caller's environment.
   */
  await using environment = await startCaptureEnvironment({ scratchRoot: paths.scratchRoot, },);
  environment.apply();
  /**
   The programs this command cannot start.
   */
  const missing = await missingPrograms([
    PROGRAMS.magick,
    PROGRAMS.monochromaticLint,
  ],);
  if (missing.length > 0)
    throw new CheckFailureError(
      `this machine cannot start ${missing.join(', ',)}. Install ImageMagick with the system package manager, and `
        + `${PROGRAMS.monochromaticLint} with "pants --no-pantsd run //:chromapm.install".`,
    );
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
   The record's images: the entries the file already held for the frames this run did not shoot, in the table's order,
   then the ones it shot.
   */
  const recordImages = await desktopRecordImages({
    images,
    path: paths.capturesRecord,
  },);
  /**
   The record itself, which names this run's commit and host whatever it kept.
   */
  const record: CapturesRecord = {
    ...summary,
    images: recordImages,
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
  rl.info(
    `wrote ${String(images.length,)} images and ${paths.capturesRecord}, `
      + `keeping ${String(recordImages.length - images.length,)} it did not shoot`,
  );
}
