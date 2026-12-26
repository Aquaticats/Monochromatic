import { expectTrackTitles, } from './music-folder-cache-titles.ts';
/**
 Steps 1 to 3 of the music-folder-cache session: first open, unchanged restart, and changes made while the app is closed.

 @packageDocumentation
 */

/* oxlint-disable eslint/init-declarations -- The variable is filled inside the step before its check reads it. */
/* oxlint-disable eslint/prefer-destructuring -- The element is read by index beside a guard on the same array. */
/* oxlint-disable typescript/require-await -- The Recorder check contract takes a Promise-returning body; this check throws or reads already-loaded state before any await. */


/* oxlint-disable no-restricted-syntax/no-function-root-let -- The step gathers observations from sequential checks into one object across their await scopes, and each let is filled later by a check body rather than read across statements. */


import {
  readdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  isPlaying,
  tapKey,
} from './actions.ts';
import { expect, } from './errors.ts';
import {
  CACHE_FOLDER_NAME,
  type LibraryFileSnapshot,
  snapshotLibraryFiles,
} from './library-snapshot.ts';
import {
  expectSameLevels,
  expectUnchangedSnapshot,
} from './music-folder-cache-expectations.ts';
import {
  SMALL_LIBRARY_FOLDER,
  SMALL_LIBRARY_TRACKS,
} from './music-folder-cache-library.ts';
import {
  type CachedCacheFile,
  isLibraryMark,
  lastListeningOf,
  LIBRARY_MARK_NAME,
  liveFactsOf,
  parseCacheFileName,
  readLibraryMark,
} from './music-folder-cache-files.ts';
import {
  cacheFolderOf,
  type DeviceFolders,
  deviceFactsOf,
  type CacheFolderContents,
  openedMusicFiles,
  measuredTrackCount,
  readCacheFolderContents,
  requireLevelsInFacts,
  startCacheSession,
  SWEEP_TIMEOUT_MS,
  visibleTrackTitles,
  waitForMusicOpen,
} from './music-folder-cache-probes.ts';
import { waitForMeasuringToEnd, } from './music-folder-cache-waits-on-the-app-log.ts';
import { pollUntilDeadline, } from './poll.ts';
import { press, } from './press.ts';
import type { Session, } from './session.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';

/**
 One session's observations that later steps build on.
 */
export type FirstStepsState = {
  readonly expectedPaths: readonly string[];
  readonly installation: string;
  readonly titles: readonly string[];
};

/**
 Pause after the app reports it is ready before reading a restarted launch's facts.
 */
export const RESTART_SETTLE_MS = 800;

/**
 How long a facts file may take to show the expected list after a start, in milliseconds.
 */
const FACTS_TIMEOUT_MS = 20_000;

/**
 Waits until a device's facts file lists exactly the expected live paths.
 
 @param library - library folder whose hidden folder is watched
 
 @param expectedPaths - paths that must be the live list
 
 @returns the latest hidden-folder read
 
 @throws CheckFailureError when the facts file never lists the paths in time
 
 @example
 ```ts
 await waitForFactsPaths({ library, expectedPaths: built.paths, });
 ```
 */
export async function waitForFactsPaths(
  {
    library,
    expectedPaths,
  }: {
    readonly expectedPaths: readonly string[];
    readonly library: string;
  },
): Promise<CacheFolderContents> {
  /**
   Latest hidden-folder read, returned when the wait ends.
   */
  let latest: CacheFolderContents = {
    cacheFolder: cacheFolderOf(library,),
    files: [],
    installations: new Map(),
  };
  /**
   Sorted expected paths as one joined key.
   */
  const wanted = [...expectedPaths,].toSorted()
    .join('\n',);
  /**
   Whether the facts file showed the wanted list in time.
   */
  const arrived = await pollUntilDeadline({
    timeoutMs: FACTS_TIMEOUT_MS,
    intervalMs: 100,
    check: async function matches(): Promise<boolean> {
      latest = await readCacheFolderContents(library,);
      return [...latest.installations
        .values(),].some(function hasWantedList(slot,): boolean {
        /**
         Live facts of this installation's facts file.
         */
          const live = liveFactsOf(slot.facts,);
          return [...live.keys(),].toSorted()
            .join('\n',)
            === wanted;
        },);
    },
  },);
  expect({
    condition: arrived,
    message: `the facts file never listed ${JSON.stringify([...expectedPaths,].toSorted(),)}; it held ${
      JSON.stringify([...latest.installations
        .entries(),].map(function describe([installation, slot,],): unknown {
        return [
          installation,
          [...liveFactsOf(slot.facts,)
            .keys(),],
        ];
      },),)
    }`,
  },);
  return latest;
}

/**
 Steps 1 and its follow-up data: opens a fresh library, measures it to the end and closes it.
 
 @param context - the run's context
 
 @param library - small library folder
 
 @param device - scratch home and XDG of the first device
 
 @returns expected paths, installation number and the titles the screen showed
 
 @example
 ```ts
 const first = await runFirstOpenStep({ context, library, device, });
 ```
 */
export async function runFirstOpenStep(
  {
    context,
    library,
    device,
  }: {
    readonly context: Parameters<typeof startCacheSession>[0]['context'];
    readonly device: DeviceFolders;
    readonly library: string;
  },
): Promise<FirstStepsState> {
  /**
   Snapshots of the music files before the launch, hidden folder excluded.
   */
  const before = await snapshotLibraryFiles({
    folder: library,
    includeHidden: false,
  },);
  /**
   Paths the app's facts file should list.
   */
  const expectedPaths = SMALL_LIBRARY_TRACKS.map(function pathOf(track,): string {
    return `${SMALL_LIBRARY_FOLDER}/${track.name}`;
  },);
  /**
   Titles first read from the track list on screen.
   */
  let titles: readonly string[] = [];
  /**
   Folder name the player page showed.
   */
  let folder = '';
  /**
   Screenshot of the first open.
   */
  let shot = '';
  /**
   Hidden folder read after the app quit.
   */
  let cache: CacheFolderContents = {
    cacheFolder: cacheFolderOf(library,),
    files: [],
    installations: new Map(),
  };
  /**
   Whether the warming sweep reported its end.
   */
  let sweepFinished = false;
  /**
   Music-file snapshot after the app quit, hidden folder still excluded.
   */
  let after: readonly LibraryFileSnapshot[] = [];
  /**
   First launch of the fresh library.
   */
  await using session = await startCacheSession({
    context,
    library,
    device,
    label: 'cache-a-1',
  },);
  sweepFinished = await waitForMeasuringToEnd({
    session,
    timeoutMs: SWEEP_TIMEOUT_MS,
  },);
  await waitForFactsPaths({
    library,
    expectedPaths,
  },);
  folder = (await session.last()).folder;
  titles = await visibleTrackTitles(session,);
  shot = await session.shot('music-folder-cache-step-1-first-open',);
  await quitAndWaitProcessGone(session,);
  after = await snapshotLibraryFiles({
    folder: library,
    includeHidden: false,
  },);
  cache = await readCacheFolderContents(library,);
  /**
   Chosen facts of the one device this fresh library now holds.
   */
  /**
   Chosen device facts, filled below.
   */
  let chosen: ReturnType<typeof deviceFactsOf>;
  try {
    chosen = deviceFactsOf({
      contents: cache,
    },);
  }
  catch (error: unknown) {
    if (Error.isError(error,)) {
      expect({
        condition: false,
        message: `step 1: ${error.message}`,
      },);
    }
    throw error;
  }
  /**
   Exact-form entries in the hidden folder.
   */
  /**
   Directory entries of the hidden folder, empty when it cannot be listed.
   */
  let cacheNames: readonly string[];
  try {
    cacheNames = await readdir(cache.cacheFolder,);
  }
  catch (error: unknown) {
    cacheNames = [];
  }
  /**
   Content of the library's mark, empty when the folder holds none that can be read.
   */
  const markText = await readLibraryMark(cache.cacheFolder,);
  /**
   Installation number the folder's files carry.
   */
  const {
    installation,
    facts,
    factsFile,
  } = chosen;
  context.recorder
    .setGroup('music-folder-cache',);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-1-hidden-folder-and-music-untouched',
      title: 'a fresh library opens, its five rows show, it is measured to the end, and only the hidden folder with this device\'s files appears',
      body: async function firstOpenHeld(): Promise<string> {
        expect({
          condition: sweepFinished,
          message: 'the measurement sweep never reported its end',
        },);
        expectTrackTitles({
          titles,
          expectedWords: SMALL_LIBRARY_TRACKS.map(function titleOf(track,): string {
            return track.title;
          },),
          forbiddenWords: [],
          what: 'step 1 first open',
        },);
        expect({
          condition: folder === SMALL_LIBRARY_FOLDER,
          message: `the player showed folder "${folder}", not ${SMALL_LIBRARY_FOLDER}`,
        },);
        expect({
          condition: cache.files
            .length
            > 0,
          message: `the hidden folder ${cache.cacheFolder} holds no app cache file`,
        },);
        expect({
          condition: cacheNames.every(function exactName(name,): boolean {
            return (name === LIBRARY_MARK_NAME) || (parseCacheFileName(name,) !== undefined);
          },),
          message: `the hidden folder holds files that are not the app's exact form: ${
          JSON.stringify(cacheNames.filter(function notExact(name,): boolean {
            return (name !== LIBRARY_MARK_NAME) && (parseCacheFileName(name,) === undefined);
          },),)
        }`,
        },);
        expect({
          condition: isLibraryMark(markText,),
          message: `the library mark is not thirty-two lowercase hex digits and a line end: ${JSON.stringify(markText,)}`,
        },);
        expect({
          condition: cache.files
            .every(function sameDevice(file,): boolean {
              return file.name
                .installation
                === installation;
            },),
          message: `the hidden folder holds files of more than one installation: ${
          JSON.stringify([...new Set(cache.files
            .map(function installationOf(file,): string {
            return file.name
              .installation;
          },),),])
        }`,
        },);
        expect({
          condition: factsFile !== undefined,
          message: 'the hidden folder has no facts file of this device',
        },);
        expect({
          condition: JSON.stringify([...facts.keys(),].toSorted(),) === JSON.stringify([...expectedPaths,].toSorted(),),
          message: `the facts file lists ${JSON.stringify([...facts.keys(),].toSorted(),)}, not ${
          JSON.stringify([...expectedPaths,].toSorted(),)
        }`,
        },);
        expectUnchangedSnapshot({
          before,
          after,
          what: 'step 1 opening and closing a fresh library',
        },);
        return `rows ${JSON.stringify(titles,)}; hidden files ${
        JSON.stringify(cache.files
          .map(function nameOf(file,): string {
            return `${file.name
              .kind}-${file.name
                .installation}-${file.name
                  .fileNumber}`;
          },),)
      }; shot ${shot}`;
      },
    },);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-1-levels-are-in-facts',
      title: 'the facts file holds a measured level for each of the five tracks measured on the first open',
      body: async function firstLevelsStored(): Promise<string> {
      /**
       Stored levels of the five tracks, which fails with the clear phrase when none were written yet.
       */
        const levels = requireLevelsInFacts({
          facts,
          expectedPaths,
          where: 'step 1 facts file',
        },);
        return `${String(levels.size,)} levels in ${factsFile?.name
          .kind
          ?? 'facts'} file`;
      },
    },);
  return {
    expectedPaths,
    installation,
    titles,
  };
}
