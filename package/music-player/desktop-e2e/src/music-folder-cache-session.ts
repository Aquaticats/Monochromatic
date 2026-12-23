/**
 The music-folder-cache session: one end-to-end run of the release desktop app on a library whose cache lives in the
 hidden `.monochromatic-music-player` folder inside the music folder.

 It opens a fresh library and closes it, restarts unchanged with an `strace` open trace, edits the library while
 closed, opens it as a second device with its own HOME and XDG folders, opens a read-only folder, kills the app with
 SIGKILL while it measures, and deletes the hidden folder while the app runs.

 @example
 ```ts
 import { runMusicFolderCacheSession, } from './music-folder-cache-session.ts';

 await runMusicFolderCacheSession(context,);
 ```

 @packageDocumentation
 */



import { join, } from 'node:path';

import type { RunContext, } from './context.ts';
import { buildSmallLibrary, } from './music-folder-cache-library.ts';
import {
  deviceFolders,
  SWEEP_TIMEOUT_MS,
} from './music-folder-cache-probes.ts';
import {
  runKillWhileMeasuringStep,
} from './music-folder-cache-steps-kill-and-deleted-cache.ts';
import { runDeletedHiddenFolderStep, } from './music-folder-cache-step-seven.ts';
import { runFirstOpenStep, } from './music-folder-cache-steps-one-to-three.ts';
import { runUnchangedRestartStep, } from './music-folder-cache-step-two.ts';
import { runChangedWhileClosedStep, } from './music-folder-cache-step-three.ts';
import { runPrivateCacheRemearStep, } from './music-folder-cache-step-private-cache.ts';
import { runSecondDeviceStep, } from './music-folder-cache-steps-second-device-and-read-only.ts';
import { runReadOnlyFolderStep, } from './music-folder-cache-step-read-only.ts';

/**
 The folder the small library lives in, for a reader of a failure message.
 */
export const MUSIC_FOLDER_CACHE_LIBRARY_FOLDER = 'music-folder-cache-library';

/**
 Runs all seven music-folder-cache steps in order on the run's context.
 
 @param context - the run's context
 
 @throws CheckFailureError when a session cannot start or a check's setup fails
 
 @example
 ```ts
 await runMusicFolderCacheSession(context,);
 ```
 */
export async function runMusicFolderCacheSession(context: RunContext,): Promise<void> {
  /**
   Small library whose files steps 1 to 5 and 7 change and read.
   */
  const library = join(
    context.base,
    MUSIC_FOLDER_CACHE_LIBRARY_FOLDER,
  );
  await buildSmallLibrary(library,);
  /**
   First device's scratch HOME and XDG folders.
   */
  const deviceA = deviceFolders({
    base: context.base,
    name: 'a',
  },);
  /**
   Second device's scratch HOME and XDG folders on the same music folder.
   */
  const deviceB = deviceFolders({
    base: context.base,
    name: 'b',
  },);
  /**
   Read-only library device's scratch folders.
   */
  const deviceC = deviceFolders({
    base: context.base,
    name: 'c',
  },);
  /**
   Kill library device's scratch folders.
   */
  const deviceK = deviceFolders({
    base: context.base,
    name: 'k',
  },);
  /**
   Observations from the first launch that the following steps compare against.
   */
  const first = await runFirstOpenStep({
    context,
    library,
    device: deviceA,
  },);
  /**
   No-carry-over device's scratch HOME and XDG folders.
   */
  const deviceD = deviceFolders({
    base: context.base,
    name: 'd',
  },);
  await runPrivateCacheRemearStep({
    context,
    deviceD,
  },);
  await runUnchangedRestartStep({
    context,
    library,
    device: deviceA,
    first,
  },);
  await runChangedWhileClosedStep({
    context,
    library,
    device: deviceA,
    first,
  },);
  await runSecondDeviceStep({
    context,
    library,
    deviceB,
    installationA: first.installation,
  },);
  await runReadOnlyFolderStep({
    context,
    deviceC,
  },);
  await runKillWhileMeasuringStep({
    context,
    deviceK,
  },);
  await runDeletedHiddenFolderStep({
    context,
    library,
    deviceA,
  },);
}

/**
 How long one step of this session may wait for a sweep, kept beside the session so a reader finds the bound.
 */
export const MUSIC_FOLDER_CACHE_SWEEP_TIMEOUT_MS: number = SWEEP_TIMEOUT_MS;
