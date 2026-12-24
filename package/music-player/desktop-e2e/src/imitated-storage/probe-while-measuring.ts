/**
 The keys probed while the library is measured, and what a person does between them.

 @packageDocumentation
 */

import {
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { setTimeout as pause, } from 'node:timers/promises';

import type { App, } from './app-session.ts';
import {
  HANG_MS,
  LIBRARY,
  probeKey,
  type ProbedKey,
  ROW,
} from './guest-steps.ts';
import type { Mounted, } from './mounted.ts';
import { runHoldingEventLoop, } from './shell.ts';

/**
 How many keys are probed while the library is measured.
 */
const KEY_PROBES = 40;

/**
 Time between one answered key and the next.
 */
const BETWEEN_KEYS_MS = 350;

/**
 Probes the keys one by one and does what a person would do before some of them.

 @param app - the running app

 @param mounted - storage the app runs on

 @param changedIn - folder in which the music is changed from elsewhere

 @returns the probes, and the sound server's links

 @example
 ```ts
 await probeWhileMeasuring({ app, mounted, changedIn: mounted.music, },);
 ```
 */
export async function probeWhileMeasuring(
  {
    app,
    mounted,
    changedIn,
  }: {
    readonly app: App;
    readonly mounted: Mounted;
    readonly changedIn: string
  },
): Promise<{
  keys: ProbedKey[];
  links: string[]
}> {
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
      await app
        .send('key ctrl press',);
      await app
        .send('key shift press',);
      await app
        .send('key 1 tap',);
      await app
        .send('key shift release',);
      await app
        .send('key ctrl release',);
    },
    8: async function changeTrack(): Promise<void> {
      await app
        .send(`click ${String(ROW.x,)} ${String(ROW.second,)} left`,);
    },
    12: function changeFiles(): void {
      /**
       The track that is added.
       */
      // oxlint-disable-next-line no-restricted-syntax/no-sync -- read while the recording runs; see doc/synchronous-calls-in-the-imitated-storage-bench.md
      const track = readFileSync(`${LIBRARY}/set 000/000.wav`,);
      // oxlint-disable-next-line no-restricted-syntax/no-sync -- written while the recording runs; see doc/synchronous-calls-in-the-imitated-storage-bench.md
      writeFileSync(
        `${changedIn}/set 000/added.wav`,
        track,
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
    keys.push(await probeKey(app,),);
    // oxlint-disable-next-line eslint/no-await-in-loop -- paced
    await pause(BETWEEN_KEYS_MS,);
  }
  return {
    keys,
    links,
  };
}
