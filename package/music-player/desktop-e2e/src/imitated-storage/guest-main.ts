/**
 The part of a run that happens inside the guest: build one storage, start the app on it three times, do what a
 person does, and print what was seen as one line of JSON.

 Run as `node guest-main.ts <storage name>`.

 @packageDocumentation
 */

import {
  existsSync,
  readFileSync,
  readdirSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { dirname, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  type App,
  startApp,
} from './app-session.ts';
import { writeLibrary, } from './library.ts';
import {
  newestSweepHasEnded,
  SWEEP_STARTED,
} from './newest-sweep-has-ended.ts';
import { run, } from './shell.ts';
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

/**
 Where the library is generated once.
 */
const LIBRARY = '/var/tmp/library';

/**
 Folders of short tracks and tracks in each: 2000 tracks to walk and measure.
 */
const SHAPE = { folders: 40, tracksPerFolder: 50, } as const;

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
const ROW = { x: 900, first: 90, second: 162, } as const;

/**
 A line of the list shown with at least one row.
 */
const LIST_SHOWN = /the library screen was projected.*rows=[1-9]/;

/**
 A line of the window answering a moved focus.
 */
const FOCUS_MOVED = /"reason":"focus"/;

/**
 A line of one track measured.
 */
const MEASURED = /measured; upsert queued/;

/**
 What a wait overlapped: the main thread's storage calls added up, and the longest calls of every thread.
 */
function waitedOn(calls: readonly Call[], from: number, to: number,): { mainThreadMs: number; mainThreadCalls: number; longest: string[]; } {
  /**
   Start and end as times of day, which the trace uses.
   */
  const [start, end,] = [from % 86_400_000, to % 86_400_000,];
  /**
   Calls that ran during the wait.
   */
  const during = calls.filter(function overlaps(call,): boolean {
    return call.atMs < end && call.atMs + call.tookMs > start;
  },);
  /**
   Those of the thread that draws the window and takes the keys.
   */
  const onMain = during.filter(function isMain(call,): boolean {
    return call.thread === 'main';
  },);
  return {
    mainThreadMs: Math.round(onMain.reduce(function add(sum, call,): number {
      return sum + call.tookMs;
    }, 0,),),
    mainThreadCalls: onMain.length,
    longest: during.toSorted(function longestFirst(a, b,): number {
      return b.tookMs - a.tookMs;
    },)
      .slice(0, 5,)
      .map(function describe(call,): string {
        return `${call.thread} ${call.name} ${call.path} ${call.tookMs.toFixed(0,)} ms`;
      },),
  };
}

/**
 Every `fsync` of one start, counted by the file it forced to the disk.
 */
function forcedFiles(calls: readonly Call[],): Record<string, number> {
  /**
   Count by thread and path, with the device's long identifier cut out.
   */
  const counts: Record<string, number> = {};
  for (const call of calls) {
    if (call.name !== 'fsync' && call.name !== 'fdatasync')
      continue;
    /**
     Thread and file.
     */
    const key = `${call.thread} ${call.path.replace(/-[0-9a-f]{16}-\d+[.\d]*/, '-<device>',)}`;
    counts[key] = (counts[key] ?? 0) + 1;
  }
  return counts;
}

/**
 Clicks a row and gives the time until sound was recorded.
 */
async function clickToSound(app: App, y: number,): Promise<{ from: number; heardMs: number; }> {
  /**
   When the click was given.
   */
  const from = Date.now();
  await app.send(`click ${String(ROW.x,)} ${String(y,)} left`,);
  while (Date.now() - from < ANSWER_BOUND_MS) {
    /**
     First sound since the click.
     */
    const heard = app.soundSince(from,);
    if (heard !== 0)
      return { from, heardMs: heard - from, };
    // oxlint-disable-next-line eslint/no-await-in-loop -- polling the recording
    await pause(10,);
  }
  return { from, heardMs: -1, };
}

/**
 Waits until the app has nothing left to measure, and gives the wait in milliseconds, or -1 when it did not end in time.
 */
async function msUntilMeasuringEnds(app: App,): Promise<number> {
  /**
   Start of the wait.
   */
  const from = Date.now();
  while (Date.now() - from < SWEEP_BOUND_MS) {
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
async function probeKey(app: App,): Promise<{ from: number; tookMs: number; }> {
  /**
   Lines before the key.
   */
  const after = app.log().length - 1;
  /**
   When the key was given.
   */
  const from = Date.now();
  await app.send('key tab tap',);
  return { from, tookMs: await app.waitFor(FOCUS_MOVED, after, ANSWER_BOUND_MS,), };
}

/**
 What the app counted as underruns in its log.
 */
function underrunLines(app: App,): string[] {
  return app.log().filter(function counts(line,): boolean {
    return /underrun|short_callbacks=[1-9]/i.test(line,);
  },);
}

/**
 One start of the app with its trace kept.
 */
async function start(mounted: Mounted, name: string,): Promise<{ app: App; listMs: number; trace: string; }> {
  /**
   Where this start's trace goes.
   */
  const trace = `/var/tmp/trace-${name}`;
  /**
   The running app.
   */
  const app = await startApp({ music: mounted.music, home: mounted.home, tracePath: trace, },);
  /**
   Time until rows stand in the window.
   */
  const waited = await app.waitFor(LIST_SHOWN, 0, LIST_BOUND_MS,);
  return { app, listMs: waited === -1 ? -1 : Date.now() - app.startedAt, trace, };
}

/**
 The calls and counts of one start.
 */
function countsOf(trace: string, mounted: Mounted,): { calls: Call[]; totals: ReturnType<typeof totalsByThread>; twice: number; } {
  /**
   Calls on the storage.
   */
  const calls = storageCalls({ trace: readFileSync(trace, 'utf8',), roots: [mounted.music, mounted.home,], },);
  return { calls, totals: totalsByThread(calls,), twice: bytesReadTwice(calls,), };
}

/**
 Bytes the loopback has sent, which for a network folder is what was fetched.
 */
function loopbackBytes(): number {
  return Number(readFileSync('/sys/class/net/lo/statistics/tx_bytes', 'utf8',),);
}

/**
 How often a music file was opened.
 */
function musicOpens(calls: readonly Call[],): number {
  return calls.filter(function opensMusic(call,): boolean {
    return call.name === 'openat' && call.path.endsWith('.wav',);
  },).length;
}

/**
 Where the music is changed from: a network folder's server, else the folder itself.
 */
function elsewhere(mounted: Mounted,): string {
  return existsSync('/var/tmp/mp-server/music',) && mounted.music.startsWith('/mnt/n',)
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
  if (!existsSync(LIBRARY,))
    writeLibrary(LIBRARY, SHAPE.folders, SHAPE.tracksPerFolder,);
  /**
   The storage with the library on it.
   */
  const mounted = await mountStorage(storage, LIBRARY, `${dirname(fileURLToPath(import.meta.url,),)}/block-server.ts`,);
  mounted.dropCaches();
  /**
   Loopback bytes before the first start.
   */
  const bytesBefore = loopbackBytes();

  // First start, cold, without levels: playing and using the window while the library is measured.
  const first = await start(mounted, `${name}-first`,);
  // A person needs about a second to aim; a click given as the rows are laid out was seen to be lost.
  await pause(1000,);
  /**
   The click on the first row.
   */
  const click = await clickToSound(first.app, ROW.first,);
  /**
   Key probes while measuring.
   */
  const keys: { from: number; tookMs: number; }[] = [];
  /**
   What the sound server had connected while the first track should have been playing.
   */
  const links: string[] = [];
  /**
   What is done at which probe, as a person would.
   */
  const actions: Record<number, () => Promise<void> | void> = {
    3: function readLinks(): void {
      links.push(...run('pw-link', ['--links',],).split('\n',),);
    },
    4: async function saveSettings(): Promise<void> {
      await first.app.send('key ctrl press',);
      await first.app.send('key shift press',);
      await first.app.send('key 1 tap',);
      await first.app.send('key shift release',);
      await first.app.send('key ctrl release',);
    },
    8: async function changeTrack(): Promise<void> {
      await first.app.send(`click ${String(ROW.x,)} ${String(ROW.second,)} left`,);
    },
    12: function changeFiles(): void {
      writeFileSync(`${elsewhere(mounted,)}/set 000/added.wav`, readFileSync(`${LIBRARY}/set 000/000.wav`,),);
      run('mv', [`${elsewhere(mounted,)}/set 001/000.wav`, `${elsewhere(mounted,)}/set 001/renamed.wav`,],);
    },
    18: function stopAnswering(): void {
      mounted.hang(HANG_MS,);
    },
  };
  for (const at of Array.from({ length: KEY_PROBES, }, function index(_unused, probe,): number {
    return probe;
  },)) {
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
  const gaps = first.app.gaps(click.from + Math.max(click.heardMs, 0,), busyEnd,);
  /**
   How long measuring still took after the busy stretch, or -1 when it did not end in time.
   */
  const sweptMs = await msUntilMeasuringEnds(first.app,);
  /**
   Tracks measured by the end of the wait.
   */
  const measuredLines = first.app.log().filter(function one(line,): boolean {
    return MEASURED.test(line,);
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
  const quit = await first.app.quit();
  /**
   Calls of the first start.
   */
  const firstCounts = countsOf(first.trace, mounted,);
  /**
   Loopback bytes of the first start.
   */
  const firstBytes = loopbackBytes() - bytesBefore;

  // Second start, cold, after a restart: are the levels there, and a click without measuring running.
  mounted.dropCaches();
  const second = await start(mounted, `${name}-second`,);
  await pause(name === 'sleeping-disk' ? SLEEP_AFTER_MS + 2000 : 3000,);
  mounted.dropCaches();
  /**
   Click with whatever measuring is left.
   */
  const quietClick = await clickToSound(second.app, ROW.first,);
  await pause(3000,);
  /**
   Tracks measured again after the restart.
   */
  const remeasured = second.app.log().filter(function one(line,): boolean {
    return MEASURED.test(line,);
  },).length;
  /**
   Whether the second start was still measuring.
   */
  const secondSweeping = second.app.log().some(function began(line,): boolean {
    return line.includes(SWEEP_STARTED,);
  },) && !newestSweepHasEnded(second.app.log(),);
  /**
   Quit of the second start.
   */
  const secondQuit = await second.app.quit();
  /**
   Calls of the second start.
   */
  const secondCounts = countsOf(second.trace, mounted,);

  // Third start, warm.
  const third = await start(mounted, `${name}-third`,);
  await pause(2000,);
  // A network storage stops answering, and the person quits over it; a drive in the computer goes on.
  mounted.hang(HANG_MS,);
  /**
   Quit while the drive is silent.
   */
  const quitOverSilentDrive = await third.app.quit();
  await pause(HANG_MS,);

  /**
   The facts file the app keeps in the music folder.
   */
  const hidden = `${mounted.music}/.monochromatic-music-player`;
  /**
   Sizes of what is in it.
   */
  const facts = existsSync(hidden,)
    ? readdirSync(hidden,).map(function size(entry,): string {
      return `${entry} ${String(statSync(`${hidden}/${entry}`,).size,)} bytes`;
    },)
    : [];
  /**
   Block requests, for a block storage.
   */
  const block = storage.family === 'block' ? JSON.parse(readFileSync('/run/mp/disk/stats.json', 'utf8',),) as unknown : null;
  mounted.unmount();

  return {
    storage: name,
    coldListMs: first.listMs,
    secondColdListMs: second.listMs,
    warmListMs: third.listMs,
    clickToSoundWhileMeasuringMs: click.heardMs,
    clickToSoundAfterRestartMs: quietClick.heardMs,
    secondStartStillMeasuring: secondSweeping,
    recordingWhileMeasuring: first.app.recorded(click.from, busyEnd,),
    soundLinks: links,
    gaps: gaps.map(function relative([at, length,],): string {
      return `${String(length,)} ms at +${String(at - click.from,)} ms`;
    },),
    underrunLines: underruns.slice(0, 5,),
    underrunLineCount: underruns.length,
    keyMaxMs: Math.max(...keys.map(function took(key,): number {
      return key.tookMs;
    },),),
    keyMedianMs: keys.map(function took(key,): number {
      return key.tookMs;
    },).toSorted(function up(a, b,): number {
      return a - b;
    },)[20],
    keysUnanswered: keys.filter(function lost(key,): boolean {
      return key.tookMs === -1;
    },).length,
    sweepEndedMs: sweptMs === -1 ? -1 : busyEnd + sweptMs - first.app.startedAt,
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
    waitedOnForClick: waitedOn(firstCounts.calls, click.from, click.from + Math.max(click.heardMs, 0,),),
    waitedOnForList: waitedOn(firstCounts.calls, first.app.startedAt, first.app.startedAt + first.listMs,),
    slowKeys: keys.filter(function slow(key,): boolean {
      return key.tookMs >= SLOW_MS;
    },).slice(0, 4,).map(function explain(key,): object {
      return { atMs: key.from - first.app.startedAt, tookMs: key.tookMs,
        calls: waitedOn(firstCounts.calls, key.from, key.from + key.tookMs,), };
    },),
  };
}

/**
 What was seen, or why the storage could not be tried.
 */
const result = await main(process.argv[2] ?? '',);
writeFileSync(`/var/tmp/result-${process.argv[2] ?? ''}.json`, JSON.stringify(result,),);
process.stdout.write(`${JSON.stringify(result,)}\n`,);
process.exit(0,);
