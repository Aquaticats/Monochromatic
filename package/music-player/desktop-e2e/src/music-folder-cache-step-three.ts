/**
 Step 3 of the music-folder-cache session: changes made to the library while the app is closed.

 @packageDocumentation
 */

/* oxlint-disable eslint/no-duplicate-imports -- Two names from the same module are imported beside the existing type import. */
/* oxlint-disable typescript/require-await -- The Recorder check contract takes a Promise-returning body; this check throws or reads already-loaded state before any await. */


/* oxlint-disable no-restricted-syntax/no-function-root-let -- The step gathers observations from sequential checks into one object across their await scopes, and each let is filled later by a check body rather than read across statements. */


import {
  writeFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { expect, } from './errors.ts';
import { waveBytes, } from './library.ts';
import { expectTrackTitles, } from './music-folder-cache-titles.ts';
import {
  ADDED_TRACK_NAME,
  REPLACED_TWO_HERTZ,
  REPLACED_TWO_SECONDS,
  REPLACED_TRACK_NAME,
  REMOVED_TRACK_NAME,
  SMALL_LIBRARY_FOLDER,
} from './music-folder-cache-library.ts';
import {
  cacheFolderOf,
  type DeviceFolders,
  deviceFactsOf,
  measuredTrackCount,
  readCacheFolderContents,
  requireLevelsInFacts,
  startCacheSession,
  SWEEP_TIMEOUT_MS,
  type CacheFolderContents,
  visibleTrackTitles,
} from './music-folder-cache-probes.ts';
import { waitForMeasuringToEnd, } from './music-folder-cache-waits-on-the-app-log.ts';
import type { FirstStepsState, } from './music-folder-cache-steps-one-to-three.ts';
import {
  RESTART_SETTLE_MS,
  waitForFactsPaths,
} from './music-folder-cache-steps-one-to-three.ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';

/**
 Step 3: adds, replaces and removes files while the app is closed, then restarts and checks the list, that only the
 two changed tracks are measured and that the levels reach the facts file.
 
 @param context - the run's context
 
 @param library - small library folder
 
 @param device - first device's folders
 
 @param first - observations from steps 1 and 2
 
 @example
 ```ts
 await runChangedWhileClosedStep({ context, library, device, first, });
 ```
 */
export async function runChangedWhileClosedStep(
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
   Album folder inside the library.
   */
  const album = join(
    library,
    SMALL_LIBRARY_FOLDER,
  );
  await writeFile(
    join(
      album,
      ADDED_TRACK_NAME,
    ),
    waveBytes({
      seconds: 2,
      hertz: 523,
    },),
  );
  await writeFile(
    join(
      album,
      REPLACED_TRACK_NAME,
    ),
    waveBytes({
      seconds: REPLACED_TWO_SECONDS,
      hertz: REPLACED_TWO_HERTZ,
    },),
  );
  await rm(
    join(
      album,
      REMOVED_TRACK_NAME,
    ),
  );
  /**
   Paths the facts file should list after the changes.
   */
  const expectedPaths = [
    ...first.expectedPaths
      .filter(function kept(path,): boolean {
        return !path.endsWith(REMOVED_TRACK_NAME,);
      },),
    `${SMALL_LIBRARY_FOLDER}/${ADDED_TRACK_NAME}`,
  ].toSorted();
  /**
   Titles that must replace Three on screen.
   */
  let titles: readonly string[] = [];
  /**
   Hidden folder after the restart.
   */
  let cache: CacheFolderContents = {
    cacheFolder: cacheFolderOf(library,),
    files: [],
    installations: new Map(),
  };
  /**
   Measurements logged during this launch.
   */
  let measured = 0;
  /**
   Screenshot of the changed list.
   */
  /**
   Screenshot of the changed list.
   */
  let shot = '';
  /**
   Restart after the library changes.
   */
  await using session = await startCacheSession({
    context,
    library,
    device,
    label: 'cache-a-3',
  },);
  await waitForMeasuringToEnd({
    session,
    timeoutMs: SWEEP_TIMEOUT_MS,
  },);
  await waitForFactsPaths({
    library,
    expectedPaths,
  },);
  await wait(RESTART_SETTLE_MS,);
  titles = await visibleTrackTitles(session,);
  shot = await session.shot('music-folder-cache-step-3-changed-list',);
  measured = await measuredTrackCount(session,);
  cache = await readCacheFolderContents(library,);
  await quitAndWaitProcessGone(session,);
  /**
   Facts of this device after the changed restart.
   */
  const {
    facts,
    factsFile,
  } = deviceFactsOf({
    contents: cache,
    expectedInstallation: first.installation,
  },);
  context.recorder
    .setGroup('music-folder-cache',);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-3-list-and-two-measured',
      title: 'after a file is added, one replaced under the same name and one removed while closed, the next start shows the new list, measures exactly two tracks and forgets the removed row',
      body: async function changedListAndTwoMeasured(): Promise<string> {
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
          what: 'step 3 changed list',
        },);
        expect({
          condition: measured === 2,
          message: `the changed restart measured ${String(measured,)} tracks, expected exactly the added and the replaced one (2)`,
        },);
        expect({
          condition: JSON.stringify([...facts.keys(),].toSorted(),) === JSON.stringify(expectedPaths,),
          message: `the facts file lists ${JSON.stringify([...facts.keys(),].toSorted(),)}, not ${JSON.stringify(expectedPaths,)}`,
        },);
        return `titles ${JSON.stringify(titles,)}; ${String(measured,)} measured; shot ${shot}`;
      },
    },);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-3-levels-are-in-facts',
      title: 'the two measured tracks and the unchanged tracks have their levels in the facts file after the changes',
      body: async function changedLevelsStored(): Promise<string> {
      /**
       Levels of the five live tracks, failing clearly when the levels task has not landed.
       */
        const levels = requireLevelsInFacts({
          facts,
          expectedPaths,
          where: 'step 3 facts file',
        },);
        return `${String(levels.size,)} levels in ${factsFile?.name
          .kind
          ?? 'facts'} file`;
      },
    },);
}
