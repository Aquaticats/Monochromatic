/**
 Steps 4 and 5 of the music-folder-cache session: a second device on the same music folder, and a read-only music
 folder.

 @packageDocumentation
 */

/* oxlint-disable eslint/no-await-in-loop -- Each look waits for the folder state that the previous pause let change. */
/* oxlint-disable typescript/require-await -- The Recorder check contract takes a Promise-returning body; this check throws or reads already-loaded state before any await. */


/* oxlint-disable no-restricted-syntax/no-function-root-let -- The step gathers observations from sequential checks into one object across their await scopes, and each let is filled later by a check body rather than read across statements. */


import {
  chmod,
  readdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { expect, } from './errors.ts';
import {
  type LibraryFileSnapshot,
  snapshotLibraryFiles,
} from './library-snapshot.ts';
import {
  expectSameLevels,
  expectUnchangedSnapshot,
} from './music-folder-cache-expectations.ts';
import { expectTrackTitles, } from './music-folder-cache-titles.ts';
import type { CachedCacheFile, } from './music-folder-cache-files.ts';
import {
  cacheFolderOf,
  type DeviceFolders,
  deviceFactsOf,
  openedMusicFiles,
  measuredTrackCount,
  readCacheFolderContents,
  requireLevelsInFacts,
  startCacheSession,
  visibleTrackTitles,
  SWEEP_TIMEOUT_MS,
} from './music-folder-cache-probes.ts';
import {
  countLogLines,
  waitForMeasuringToEnd,
} from './music-folder-cache-waits-on-the-app-log.ts';
import { pollUntilDeadline, } from './poll.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';

/**
 How long device B's own cache file may take to appear after its start, in milliseconds.
 */
const SECOND_DEVICE_FILE_TIMEOUT_MS = 15_000;

/**
 Pause after device B reports ready, so a measurement sweep it starts can be seen, in milliseconds.
 */
const SECOND_DEVICE_SETTLE_MS = 1_000;

/**
 Pause after a hidden folder is deleted while the app runs, in milliseconds.
 */
const DELETION_SETTLE_MS = 500;

/**
 Read-only modes applied to the read-only library's folders and files.
 */
export const READ_ONLY_FOLDER_MODE = 0o555;

/**
 Read-only mode applied to the read-only library's files.
 */
export const READ_ONLY_FILE_MODE = 0o444;

/**
 Writable modes restored so the scratch folder can be removed after the run.
 */
export const WRITABLE_FOLDER_MODE = 0o755;

/**
 Writable mode restored to the read-only library's files.
 */
export const WRITABLE_FILE_MODE = 0o644;

/**
 Changes every folder's and file's mode under a folder, without following symlinks.
 
 @param folder - root of the tree
 
 @param folderMode - mode for each directory
 
 @param fileMode - mode for each file
 
 @example
 ```ts
 await changeTreeModes({ folder: library, folderMode: 0o555, fileMode: 0o444, });
 ```
 */
export async function changeTreeModes(
  {
    folder,
    folderMode,
    fileMode,
  }: {
    readonly fileMode: number;
    readonly folder: string;
    readonly folderMode: number;
  },
): Promise<void> {
  /**
   Directories still to visit.
   */
  const pending: string[] = [folder,];
  while (pending.length > 0) {
    /**
     Folder being changed now.
     */
    const current = pending.pop();
    if (current === undefined)
      break;
    /**
     Entries of this folder.
     */
    const entries = await readdir(
      current,
      { withFileTypes: true, },
    );
    await Promise.all(entries.map(async function changeEntry(entry,): Promise<void> {
      /**
       Path of this entry.
       */
      const path = join(
        current,
        entry.name,
      );
      if (entry.isDirectory()) {
        await chmod(
          path,
          folderMode,
        );
        pending.push(path,);
      }
      else if (entry.isFile())
        await chmod(
          path,
          fileMode,
        );
    },),);
    await chmod(
      current,
      folderMode,
    );
  }
}

/**
 Step 4: opens the same music folder as a second device with its own scratch HOME and XDG folders, checks it shows
 the first device's levels without measuring, and that each device keeps its own cache files.
 
 @param context - the run's context
 
 @param library - the small library folder after step 3
 
 
 
 @param deviceB - second device's folders
 
 @param installationA - first device's installation number
 
 @example
 ```ts
 await runSecondDeviceStep({ context, library, deviceB, installationA, });
 ```
 */
export async function runSecondDeviceStep(
  {
    context,
    library,
    deviceB,
    installationA,
  }: {
    readonly context: Parameters<typeof startCacheSession>[0]['context'];
    readonly deviceB: DeviceFolders;
    readonly installationA: string;
    readonly library: string;
  },
): Promise<void> {
  /**
   Trace of music-file opens by device B's launch.
   */
  const tracePath = join(
    context.base,
    'music-folder-cache-step-4.trace',
  );
  await rm(
    tracePath,
    { force: true, },
  );
  /**
   Hidden folder path of the shared library.
   */
  const cacheFolder = cacheFolderOf(library,);
  /**
   First device's cache files before device B starts.
   */
  const beforeA = (await snapshotLibraryFiles({
    folder: cacheFolder,
    includeHidden: true,
  },)).filter(function belongsToA(file,): boolean {
    return file.path
      .includes(`-${installationA}-`,);
  },);
  /**
   Titles read on device B.
   */
  let titles: readonly string[] = [];
  /**
   Music files device B opened before any track played.
   */
  let opensB: readonly string[] = [];
  /**
   Measurements device B logged.
   */
  let measuredB = 0;
  /**
   Hidden folder read after device B starts.
   */
  let cacheAfterB = await readCacheFolderContents(library,);
  /**
   Screenshot of device B's list.
   */
  /**
   Screenshot of device B list.
   */
  let shot = '';
  /**
   Device B installation number after its file appears.
   */
  let bInstallation = '';
  /**
   Second device launch on the shared library.
   */
  await using session = await startCacheSession({
    context,
    library,
    device: deviceB,
    label: 'cache-b-1',
    appPrefix: [
      'strace',
      '--follow-forks',
      '--trace=openat,open,openat2',
      '--output',
      tracePath,
      '--',
    ],
  },);
  await pollUntilDeadline({
    timeoutMs: SECOND_DEVICE_FILE_TIMEOUT_MS,
    intervalMs: 200,
    check: async function secondFileAppeared(): Promise<boolean> {
      cacheAfterB = await readCacheFolderContents(library,);
      return cacheAfterB.installations
        .size
        >= 2;
    },
  },);
  await wait(SECOND_DEVICE_SETTLE_MS,);
  if ((await countLogLines({
    session,
    text: 'warming sweep started',
  },)) > 0)
    await waitForMeasuringToEnd({
      session,
      timeoutMs: SWEEP_TIMEOUT_MS,
    },);
  titles = await visibleTrackTitles(session,);
  shot = await session.shot('music-folder-cache-step-4-second-device',);
  opensB = await openedMusicFiles({
    tracePath,
    library,
  },);
  measuredB = await measuredTrackCount(session,);
  cacheAfterB = await readCacheFolderContents(library,);
  await quitAndWaitProcessGone(session,);
  bInstallation = [...cacheAfterB.installations
    .keys(),].find(function notA(installation,): boolean {
      return installation !== installationA;
    },) ?? '';
  /**
   First device's cache files after device B ran.
   */
  const afterA = (await snapshotLibraryFiles({
    folder: cacheFolder,
    includeHidden: true,
  },)).filter(function belongsToA(file,): boolean {
    return file.path
      .includes(`-${installationA}-`,);
  },);
  context.recorder
    .setGroup('music-folder-cache',);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-4-second-device-list-and-own-files',
      title: 'a second device with its own HOME and XDG folders shows the same list on the shared music folder, writes its own files and changes none of the first device\'s',
      body: async function secondDeviceFiles(): Promise<string> {
        expectTrackTitles({
          titles,
          expectedWords: [
            'One',
            'Two',
            'Four',
            'Five',
            'Added',
          ],
          forbiddenWords: ['Three',],
          what: 'step 4 second device list',
        },);
        expect({
          condition: bInstallation !== '',
          message: `device B wrote no facts file of its own; installations ${JSON.stringify([...cacheAfterB.installations
            .keys(),])}`,
        },);
        expect({
          condition: cacheAfterB.files
            .some(function isOwnB(file: CachedCacheFile,): boolean {
              return (file.name
                .installation
                === bInstallation) && (file.name
                  .kind
                  === 'facts');
            },),
          message: `device B has no facts file for installation ${bInstallation}`,
        },);
        expectUnchangedSnapshot({
          before: beforeA,
          after: afterA,
          what: 'step 4 device B start on device A cache files',
        },);
        return `device A installation ${installationA} untouched; device B installation ${bInstallation}; shot ${shot}`;
      },
    },);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-4-second-device-levels-without-measuring',
      title: 'the second device takes the first device\'s levels from the shared facts file without measuring or opening a music file',
      body: async function secondDeviceLevels(): Promise<string> {
      /**
       Device A's facts file as device B found it.
       */
        const factsA = deviceFactsOf({
          contents: cacheAfterB,
          expectedInstallation: installationA,
        },)
          .facts;
      /**
       Device A's levels, failing with the clear phrase when the facts file has none yet.
       */
        const levelsA = requireLevelsInFacts({
          facts: factsA,
          expectedPaths: [...factsA.keys(),],
          where: 'step 4 device A facts file',
        },);
      /**
       Device B's own facts file after its start.
       */
        const factsB = deviceFactsOf({
          contents: cacheAfterB,
          expectedInstallation: bInstallation,
        },)
          .facts;
      /**
       Device B's levels, which must have been taken over without measuring.
       */
        const levelsB = requireLevelsInFacts({
          facts: factsB,
          expectedPaths: [...factsA.keys(),],
          where: 'step 4 device B facts file',
        },);
        expectSameLevels({
          left: levelsA,
          right: levelsB,
          what: 'step 4 device B took over device A levels',
        },);
        expect({
          condition: measuredB === 0,
          message: `the second device measured ${String(measuredB,)} tracks instead of showing device A levels without measuring`,
        },);
        expect({
          condition: opensB.length === 0,
          message: `the second device opened music files before a track started: ${JSON.stringify(opensB,)}`,
        },);
        return `${String(levelsB.size,)} levels taken over with ${String(measuredB,)} measurements and ${String(opensB.length,)} music opens`;
      },
    },);
}
