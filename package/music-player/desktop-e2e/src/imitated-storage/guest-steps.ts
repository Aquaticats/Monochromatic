/**
 The single things a run inside the guest does with the app: start it, click a row, press a key, and count what a start
 did.

 @packageDocumentation
 */

import { readFileSync, } from 'node:fs';
import { setTimeout as pause, } from 'node:timers/promises';

import {
  countsUnderrun,
  showsListWithRows,
  showsMovedFocus,
} from './app-log-lines.ts';
import {
  type App,
  startApp,
} from './app-session.ts';
import type { Mounted, } from './mounted.ts';
import { newestSweepHasEnded, } from './newest-sweep-has-ended.ts';
import { pathExists, } from './whether-path-exists.ts';
import {
  bytesReadTwice,
  type Call,
  storageCalls,
  totalsByThread,
} from './trace.ts';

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
 Where the library is generated once.
 */
export const LIBRARY = '/var/tmp/library';

/**
 A network folder stops answering for this long.
 */
export const HANG_MS = 12_000;

/**
 The rows of the first folder's tracks in a 1200 by 800 window.
 */
export const ROW = {
  x: 900,
  first: 90,
  second: 162,
} as const;

/**
 Time between two looks at the recording for the first sound.
 */
const SOUND_POLL_MS = 10;

/**
 One key given to the window: when, and how long it stayed unanswered, or -1.
 */
export type ProbedKey = {
  readonly from: number;
  readonly tookMs: number;
};

/**
 Clicks a row and gives the time until sound was recorded.

 @returns when the click was given, and how long until sound, or -1

 @example
 ```ts
 await clickToSound({ app, y: ROW.first, },);
 ```
 */
export async function clickToSound(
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
    await pause(SOUND_POLL_MS,);
  }
  return {
    from,
    heardMs: -1,
  };
}

/**
 Waits until the app has nothing left to measure, and gives the wait in milliseconds, or -1 when it did not end in time.

 @param app - the running app

 @returns the wait in milliseconds, or -1

 @example
 ```ts
 await msUntilMeasuringEnds(app,);
 ```
 */
export async function msUntilMeasuringEnds(app: App,): Promise<number> {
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

 @param app - the running app

 @returns when the key was given and how long it stayed unanswered

 @example
 ```ts
 await probeKey(app,);
 ```
 */
export async function probeKey(app: App,): Promise<ProbedKey> {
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

 @param app - the running app

 @returns the log lines that count an underrun

 @example
 ```ts
 underrunLines(app,);
 ```
 */
export function underrunLines(app: App,): string[] {
  return app.log()
    .filter(function counts(line,): boolean {
      return countsUnderrun(line,);
    },);
}

/**
 One start of the app with its trace kept.

 @returns the running app, the time until its list showed or -1, and where its trace goes

 @example
 ```ts
 await start({ mounted, name: 'control-first', },);
 ```
 */
export async function start(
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

 @returns the calls, their totals, and the bytes read twice

 @example
 ```ts
 countsOf({ trace: '/var/tmp/trace', mounted, },);
 ```
 */
export function countsOf(
  {
    trace,
    mounted,
  }: {
    readonly trace: string;
    readonly mounted: Mounted
  },
): {
  calls: Call[];
  totals: ReturnType<typeof totalsByThread>;
  twice: number
} {
  /**
   Calls on the storage.
   */
  const calls = storageCalls({
    // oxlint-disable-next-line no-restricted-syntax/no-sync -- the loopback's bytes are counted right after; see doc/synchronous-calls-in-the-imitated-storage-bench.md
    trace: readFileSync(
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

 @returns the bytes sent so far

 @example
 ```ts
 loopbackBytes();
 ```
 */
export function loopbackBytes(): number {
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- a counter that keeps running is read at once; see doc/synchronous-calls-in-the-imitated-storage-bench.md
  return Number(readFileSync(
    '/sys/class/net/lo/statistics/tx_bytes',
    'utf8',
  ),);
}

/**
 Where the music is changed from: a network folder's server, else the folder itself.

 @param mounted - storage with the library on it

 @returns the folder to change the music in

 @example
 ```ts
 await elsewhere(mounted,);
 ```
 */
export async function elsewhere(mounted: Mounted,): Promise<string> {
  return await pathExists('/var/tmp/mp-server/music',)
    && mounted.music
      .startsWith('/mnt/n',)
    ? '/var/tmp/mp-server/music'
    : mounted.music;
}
