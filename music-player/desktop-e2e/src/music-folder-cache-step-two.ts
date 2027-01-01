/**
 Step 2 of the music-folder-cache session: an unchanged restart with an open trace.

 @packageDocumentation
 */

/* oxlint-disable eslint/no-duplicate-imports -- Two names from the same module are imported beside the existing type import. */
/* oxlint-disable typescript/require-await -- The Recorder check contract takes a Promise-returning body; this check throws or reads already-loaded state before any await. */


/* oxlint-disable no-restricted-syntax/no-function-root-let -- The step gathers observations from sequential checks into variables filled later by each check body. */

import { rm, } from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  isPlaying,
  tapKey,
} from './actions.ts';
import { expect, } from './errors.ts';
import {
  type LibraryFileSnapshot,
  snapshotLibraryFiles,
} from './library-snapshot.ts';
import {
  expectSameLevels,
  expectUnchangedSnapshot,
} from './music-folder-cache-expectations.ts';
import {
  type CachedCacheFile,
  lastListeningOf,
} from './music-folder-cache-files.ts';
import {
  cacheFolderOf,
  type CacheFolderContents,
  type DeviceFolders,
  deviceFactsOf,
  measuredTrackCount,
  openedMusicFiles,
  readCacheFolderContents,
  requireLevelsInFacts,
  startCacheSession,
  visibleTrackTitles,
  waitForMusicOpen,
} from './music-folder-cache-probes.ts';
import type { FirstStepsState, } from './music-folder-cache-steps-one-to-three.ts';
import { RESTART_SETTLE_MS, } from './music-folder-cache-steps-one-to-three.ts';
import { press, } from './press.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';

/**
 Step 2: restarts the first device on the unchanged library with an `strace` open trace, checks the list and files
 stand, and starts a track only as the positive control for the trace.
 
 @param context - the run's context
 
 @param library - small library folder
 
 @param device - first device's folders
 
 @param first - observations from step 1
 
 @example
 ```ts
 await runUnchangedRestartStep({ context, library, device, first, });
 ```
 */
export async function runUnchangedRestartStep(
  {
    context,
    library,
    device,
    first,
  }: {
    readonly context: Parameters<typeof startCacheSession>[0]['context'];
    readonly device: DeviceFolders;
    readonly first: FirstStepsState;
    readonly library: string;
  },
): Promise<void> {
  /**
   Trace file the wrapper `strace` writes for this launch.
   */
  const tracePath = join(
    context.base,
    'music-folder-cache-step-2.trace',
  );
  await rm(
    tracePath,
    { force: true, },
  );
  /**
   Whole library snapshot, hidden folder included, before the restart.
   */
  const before = await snapshotLibraryFiles({
    folder: library,
    includeHidden: true,
  },);
  /**
   Hidden folder before the restart.
   */
  const cacheBefore = await readCacheFolderContents(library,);
  /**
   Titles read on screen during the restart.
   */
  let titles: readonly string[] = [];
  /**
   Trace opens before a track was started.
   */
  let opensBefore: readonly string[] = [];
  /**
   Trace opens after a track started, the positive control.
   */
  let opensAfter: readonly string[] = [];
  /**
   Measurements the restart did before a track was started.
   */
  let measuredBefore = 0;
  /**
   Snapshot of the library while the restarted app is up before any track starts.
   */
  let atRestart: readonly LibraryFileSnapshot[] = [];
  /**
   Hidden folder at the restart, before a track starts.
   */
  let cacheAtRestart: CacheFolderContents = cacheBefore;
  /**
   Screenshot of the restarted list.
   */
  let shot = '';
  /**
   Second launch over the unchanged library.
   */
  await using session = await startCacheSession({
    context,
    library,
    device,
    label: 'cache-a-2',
    appPrefix: [
      'strace',
      '--follow-forks',
      '--trace=openat,open,openat2',
      '--output',
      tracePath,
      '--',
    ],
  },);
  await wait(RESTART_SETTLE_MS,);
  titles = await visibleTrackTitles(session,);
  shot = await session.shot('music-folder-cache-step-2-restart',);
  atRestart = await snapshotLibraryFiles({
    folder: library,
    includeHidden: true,
  },);
  cacheAtRestart = await readCacheFolderContents(library,);
  opensBefore = await openedMusicFiles({
    tracePath,
    library,
  },);
  measuredBefore = await measuredTrackCount(session,);
  await press({
    session,
    act: tapKey('space',),
    until: isPlaying,
    what: 'the first track playing after Space in the restarted session',
  },);
  await waitForMusicOpen({
    tracePath,
    library,
    timeoutMs: 8_000,
  },);
  opensAfter = await openedMusicFiles({
    tracePath,
    library,
  },);
  await quitAndWaitProcessGone(session,);
  /**
   Hidden folder after the app quit again.
   */
  const cacheAfter = await readCacheFolderContents(library,);
  context.recorder
    .setGroup('music-folder-cache',);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-2-restart-list-files-and-no-open-before-play',
      title: 'an unchanged restart shows the same list, changes no file in the music folder, opens no music file before a track starts, and the trace sees the open once Space plays',
      body: async function unchangedRestart(): Promise<string> {
        expect({
          condition: JSON.stringify(titles,) === JSON.stringify(first.titles,),
          message: `the restarted list shows ${JSON.stringify(titles,)}, not ${JSON.stringify(first.titles,)}`,
        },);
        expectUnchangedSnapshot({
          before,
          after: atRestart,
          what: 'step 2 unchanged restart before starting a track',
        },);
        expect({
          condition: opensBefore.length === 0,
          message: `the unchanged restart opened music files before a track started: ${JSON.stringify(opensBefore,)}`,
        },);
        expect({
          condition: measuredBefore === 0,
          message: `the unchanged restart measured ${String(measuredBefore,)} tracks before a track started`,
        },);
        expect({
          condition: opensAfter.length > 0,
          message: `the strace positive control saw no music file open after Space played a track (trace ${tracePath})`,
        },);
        return `titles ${JSON.stringify(titles,)}; 0 opens before Space, ${String(opensAfter.length,)} after; shot ${shot}`;
      },
    },);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-2-levels-stand',
      title: 'the stored levels of the five tracks stand unchanged across the restart',
      body: async function levelsStand(): Promise<string> {
      /**
       Facts before the restart.
       */
        const beforeFacts = deviceFactsOf({
          contents: cacheBefore,
          expectedInstallation: first.installation,
        },)
          .facts;
      /**
       Facts at the restart.
       */
        const atRestartFacts = deviceFactsOf({
          contents: cacheAtRestart,
          expectedInstallation: first.installation,
        },)
          .facts;
      /**
       Levels before the restart, requiring them to be in the file.
       */
        const beforeLevels = requireLevelsInFacts({
          facts: beforeFacts,
          expectedPaths: first.expectedPaths,
          where: 'step 2 facts before the restart',
        },);
      /**
       Levels at the restart, requiring them to be in the file.
       */
        const atRestartLevels = requireLevelsInFacts({
          facts: atRestartFacts,
          expectedPaths: first.expectedPaths,
          where: 'step 2 facts after the restart',
        },);
        expectSameLevels({
          left: beforeLevels,
          right: atRestartLevels,
          what: 'step 2 unchanged restart levels',
        },);
        return `${String(atRestartLevels.size,)} levels stood across the restart`;
      },
    },);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-2-last-track-and-position',
      title: 'the device\'s own listening-state file holds the played track and position, or says not connected yet while the last-track task is absent',
      body: async function listeningStatePlace(): Promise<string> {
      /**
       Chosen listening file of this installation after playing and quitting.
       */
      /**
       Chosen listening file of this installation after playing and quitting, absent when none was written.
       */
        const slot = cacheAfter.installations
          .get(first.installation,);
      /**
       Listening file of the slot when one exists.
       */
        const listeningFile = slot === undefined ? undefined : slot.listening;
      /**
       Last listening record, or undefined when the feature has not landed.
       */
        const last = lastListeningOf(listeningFile,);
        if (last === undefined)
          return 'not connected yet: no listening-state file is in the hidden folder; the last-track-and-position task has not landed';
      /**
       Relative path of the track Space started.
       */
        const played = first.expectedPaths[0] ?? '';
        expect({
          condition: last.path === played,
          message: `listening state names "${last.path}", not the played track "${played}"`,
        },);
        expect({
          condition: last.positionSecs >= 0,
          message: `listening state has negative position ${String(last.positionSecs,)}`,
        },);
        return `listening state ${last.path} at ${String(last.positionSecs,)} s`;
      },
    },);
}
