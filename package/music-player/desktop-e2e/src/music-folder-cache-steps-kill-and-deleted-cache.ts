/**
 Steps 6 and 7 of the music-folder-cache session: SIGKILL while measuring, and deleting the hidden folder while the
 app runs.

 @packageDocumentation
 */

/* oxlint-disable eslint/no-await-in-loop -- Each look waits for the folder state that the previous pause let change. */
/* oxlint-disable typescript/require-await -- The Recorder check contract takes a Promise-returning body; this check throws or reads already-loaded state before any await. */


/* oxlint-disable no-restricted-syntax/no-function-root-let -- The step gathers observations from sequential checks into one object across their await scopes, and each let is filled later by a check body rather than read across statements. */


import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  CheckFailureError,
  expect,
} from './errors.ts';
import { killStateOf, } from './music-folder-cache-kill-state.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';
import { snapshotLibraryFiles, } from './library-snapshot.ts';
import { expectSameLevels, } from './music-folder-cache-expectations.ts';
import { buildKillLibrary, } from './music-folder-cache-library.ts';
import {
  type CachedFact,
  type CachedLevel,
  levelOfFact,
  liveFactsOf,
} from './music-folder-cache-files.ts';
import {
  type DeviceFolders,
  killUnit,
  measuredTrackCount,
  readCacheFolderContents,
  requireLevelsInFacts,
  startCacheSession,
  SWEEP_TIMEOUT_MS,
  waitForPidGone,
} from './music-folder-cache-probes.ts';
import {
  waitForLogLines,
  waitForMeasuringToEnd,
} from './music-folder-cache-waits-on-the-app-log.ts';
import { newestSweepHasEnded, } from './imitated-storage/newest-sweep-has-ended.ts';
import { pollUntilDeadline, } from './poll.ts';

/**
 Longest to wait for the facts file to hold the first measured level before SIGKILL, in milliseconds. The player writes
 waiting levels while it measures once more than its count threshold wait, or thirty seconds after its opening write;
 the kill library holds that threshold plus a margin of tracks still to measure, so the first written level always lands
 while the sweep is unfinished; this bound guards only against a hang.
 */
const KILL_LEVEL_WAIT_BOUND_MS = 120_000;

/**
 How long a restart after SIGKILL may take to finish the remaining measurements, in milliseconds.
 */
const RESTART_SWEEP_TIMEOUT_MS = 180_000;

/**
 Pause between two looks at the cache folder while waiting for a measured level, in milliseconds.
 */
const KILL_POLL_MS = 100;

/**
 Pause after a hidden folder is deleted while the app runs, in milliseconds.
 */
const DELETION_SETTLE_MS = 500;

/**
 Picks the stored levels of the expected paths out of a live facts map.
 
 @param facts - live facts read from a facts file
 
 @param paths - relative paths to collect
 
 @returns stored level of each path that has one
 
 @example
 ```ts
 levelsIn({ facts, paths: expectedPaths });
 ```
 */
function levelsIn(
  {
    facts,
    paths,
  }: {
    readonly facts: ReadonlyMap<string, CachedFact>;
    readonly paths: readonly string[];
  },
): ReadonlyMap<string, CachedLevel> {
  /**
   Levels collected for paths that have one in the facts file.
   */
  const levels = new Map<string, CachedLevel>();
  for (const path of paths) {
    /**
     Last fact of this path.
     */
    const fact = facts.get(path,);
    /**
     Level of that fact, if it holds measured values.
     */
    const level = fact === undefined ? undefined : levelOfFact(fact,);
    if (level !== undefined)
      levels.set(
        path,
        level,
      );
  }
  return levels;
}

/**
 Reads the live facts of the first installation that has a facts file in a hidden folder.
 
 @param library - library folder whose hidden folder is read
 
 @returns the facts and their installation number, empty when the folder has no facts file
 
 @example
 ```ts
 const { facts, installation } = await firstFactsOf(library);
 ```
 */
async function firstFactsOf(library: string,): Promise<{
  readonly facts: ReadonlyMap<string, CachedFact>;
  readonly installation: string;
}> {
  /**
   Read of the hidden folder.
   */
  const cache = await readCacheFolderContents(library,);
  for (const [installation, slot,] of cache.installations) {
    if (slot.facts !== undefined)
      return {
        installation,
        facts: liveFactsOf(slot.facts,),
      };
  }
  return {
    installation: '',
    facts: new Map(),
  };
}

/**
 Step 6: kills the app with SIGKILL while it measures a large library, then restarts it and checks it keeps what was
 written and measures only the rest.
 
 @param context - the run's context
 
 @param deviceK - scratch folders of the kill device
 
 @example
 ```ts
 await runKillWhileMeasuringStep({ context, deviceK });
 ```
 */
export async function runKillWhileMeasuringStep(
  {
    context,
    deviceK,
  }: {
    readonly context: Parameters<typeof startCacheSession>[0]['context'];
    readonly deviceK: DeviceFolders;
  },
): Promise<void> {
  /**
   Large library built for the kill step.
   */
  const library = `${context.base}/music-folder-cache-kill-library`;
  await buildKillLibrary(library,);
  /**
   Relative paths of the large library's tracks.
   */
  const expectedPaths = (await snapshotLibraryFiles({
    folder: library,
    includeHidden: false,
  },)).map(function pathOf(file,): string {
    return file.path;
  },);
  /**
   Facts after SIGKILL.
   */
  let factsAfterKill: ReadonlyMap<string, CachedFact> = new Map();
  /**
   Measurements written before SIGKILL.
   */
  let writtenBefore: ReadonlyMap<string, CachedLevel> = new Map();
  /**
   Whether the kill landed before the warming sweep reported its end.
   */
  let killedWhileMeasuring = false;
  /**
   Whether the killed app process was gone after SIGKILL.
   */
  /**
   Whether the killed process left /proc.
   */
  let gone = false;
  /**
   Launch while it measures the large library.
   */
  await using session = await startCacheSession({
    context,
    library,
    device: deviceK,
    label: 'cache-k-1',
  },);
  await waitForLogLines({
    session,
    text: 'warming sweep started',
    atLeast: 1,
    timeoutMs: SWEEP_TIMEOUT_MS,
  },);
  /**
   Moment after which the session stops waiting for its first written level because the app hangs.
   */
  const deadline = Date.now() + KILL_LEVEL_WAIT_BOUND_MS;
  while (Date.now() < deadline) {
    /**
     Facts currently on disk.
     */
    const current = await firstFactsOf(library,);
    factsAfterKill = current.facts;
    writtenBefore = levelsIn({
      facts: current.facts,
      paths: expectedPaths,
    },);

    /**
     What the levels on disk and the log of the sweep say to do now.
     */
    const state = killStateOf({
      written: writtenBefore.size,
      total: expectedPaths.length,
      sweepEnded: newestSweepHasEnded(await session.lines(),),
    },);
    if (state === 'kill') {
      killedWhileMeasuring = true;
      break;
    }
    if (state === 'too-late')
      break;
    await wait(KILL_POLL_MS,);
  }
  /**
   App process id before the SIGKILL.
   */
  const pid = session.appPid();
  await killUnit({
    unit: session.unit,
    pid,
  },);
  gone = await waitForPidGone({
    pid,
    attempts: 60,
  },);
  /**
   Facts after the whole unit was killed.
   */
  const afterKill = await firstFactsOf(library,);
  factsAfterKill = afterKill.facts;
  writtenBefore = levelsIn({
    facts: afterKill.facts,
    paths: expectedPaths,
  },);
  context.recorder
    .setGroup('music-folder-cache',);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-6-kill-keeps-written-levels',
      title: 'SIGKILL while measuring leaves the measured levels already written in the facts file for the next start',
      body: async function killKeepsWritten(): Promise<string> {
        if (writtenBefore.size === 0)
          throw new CheckFailureError(
            `levels-not-in-facts-file-yet: the SIGKILL start wrote no measured level into the facts file within ${String(KILL_LEVEL_WAIT_BOUND_MS,)} ms (${String(expectedPaths.length,)} tracks, kill landed while measuring: ${
            String(killedWhileMeasuring,)
          }, app gone: ${String(gone,)}); the player writes levels while it measures`,
          );
        expect({
          condition: killedWhileMeasuring,
          message: 'the warming sweep had already finished before SIGKILL, so the kill did not land while measuring',
        },);
        expect({
          condition: gone,
          message: 'the app process was still present after SIGKILL',
        },);
        expect({
          condition: writtenBefore.size < expectedPaths.length,
          message: `all ${String(expectedPaths.length,)} tracks were already measured before SIGKILL`,
        },);
        return `${String(writtenBefore.size,)} of ${String(expectedPaths.length,)} levels were written before SIGKILL`;
      },
    },);
  await context.recorder
    .check({
      id: 'music-folder-cache/step-6-restart-measures-only-the-rest',
      title: 'the start after SIGKILL keeps the levels it reads and measures only the tracks still missing one',
      body: async function restartMeasuresRest(): Promise<string> {
        if (writtenBefore.size === 0)
          throw new CheckFailureError(
            'levels-not-in-facts-file-yet: nothing was written before SIGKILL, so the restart has no kept levels to check and measures the whole library again',
          );
      /**
       Restarted session after the SIGKILL.
       */
        await using restarted = await startCacheSession({
          context,
          library,
          device: deviceK,
          label: 'cache-k-2',
        },);
        await waitForMeasuringToEnd({
          session: restarted,
          timeoutMs: RESTART_SWEEP_TIMEOUT_MS,
        },);
      /**
       Measurements logged by the restart.
       */
        const measured = await measuredTrackCount(restarted,);
      /**
       Facts after the restart's sweep.
       */
        const expectedMissing = expectedPaths.length - writtenBefore.size;
        await pollUntilDeadline({
          timeoutMs: 20_000,
          intervalMs: 100,
          check: async function allLevelsThere(): Promise<boolean> {
          /**
           Current facts of the killed device.
           */
            const current = await firstFactsOf(library,);
            return levelsIn({
              facts: current.facts,
              paths: expectedPaths,
            },)
              .size
              === expectedPaths.length;
          },
        },);
        await quitAndWaitProcessGone(restarted,);
      /**
       Final facts after the restart quit.
       */
        const finalFacts = await firstFactsOf(library,);
      /**
       All levels after the restart, failing clearly when some are still missing.
       */
        const finalLevels = requireLevelsInFacts({
          facts: finalFacts.facts,
          expectedPaths,
          where: 'step 6 facts after the restart',
        },);
      /**
       Kept subset of the levels that were written before SIGKILL.
       */
        const afterSubset = new Map([...writtenBefore.entries(),].map(function kept(entry: readonly [
          string,
          CachedLevel
        ],): [
          string,
          CachedLevel
        ] {
          return [
            entry[0],
            finalLevels.get(entry[0],) ?? {
              gain: Number.NaN,
              measuredPeak: Number.NaN,
              decisionKind: -1,
              measuredByIdentity: '',
            },
          ];
        },),);
        expectSameLevels({
          left: writtenBefore,
          right: afterSubset,
          what: 'step 6 levels written before SIGKILL',
        },);
        expect({
          condition: measured === expectedMissing,
          message: `the restart measured ${String(measured,)} tracks, expected only the ${String(expectedMissing,)} tracks still missing a level`,
        },);
        return `${String(writtenBefore.size,)} kept, ${String(measured,)} measured of ${String(expectedMissing,)} missing`;
      },
    },);
}
