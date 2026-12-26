/**
 Step with an earlier version's private cache and a library without a facts file: every track is measured anew and the
 results go into the music folder, because the owner decided on 2026-12-23 that there is no carrying over from the
 private cache ("always re-measure").

 @packageDocumentation
 */

/* oxlint-disable no-restricted-syntax/no-function-root-let -- The step gathers observations from sequential checks into variables filled later by each check body. */
/* oxlint-disable eslint/no-magic-numbers -- 800 ms is the settle pause after the sweeps finish and before reading the screen. */
/* oxlint-disable typescript/require-await -- The Recorder check contract takes a Promise-returning body; these checks throw before any await. */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { expect, } from './errors.ts';
import { buildSmallLibrary, } from './music-folder-cache-library.ts';
import {
  type DeviceFolders,
  deviceFactsOf,
  measuredTrackCount,
  readCacheFolderContents,
  requireLevelsInFacts,
  startCacheSession,
  SWEEP_TIMEOUT_MS,
  visibleTrackTitles,
} from './music-folder-cache-probes.ts';
import {
  waitForLogLines,
  waitForMeasuringToEnd,
} from './music-folder-cache-waits-on-the-app-log.ts';
import { expectTrackTitles, } from './music-folder-cache-titles.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';

/**
 How long the facts file may take to list the freshly measured tracks, in milliseconds.
 */
const FACTS_WAIT_MS = 20_000;

/**
 Pause between two looks at the facts file, in milliseconds.
 */
const FACTS_POLL_MS = 100;

/**
 Plants files of an earlier version's private cache in a device's config folder: the legacy plain cache file the app
 deletes on start, and a placeholder in the encrypted peak-cache folder that cannot be opened without a secret.
 
 @param xdg - device's scratch XDG root
 
 @example
 ```ts
 await plantEarlierVersionPrivateCache('/work/device-d-xdg');
 ```
 */
async function plantEarlierVersionPrivateCache(xdg: string,): Promise<void> {
  /**
   App config folder under the scratch XDG config home.
   */
  const config = join(
    xdg,
    'config',
    'musicplayer',
  );
  await mkdir(
    join(
      config,
      'peak-cache',
    ),
    { recursive: true, },
  );
  // Stand-in for the legacy plain cache file the app deletes on start; the real encrypted earlier-version cache cannot
  // be produced without this device's keystore secret.
  await writeFile(
    join(
      config,
      'decisions.db',
    ),
    'earlier-version private cache stand-in',
  );
  await writeFile(
    join(
      config,
      'peak-cache',
      'private-cache-stand-in.bin',
    ),
    'earlier-version encrypted private cache stand-in',
  );
}

/**
 Runs the no-carry-over step: plants an earlier version's private cache in a device that has no facts file in its
 library, starts the app and checks every track is measured anew and the results land in the music folder.
 
 @param context - the run's context
 
 @param deviceD - scratch home and XDG folders of the no-carry-over device
 
 @example
 ```ts
 await runPrivateCacheRemearStep({ context, deviceD });
 ```
 */
export async function runPrivateCacheRemearStep(
  {
    context,
    deviceD,
  }: {
    readonly context: Parameters<typeof startCacheSession>[0]['context'];
    readonly deviceD: DeviceFolders;
  },
): Promise<void> {
  /**
   Fresh library without a hidden facts file.
   */
  const library = join(
    context.base,
    'music-folder-cache-private-cache-library',
  );
  /**
   Paths the fresh facts file must list.
   */
  const { paths: expectedPaths, } = await buildSmallLibrary(library,);
  await plantEarlierVersionPrivateCache(deviceD.xdg,);
  /**
   Titles read on screen.
   */
  let titles: readonly string[] = [];
  /**
   Distinct tracks measured in this launch.
   */
  let measured = 0;
  /**
   Whether the app logged that it deleted the earlier-version plain cache file.
   */
  let legacyDeleted = false;
  /**
   Launch on the fresh library with the planted earlier-version private cache.
   */
  await using session = await startCacheSession({
    context,
    library,
    device: deviceD,
    label: 'cache-d-1',
  },);
  legacyDeleted = await waitForLogLines({
    session,
    text: 'deleted legacy plain peak cache file',
    atLeast: 1,
    timeoutMs: 5_000,
  },);
  await waitForMeasuringToEnd({
    session,
    timeoutMs: SWEEP_TIMEOUT_MS,
  },);
  await wait(800,);
  titles = await visibleTrackTitles(session,);
  measured = await measuredTrackCount(session,);
  await quitAndWaitProcessGone(session,);
  /**
   Moment when the wait for the facts file ends.
   */
  const deadline = Date.now() + FACTS_WAIT_MS;
  /**
   Hidden folder read while waiting for the facts file.
   */
  let cache = await readCacheFolderContents(library,);
  /**
   Facts of the one device file found.
   */
  let { facts, } = deviceFactsOf({
    contents: cache,
  },);
  // Wait until the facts file lists the tracks, bounded.
  while ((facts.size < expectedPaths.length) && (Date.now() < deadline)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the facts file is written in batches while measuring
    await wait(FACTS_POLL_MS,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look reads the cache folder the previous pause let change
    cache = await readCacheFolderContents(library,);
    ({ facts, } = deviceFactsOf({
      contents: cache,
    },));
  }
  /**
   Facts file of the one device.
   */
  const { factsFile, } = deviceFactsOf({
    contents: cache,
  },);
  context.recorder
    .setGroup('music-folder-cache',);
  await context.recorder
    .check({
      id: 'music-folder-cache/no-carry-over-from-private-cache',
      title: 'with an earlier version\'s private cache and no facts file in the music folder, every track is measured anew and the list is built from the music folder',
      body: async function remeasuredAnew(): Promise<string> {
        expectTrackTitles({
          titles,
          expectedWords: [
            'One',
            'Two',
            'Three',
            'Four',
            'Five',
          ],
          forbiddenWords: [],
          what: 'no-carry-over list',
        },);
        expect({
          condition: legacyDeleted,
          message: 'the app did not report deleting the earlier-version plain private cache file',
        },);
        expect({
          condition: measured === expectedPaths.length,
          message: `the no-carry-over launch measured ${String(measured,)} distinct tracks, expected all ${
          String(expectedPaths.length,)
        } of them to be measured anew`,
        },);
        expect({
          condition: facts.size === expectedPaths.length,
          message: `the facts file lists ${String(facts.size,)} tracks, expected ${
          String(expectedPaths.length,)
        }`,
        },);
        return `${String(measured,)} tracks measured anew; facts file ${factsFile?.name
          .kind
          ?? 'facts'} lists ${
        String(facts.size,)
      }`;
      },
    },);
  await context.recorder
    .check({
      id: 'music-folder-cache/no-carry-over-levels-land-in-music-folder',
      title: 'the levels of the tracks measured anew land in the music folder\'s facts file, not carried over from the private cache',
      body: async function levelsLand(): Promise<string> {
      /**
       Levels of the re-measured tracks, failing clearly until the measured-levels task lands.
       */
        const levels = requireLevelsInFacts({
          facts,
          expectedPaths,
          where: 'no-carry-over facts file',
        },);
        return `${String(levels.size,)} re-measured levels in the music folder`;
      },
    },);
}
