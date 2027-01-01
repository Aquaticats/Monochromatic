/**
 The desktop capture's own run: the libraries it opens, the paths it writes, the sessions it runs and the PNGs it
 promises.

 @example
 ```ts
 import { captureDesktopGallery, } from './capture.ts';

 const pngs = await captureDesktopGallery({
   appDir: '../desktop-app',
   outRoot: 'target/gallery',
   scratchRoot: '/work/scratch',
   only: '',
 },);
 ```

 @packageDocumentation
 */

import {
  rm,
  symlink,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { selectedGalleryNames, } from './selected-gallery-names.ts';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { installedCompositorPath, } from '@monochromatic-dev/music-player-desktop-e2e/ts/compositor-path.ts';
import {
  loadRunConfig,
  overridesFromEnvironment,
  type RunConfig,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/config.ts';
import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { expect, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import {
  ensureDirectory,
  pathExists,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';
import { resolveDisplay, } from '@monochromatic-dev/music-player-desktop-e2e/ts/gpu-choice.ts';
import { createNullSink, } from '@monochromatic-dev/music-player-desktop-e2e/ts/pipewire.ts';
import type { DisplayMode, } from '@monochromatic-dev/music-player-desktop-e2e/ts/session-launch.ts';

import {
  type CapturedPng,
  type CaptureRequest,
  EMPTY_LIBRARY_DIRECTORY,
  LIBRARY_DIRECTORY,
  LOOSE_LIBRARY_DIRECTORY,
  PNG_DIRECTORY,
  RAW_SHOTS_DIRECTORY,
  SESSION_DIRECTORY,
  SHARED_DATA_DIRECTORY,
  TRASH_LIBRARY_DIRECTORY,
} from './capture-run.ts';
import { runOneSession, } from './capture-session.ts';
import {
  type CaptureSession,
  type LibraryName,
  SESSIONS,
} from './capture-sessions.ts';
import {
  galleryEntries,
  looseOnlyEntries,
} from './library.ts';
/**
 Runs the desktop capture and returns the PNGs it wrote, in the order the table shot them.

 @param request - where the app is, where the files go, and which session to run alone

 @returns one entry per shot, with the file it was written to

 @throws CheckFailureError when the app is not built, the library is not written, a session cannot start, a wait times
 out, or a PNG is not the size or shape the table promises

 @example
 ```ts
 const pngs = await captureDesktopGallery({
   appDir: '../desktop-app',
   outRoot: 'target/gallery',
   scratchRoot: '/work/scratch',
   only: '',
 },);
 ```
 */
export async function captureDesktopGallery(request: CaptureRequest,): Promise<readonly CapturedPng[]> {
  /**
   Tagged logger naming the capture.
   */
  const rl = tagged({
    tag: captureDesktopGallery.name,
    l: logger,
  },);

  /**
   Where the raw screenshots, the stripped PNGs and the sessions' own files go.
   */
  const rawShots = join(
    request.outRoot,
    RAW_SHOTS_DIRECTORY,
  );
  /**
   Where the stripped PNGs go.
   */
  const pngDirectory = join(
    request.outRoot,
    PNG_DIRECTORY,
  );
  /**
   Where the sessions' own logs, sockets and scratch homes go.
   */
  const sessions = join(
    request.scratchRoot,
    SESSION_DIRECTORY,
  );
  /**
   The app data home every session shares, which holds its peak cache.
   */
  const sharedData = join(
    request.scratchRoot,
    SHARED_DATA_DIRECTORY,
  );
  /**
   The libraries the run checks and copies; the gallery library is opened by sessions at the invented place the
   capture rules name, so File details shows /mnt/Music rather than the machine's scratch folder.
   */
  const libraries: Readonly<Record<LibraryName, string>> = {
    gallery: join(
      request.scratchRoot,
      LIBRARY_DIRECTORY,
    ),
    loose: join(
      request.scratchRoot,
      LOOSE_LIBRARY_DIRECTORY,
    ),
    empty: join(
      request.scratchRoot,
      EMPTY_LIBRARY_DIRECTORY,
    ),
    'trash-light': join(
      request.scratchRoot,
      TRASH_LIBRARY_DIRECTORY,
      'light',
      LIBRARY_DIRECTORY,
    ),
    'trash-dark': join(
      request.scratchRoot,
      TRASH_LIBRARY_DIRECTORY,
      'dark',
      LIBRARY_DIRECTORY,
    ),
  };
  await Promise.all([
    ensureDirectory(rawShots,),
    ensureDirectory(pngDirectory,),
    ensureDirectory(sessions,),
    ensureDirectory(sharedData,),
    ensureDirectory(libraries.gallery,),
    ensureDirectory(libraries.loose,),
    ensureDirectory(libraries.empty,),
    ensureDirectory(libraries['trash-light'],),
    ensureDirectory(libraries['trash-dark'],),
  ],);
  await requireFirstFile({
    directory: libraries.gallery,
    file: galleryEntries()[0]
      ?.relativePath
      ?? '',
  },);
  await requireFirstFile({
    directory: libraries.loose,
    file: looseOnlyEntries()[0]
      ?.relativePath
      ?? '',
  },);
  await Promise.all([
    copyLibrary({
      from: libraries.gallery,
      to: libraries['trash-light'],
    },),
    copyLibrary({
      from: libraries.gallery,
      to: libraries['trash-dark'],
    },),
  ],);
  /**
   Folder whose `Music` entry is bound at `/mnt` inside each session's own namespace.
   */
  const bindRoot = join(
    request.scratchRoot,
    'bind-root',
  );
  await ensureDirectory(bindRoot,);
  await rm(
    join(
      bindRoot,
      'Music',
    ),
    { force: true, },
  );
  await symlink(
    libraries.gallery,
    join(
      bindRoot,
      'Music',
    ),
  );
  /**
   The libraries sessions open; only the gallery library is opened at `/mnt/Music`.
   */
  const sessionLibraries: Readonly<Record<LibraryName, string>> = {
    ...libraries,
    gallery: '/mnt/Music',
  };
  /**
   Bind mount that puts the generated gallery at `/mnt/Music` inside a session, without a host mount or personal path.
   */
  const bindPaths = [`${bindRoot}:/mnt`,];

  /**
   The compositor the toolchain installed, which hosts every session.
   */
  const compositorPath = await installedCompositorPath({ searchPath: process.env
    .PATH
    ?? '', },);
  /**
   The paths of the run, built the way the end-to-end runner builds them, so the session launch is the runner's own.
   */
  const config = loadRunConfig({
    appDir: request.appDir,
    home: homedir(),
    defaultCompositorPath: compositorPath,
    overrides: {
      ...overridesFromEnvironment(),
      outputRoot: rawShots,
      scratchRoot: sessions,
    },
  },);
  expect({
    condition: await pathExists(config.releaseBinary,),
    message: `the release binary ${config.releaseBinary} does not exist; build it with `
      + '"pants --no-pantsd export-codegen //package/music-player/desktop-app:build" before capturing',
  },);

  /**
   Where every session's compositor draws: headless on a render node, so no window appears on the desktop.
   */
  const display = await resolveDisplay({
    compositorPath,
    gpu: config.gpu,
    visible: false,
  },);

  /**
   The private null sink every session plays into; leaving the function unloads it.
   */
  await using sink = await createNullSink({ name: `music_player_gallery_${String(process.pid,)}`, },);

  /**
   Every PNG the capture wrote, in order.
   */
  const captured: CapturedPng[] = [];
  /**
   Whether the routing proof has run, which the first session does once its track plays.
   */
  const routing = { proved: false, };
  for (const sessionEntry of sessionsToRun({
    only: request.only,
    sessions: SESSIONS,
  },)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one compositor at a time, so a capture holds one capped job
    captured.push(...await runOneSession({
      base: sessions,
      config,
      display,
      bindPaths,
      libraries: sessionLibraries,
      pngDirectory,
      routing,
      sessionEntry,
      sharedData,
      sink,
    },),);
  }
  rl.info(`captured ${String(captured.length,)} views`,);
  return captured;
}

/**
 Makes sure a library the `library` task writes holds the file it starts with.

 @param directory - the library directory

 @param file - path of its first file, below the directory

 @throws CheckFailureError when the file is not there

 @example
 ```ts
 await requireFirstFile({ directory: '/work/library', file: 'Amber Hour.flac', },);
 ```
 */
async function requireFirstFile(
  {
    directory,
    file,
  }: {
    readonly directory: string;
    readonly file: string;
  },
): Promise<void> {
  expect({
    condition: await pathExists(join(
      directory,
      file,
    ),),
    message: `the library ${directory} holds no ${file}; write it with `
      + '"pants --no-pantsd export-codegen //package/music-player/readme-gallery:library" before capturing',
  },);
}

/**
 Fills a library folder with a copy of the gallery library, so the session that moves a file to the trash leaves every
 other session a whole library.

 The copy is a reflink one where the file system can clone blocks, which is what this machine's home pool does, so the
 411 MB library costs a few inodes rather than a second copy's bytes; a file system that cannot clone falls back to a
 plain copy. Files already in the folder are written over, which restores whatever an earlier run moved to the trash.

 @param from - the gallery library to copy

 @param to - the folder the copy lands in

 @throws CheckFailureError when `cp` fails

 @example
 ```ts
 await copyLibrary({ from: '/work/Music', to: '/work/trash-light', },);
 ```
 */
async function copyLibrary(
  {
    from,
    to,
  }: {
    readonly from: string;
    readonly to: string;
  },
): Promise<void> {
  /**
   What `cp` printed and how it ended.
   */
  const copied = await runCommand({
    command: 'cp',
    args: [
      '--recursive',
      '--reflink=auto',
      '--force',
      `${from}/.`,
      to,
    ],
    timeoutMs: 600_000,
  },);
  expect({
    condition: copied.status === 0,
    message: `cp could not copy ${from} into ${to}: ${copied.stderr}`,
  },);
}

/**
 Select sessions in their declared order.

 @param only - comma-separated session labels or an empty string for the full set

 @param sessions - every session of the table

 @returns the sessions to run

 @throws CheckFailureError when the label names no session

 @example
 ```ts
 sessionsToRun({ only: 'two-pane-light', sessions: SESSIONS, },).length; // 1
 ```
 */
export function sessionsToRun(
  {
    only,
    sessions,
  }: {
    readonly only: string;
    readonly sessions: readonly CaptureSession[];
  },
): readonly CaptureSession[] {
  if (only === '')
    return sessions;
  /**
   Keep the session table order when a request names several window shapes.
   */
  const selected = new Set(selectedGalleryNames({
    only,
    names: sessions.map(function labelOf(entry,) {
      return entry.label;
    },),
  },),);
  return sessions.filter(function requested(entry,) {
    return selected.has(entry.label,);
  },);
}
