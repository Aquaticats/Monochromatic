#!/usr/bin/env node
/**
 The part of a run that happens inside the guest: build one storage, start the app on it three times, do what a
 person does, and print what was seen as one line of JSON.

 Run as `node guest-main.ts <storage name>`.

 @packageDocumentation
 */

import {
  readFileSync,
  writeFileSync,
} from 'node:fs';
import {
  readdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  type App,
  startApp,
} from './app-session.ts';
import {
  countsUnderrun,
  saysTrackWasMeasured,
  showsListWithRows,
  showsMovedFocus,
} from './app-log-lines.ts';
import { writeLibrary, } from './library.ts';
import {
  newestSweepHasEnded,
  SWEEP_STARTED,
} from './newest-sweep-has-ended.ts';
import { runHoldingEventLoop, } from './shell.ts';
import { SLEEP_AFTER_MS, } from './disk-model.ts';
import {
  type Mounted,
  mountStorage,
  pause,
  STORAGES,
} from './storages.ts';
import {
  bytesReadTwice,
  type Call,
  storageCalls,
  totalsByThread,
} from './trace.ts';
import {
  forcedFiles,
  musicOpens,
  waitedOn,
} from './trace-summary.ts';
import { pathExists, } from './whether-path-exists.ts';

/**
 Where the library is generated once.
 */
const LIBRARY = '/var/tmp/library';

/**
 Folders of short tracks and tracks in each: 2000 tracks to walk and measure.
 */
const SHAPE = {
  folders: 40,
  tracksPerFolder: 50,
} as const;

/**
 How long a start may take before its list counts as never shown.
 */
const LIST_BOUND_MS = 180_000;

/**
 How long a click or a key may take before it counts as unanswered.
 */
const ANSWER_BOUND_MS = 30_000;

/**
 How long the run waits for measuring to end before quitting over it.
 */
const SWEEP_BOUND_MS = 45_000;

/**
 Pause between two looks at the log while measuring is waited for.
 */
const SWEEP_POLL_MS = 100;

/**
 A network folder stops answering for this long.
 */
const HANG_MS = 12_000;

/**
 A key slower than this is looked into.
 */
const SLOW_MS = 200;

/**
 How many keys are probed while the library is measured.
 */
const KEY_PROBES = 40;

/**
 The rows of the first folder's tracks in a 1200 by 800 window.
 */
const ROW = {
  x: 900,
  first: 90,
  second: 162,
} as const;

/**
 One key given to the window: when, and how long it stayed unanswered, or -1.
 */
type ProbedKey = {
  readonly from: number;
  readonly tookMs: number;
};

/**
 Clicks a row and gives the time until sound was recorded.
 */
async function clickToSound(
  {
    app,
    y,
  }: {
    readonly app: App;
    readonly y: number
  },
): Promise<{
  from: number;
  heardMs: number
}> {
  /**
   When the click was given.
   */
  const from = Date.now();
  await app.send(`click ${String(ROW.x,)} ${String(y,)} left`,);
  while ((Date.now() - from) < ANSWER_BOUND_MS) {
    /**
     First sound since the click.
     */
    const heard = app.soundSince(from,);
    if (heard !== 0)
      return {
        from,
        heardMs: heard - from,
      };
    // oxlint-disable-next-line eslint/no-await-in-loop -- polling the recording
    await pause(10,);
  }
  return {
    from,
    heardMs: -1,
  };
}

/**
 Waits until the app has nothing left to measure, and gives the wait in milliseconds, or -1 when it did not end in time.
 */
async function msUntilMeasuringEnds(app: App,): Promise<number> {
  /**
   Start of the wait.
   */
  const from = Date.now();
  while ((Date.now() - from) < SWEEP_BOUND_MS) {
    if (newestSweepHasEnded(app.log(),))
      return Date.now() - from;
    // oxlint-disable-next-line eslint/no-await-in-loop -- polling the log
    await pause(SWEEP_POLL_MS,);
  }
  return -1;
}

/**
 Moves the focus and gives how long the window left the key unanswered.
 */
async function probeKey(app: App,): Promise<ProbedKey> {
  /**
   Lines before the key.
   */
  const after = app.log()
    .length
    - 1;
  /**
   When the key was given.
   */
  const from = Date.now();
  await app.send('key tab tap',);
  return {
    from,
    tookMs: await app.waitFor(
      showsMovedFocus,
      after,
      ANSWER_BOUND_MS,
    ),
  };
}

/**
 What the app counted as underruns in its log.
 */
function underrunLines(app: App,): string[] {
  return app.log()
    .filter(function counts(line,): boolean {
      return countsUnderrun(line,);
    },);
}

/**
 One start of the app with its trace kept.
 */
async function start(
  {
    mounted,
    name,
  }: {
    readonly mounted: Mounted;
    readonly name: string
  },
): Promise<{
  app: App;
  listMs: number;
  trace: string
}> {
  /**
   Where this start's trace goes.
   */
  const trace = `/var/tmp/trace-${name}`;
  /**
   The running app.
   */
  const app = await startApp({
    music: mounted.music,
    home: mounted.home,
    tracePath: trace,
  },);
  /**
   Time until rows stand in the window.
   */
  const waited = await app.waitFor(
    showsListWithRows,
    0,
    LIST_BOUND_MS,
  );
  return {
    app,
    listMs: waited === (-1) ? -1 : Date.now() - app.startedAt,
    trace,
  };
}

/**
 The calls and counts of one start.
 */
async function countsOf(
  {
    trace,
    mounted,
  }: {
    readonly trace: string;
    readonly mounted: Mounted
  },
): Promise<{
  calls: Call[];
  totals: ReturnType<typeof totalsByThread>;
  twice: number
}> {
  /**
   Calls on the storage.
   */
  const calls = storageCalls({
    trace: await readFile(
      trace,
      'utf8',
    ),
    roots: [
      mounted.music,
      mounted.home,
    ],
  },);
  return {
    calls,
    totals: totalsByThread(calls,),
    twice: bytesReadTwice(calls,),
  };
}

/**
 Bytes the loopback has sent, which for a network folder is what was fetched.
 */
async function loopbackBytes(): Promise<number> {
  return Number(await readFile(
    '/sys/class/net/lo/statistics/tx_bytes',
    'utf8',
  ),);
}

/**
 Where the music is changed from: a network folder's server, else the folder itself.
 */
async function elsewhere(mounted: Mounted,): Promise<string> {
  return await pathExists('/var/tmp/mp-server/music',)
    && mounted.music
      .startsWith('/mnt/n',)
    ? '/var/tmp/mp-server/music'
    : mounted.music;
}

/**
 Runs every step on one storage.
 */
async function main(name: string,): Promise<Record<string, unknown>> {
  /**
   The storage asked for.
   */
  const storage = STORAGES[name];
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
    serverScript: `${import.meta.dirname}/block-server.ts`,
  },);
  /**
   Folder in which the music is changed from elsewhere, found before anything is measured.
   */
  const changedIn = await elsewhere(mounted,);
  await mounted.dropCaches();
  /**
   Loopback bytes before the first start.
   */
  const bytesBefore = await loopbackBytes();

  // First start, cold, without levels: playing and using the window while the library is measured.
  /**
   The first start.
   */
  const first = await start({
    mounted,
    name: `${name}-first`,
  },);
  // A person needs about a second to aim; a click given as the rows are laid out was seen to be lost.
  await pause(1_000,);
  /**
   The click on the first row.
   */
  const click = await clickToSound({
    app: first.app,
    y: ROW.first,
  },);
  /**
   Key probes while measuring.
   */
  const keys: ProbedKey[] = [];
  /**
   What the sound server had connected while the first track should have been playing.
   */
  const links: string[] = [];
  /**
   What is done at which probe, as a person would.
   */
  const actions: Record<number, () => unknown> = {
    // The commands and writes of these actions hold the event loop, as the recording runs meanwhile.
    3: function readLinks(): void {
      links.push(...runHoldingEventLoop({
        command: 'pw-link',
        args: ['--links',],
      },)
        .split('\n',),);
    },
    4: async function saveSettings(): Promise<void> {
      await first.app
        .send('key ctrl press',);
      await first.app
        .send('key shift press',);
      await first.app
        .send('key 1 tap',);
      await first.app
        .send('key shift release',);
      await first.app
        .send('key ctrl release',);
    },
    8: async function changeTrack(): Promise<void> {
      await first.app
        .send(`click ${String(ROW.x,)} ${String(ROW.second,)} left`,);
    },
    12: function changeFiles(): void {
      // oxlint-disable-next-line no-restricted-syntax/no-sync -- written while the recording runs; see doc/synchronous-calls-in-the-imitated-storage-bench.md
      writeFileSync(
        `${changedIn}/set 000/added.wav`,
        readFileSync(`${LIBRARY}/set 000/000.wav`,),
      );
      runHoldingEventLoop({
        command: 'mv',
        args: [
          `${changedIn}/set 001/000.wav`,
          `${changedIn}/set 001/renamed.wav`,
        ],
      },);
    },
    18: function stopAnswering(): void {
      mounted.hang(HANG_MS,);
    },
  };
  for (const at of Array.from(
    { length: KEY_PROBES, },
    function index(
      _unused,
      probe,
    ): number {
      return probe;
    },
  )) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one action after another
    await actions[at]?.();
    // oxlint-disable-next-line eslint/no-await-in-loop -- keys one by one
    keys.push(await probeKey(first.app,),);
    // oxlint-disable-next-line eslint/no-await-in-loop -- paced
    await pause(350,);
  }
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
  const firstCounts = await countsOf({
    trace: first.trace,
    mounted,
  },);
  /**
   Loopback bytes of the first start.
   */
  const firstBytes = await loopbackBytes() - bytesBefore;

  // Second start, cold, after a restart: are the levels there, and a click without measuring running.
  await mounted.dropCaches();
  /**
   The second start.
   */
  const second = await start({
    mounted,
    name: `${name}-second`,
  },);
  await pause(name === 'sleeping-disk' ? SLEEP_AFTER_MS + 2_000 : 3_000,);
  await mounted.dropCaches();
  /**
   Click with whatever measuring is left.
   */
  const quietClick = await clickToSound({
    app: second.app,
    y: ROW.first,
  },);
  await pause(3_000,);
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
  const secondCounts = await countsOf({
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
  await pause(2_000,);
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
  const hidden = `${mounted.music}/.monochromatic-music-player`;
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
    '/run/mp/disk/stats.json',
    'utf8',
  ),) as unknown : null;
  await mounted.unmount();

  return {
    storage: name,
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
      5,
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
      },)[20],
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
    musicOpensFirstStart: musicOpens(firstCounts.calls,),
    musicOpensSecondStart: musicOpens(secondCounts.calls,),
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
      4,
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
