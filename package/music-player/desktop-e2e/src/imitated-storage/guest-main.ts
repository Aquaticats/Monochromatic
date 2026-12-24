#!/usr/bin/env node
/**
 The part of a run that happens inside the guest: build one storage, start the app on it three times, do what a
 person does, and print what was seen as one line of JSON.

 Run as `node guest-main.ts <storage name>`.

 @packageDocumentation
 */

import {
  writeFile,
  readFile,
  readdir,
  stat,
} from 'node:fs/promises';
import { dirname, } from 'node:path';
import { setTimeout as pause, } from 'node:timers/promises';
import { fileURLToPath, } from 'node:url';

import {
  BLOCK_COUNTS_FILE,
  forcedFiles,
  mountStorage,
  opensOfFilesEndingIn,
  pathExists,
  runHoldingEventLoop,
  SLEEP_AFTER_MS,
  STORAGES,
  waitedOn,
} from '@monochromatic-dev/imitated-storage-core/ts';

import { saysTrackWasMeasured, } from './app-log-lines.ts';
import { timelineOfClick, } from './click-timeline.ts';
import {
  clickToSound,
  countsOf,
  HANG_MS,
  LIBRARY,
  loopbackBytes,
  msUntilMeasuringEnds,
  type ProbedKey,
  ROW,
  start,
  underrunLines,
} from './guest-steps.ts';
import { writeLibrary, } from './library.ts';
import {
  newestSweepHasEnded,
  SWEEP_STARTED,
} from './newest-sweep-has-ended.ts';
import { probeWhileMeasuring, } from './probe-while-measuring.ts';

/**
 Programs the storages run, as the setup script leaves them in the guest.
 */
const GUEST_PROGRAMS = {
  node: '/opt/mp/node',
  rclone: '/opt/mp/rclone',
} as const;

/**
 What the path of a track of the made library ends with.
 */
const TRACK_ENDING = '.wav';

/**
 Ending of a storage's name that asks for a read-only mount; only for the network storages.
 */
const READ_ONLY = '-read-only';

/**
 Where the storages package mounts a network folder.
 */
const NETWORK_MOUNT = '/mnt/n';

/**
 Folders of short tracks and tracks in each: 2000 tracks to walk and measure.
 */
const SHAPE = {
  folders: 40,
  tracksPerFolder: 50,
} as const;

/**
 A key slower than this is looked into.
 */
const SLOW_MS = 200;

/**
 A person needs about a second to aim.
 */
const AIM_MS = 1_000;

/**
 Time on top of the sleeping disk's own for it to have stopped.
 */
const ASLEEP_MARGIN_MS = 2_000;

/**
 Time given to a start before something is done to it.
 */
const SETTLE_MS = 3_000;

/**
 Time the warm start is left alone.
 */
const WARM_SETTLE_MS = 2_000;

/**
 How many underrun lines and slow keys are written out.
 */
const UNDERRUNS_KEPT = 5;

/**
 How many slow keys are explained.
 */
const SLOW_KEYS_KEPT = 4;

/**
 Which of the probed keys, sorted by time, is written as the median.
 */
const MEDIAN_AT = 20;

/**
 Runs every step on one storage.

 @param name - storage to try

 @returns everything seen, as written to the result
 */
async function main(name: string,): Promise<Record<string, unknown>> {
  /**
   Whether the music folder is to be mounted read-only, as a share that cannot be written is.
   */
  const readOnly = name.endsWith(READ_ONLY,);
  /**
   The storage asked for.
   */
  const storage = STORAGES[readOnly ? name.slice(
    0,
    -READ_ONLY.length,
  ) : name];
  if (storage === undefined)
    throw new Error(`no storage named ${name}`,);
  if (!(await pathExists(LIBRARY,)))
    await writeLibrary({
      root: LIBRARY,
      folders: SHAPE.folders,
      tracksPerFolder: SHAPE.tracksPerFolder,
    },);
  /**
   The storage with the library on it.
   */
  const mounted = await mountStorage({
    storage,
    library: LIBRARY,
    programs: GUEST_PROGRAMS,
  },);
  if (readOnly)
    runHoldingEventLoop({
      command: 'mount',
      args: [
        '-o',
        'remount,ro',
        NETWORK_MOUNT,
      ],
    },);
  mounted.dropCaches();
  /**
   Loopback bytes before the first start.
   */
  const bytesBefore = loopbackBytes();

  // First start, cold, without levels: playing and using the window while the library is measured.
  /**
   The first start.
   */
  const first = await start({
    mounted,
    name: `${name}-first`,
  },);
  // A person needs about a second to aim; a click given as the rows are laid out was seen to be lost.
  await pause(AIM_MS,);
  /**
   The click on the first row.
   */
  const click = await clickToSound({
    app: first.app,
    y: ROW.first,
  },);
  /**
   Keys probed while measuring, and what the sound server had connected while the first track should have been playing.
   */
  const {
    keys,
    links,
  } = await probeWhileMeasuring({
    app: first.app,
    mounted,
  },);
  /**
   When the busy stretch ended.
   */
  const busyEnd = Date.now();
  /**
   Silences in the recording while playing.
   */
  const gaps = first.app
    .gaps(
    click.from + Math.max(
      click.heardMs,
      0,
    ),
    busyEnd,
    );
  /**
   How long measuring still took after the busy stretch, or -1 when it did not end in time.
   */
  const sweptMs = await msUntilMeasuringEnds(first.app,);
  /**
   Tracks measured by the end of the wait.
   */
  const measuredLines = first.app
    .log()
    .filter(function one(line,): boolean {
      return saysTrackWasMeasured(line,);
    },);
  /**
   Measurements made, and tracks they were made of.
   */
  const measured = {
    measurements: measuredLines.length,
    tracks: new Set(measuredLines.map(function key(line,): string {
      return line.slice(line.indexOf('key=',),);
    },),).size,
  };
  /**
   App-counted underruns.
   */
  const underruns = underrunLines(first.app,);
  /**
   Time until the app left.
   */
  const quit = await first.app
    .quit();
  /**
   Calls of the first start.
   */
  const firstCounts = countsOf({
    trace: first.trace,
    mounted,
  },);
  /**
   Loopback bytes of the first start.
   */
  const firstBytes = loopbackBytes() - bytesBefore;

  // Second start, cold, after a restart: are the levels there, and a click without measuring running.
  mounted.dropCaches();
  /**
   The second start.
   */
  const second = await start({
    mounted,
    name: `${name}-second`,
  },);
  // Over a folder that cannot be written the click comes while the walk may still go on.
  await pause(name === 'sleeping-disk' ? SLEEP_AFTER_MS + ASLEEP_MARGIN_MS : (readOnly ? AIM_MS : SETTLE_MS),);
  mounted.dropCaches();
  /**
   Click with whatever measuring is left.
   */
  const quietClick = await clickToSound({
    app: second.app,
    y: ROW.first,
  },);
  await pause(SETTLE_MS,);
  /**
   Tracks measured again after the restart.
   */
  const remeasured = second.app
    .log()
    .filter(function one(line,): boolean {
      return saysTrackWasMeasured(line,);
    },)
    .length;
  /**
   Whether the second start was still measuring.
   */
  const secondSweeping = second.app
    .log()
    .some(function began(line,): boolean {
      return line.includes(SWEEP_STARTED,);
    },)
    && (!newestSweepHasEnded(second.app
      .log(),));
  /**
   Quit of the second start.
   */
  const secondQuit = await second.app
    .quit();
  /**
   Calls of the second start.
   */
  const secondCounts = countsOf({
    trace: second.trace,
    mounted,
  },);

  // Third start, warm.
  /**
   The third start.
   */
  const third = await start({
    mounted,
    name: `${name}-third`,
  },);
  await pause(WARM_SETTLE_MS,);
  // A network storage stops answering, and the person quits over it; a drive in the computer goes on.
  mounted.hang(HANG_MS,);
  /**
   Quit while the drive is silent.
   */
  const quitOverSilentDrive = await third.app
    .quit();
  await pause(HANG_MS,);

  /**
   The facts file the app keeps in the music folder.
   */
  const hidden = `${mounted.library}/.monochromatic-music-player`;
  /**
   Sizes of what is in it.
   */
  const facts = await pathExists(hidden,)
    ? await Promise.all((await readdir(hidden,)).map(async function size(entry,): Promise<string> {
      return `${entry} ${String((await stat(`${hidden}/${entry}`,)).size,)} bytes`;
    },),)
    : [];
  /**
   Block requests, for a block storage.
   */
  const block = storage.family === 'block' ? JSON.parse(await readFile(
    BLOCK_COUNTS_FILE,
    'utf8',
  ),) as unknown : null;
  await mounted.unmount();

  /**
   What happened between each click and its sound.
   */
  const clickTimelines = {
    whileMeasuring: await timelineOfClick({
      app: first.app,
      tracePath: first.trace,
      click,
    },),
    afterRestart: await timelineOfClick({
      app: second.app,
      tracePath: second.trace,
      click: quietClick,
    },),
  };

  return {
    storage: name,
    clickTimelines,
    coldListMs: first.listMs,
    secondColdListMs: second.listMs,
    warmListMs: third.listMs,
    clickToSoundWhileMeasuringMs: click.heardMs,
    clickToSoundAfterRestartMs: quietClick.heardMs,
    secondStartStillMeasuring: secondSweeping,
    recordingWhileMeasuring: first.app
      .recorded(
      click.from,
      busyEnd,
      ),
    soundLinks: links,
    gaps: gaps.map(function relative([at, length,]: readonly [
      number,
      number
    ],): string {
      return `${String(length,)} ms at +${String(at - click.from,)} ms`;
    },),
    underrunLines: underruns.slice(
      0,
      UNDERRUNS_KEPT,
    ),
    underrunLineCount: underruns.length,
    keyMaxMs: Math.max(...keys.map(function took(key: ProbedKey,): number {
      return key.tookMs;
    },),),
    keyMedianMs: keys.map(function took(key: ProbedKey,): number {
      return key.tookMs;
    },)
      .toSorted(function up(
        a,
        b,
      ): number {
        return a - b;
      },)[MEDIAN_AT],
    keysUnanswered: keys.filter(function lost(key: ProbedKey,): boolean {
      return key.tookMs === (-1);
    },)
      .length,
    sweepEndedMs: sweptMs === (-1) ? -1 : (busyEnd + sweptMs)
      - first.app
        .startedAt,
    measured,
    remeasured,
    quit,
    secondQuit,
    quitOverSilentDrive,
    facts,
    fetchedBytesFirstStart: storage.family === 'network' ? firstBytes : null,
    bytesReadByTwoThreads: firstCounts.twice,
    musicOpensFirstStart: opensOfFilesEndingIn({
      calls: firstCounts.calls,
      ending: TRACK_ENDING,
    },),
    musicOpensSecondStart: opensOfFilesEndingIn({
      calls: secondCounts.calls,
      ending: TRACK_ENDING,
    },),
    fsyncsFirstStart: forcedFiles(firstCounts.calls,),
    fsyncsSecondStart: forcedFiles(secondCounts.calls,),
    block,
    firstStartCalls: firstCounts.totals,
    secondStartCalls: secondCounts.totals,
    waitedOnForClick: waitedOn({
      calls: firstCounts.calls,
      from: click.from,
      to: click.from + Math.max(
        click.heardMs,
        0,
      ),
    },),
    waitedOnForList: waitedOn({
      calls: firstCounts.calls,
      from: first.app
        .startedAt,
      to: first.app
        .startedAt
        + first.listMs,
    },),
    slowKeys: keys.filter(function slow(key: ProbedKey,): boolean {
      return key.tookMs >= SLOW_MS;
    },)
      .slice(
      0,
      SLOW_KEYS_KEPT,
      )
      .map(function explain(key: ProbedKey,): object {
        return {
          atMs: key.from
            - first.app
              .startedAt,
          tookMs: key.tookMs,
          calls: waitedOn({
            calls: firstCounts.calls,
            from: key.from,
            to: key.from + key.tookMs,
          },),
        };
      },),
  };
}

/**
 What was seen, or why the storage could not be tried.
 */
const result = await main(process.argv[2] ?? '',);
await writeFile(
  `/var/tmp/result-${process.argv[2] ?? ''}.json`,
  JSON.stringify(result,),
);
process.stdout
  .write(`${JSON.stringify(result,)}\n`,);
process.exit(0,);
