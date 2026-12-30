/**
 Tests that a race clears its timer with the clock that set it.

 They replace `clearTimeout` for the whole process while a race runs. Tests of one file run at the same time, so these stand
 in a file of their own and in one test.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  settleWithin,
  withTimeout,
} from '../dist/final/neutral/index.mjs';

/**
 Longer than any run of this file, so that the promise always wins the race.
 */
const LONG_MS = 60_000;

await describe({
  name: 'a race whose clock is replaced while it runs',
  children: [
    it({
      name: 'clears its timer with the clock that set it',
      fn: async function clearsWithTheOwnClock() {
        /**
         Clear function of the real clock, put back after each race.
         */
        const ownClear = globalThis.clearTimeout;
        /**
         Each race over a promise, and what it gives when the promise wins.
         */
        const races = [
          {
            start: function startWithTimeout(promise: Promise<string>,) {
              return withTimeout({
                promise,
                ms: LONG_MS,
                label: 'clock replaced',
              },);
            },
            expected: 'done',
          },
          {
            start: function startSettleWithin(promise: Promise<string>,) {
              return settleWithin({
                promise,
                ms: LONG_MS,
              },);
            },
            expected: 'settled',
          },
        ];
        for (const contest of races) {
          /**
           Promise that wins once the clock is replaced.
           */
          const {
            promise,
            resolve,
          } = Promise.withResolvers<string>();
          /**
           The race, whose timer the real clock has set.
           */
          const race = contest.start(promise,);
          globalThis.clearTimeout = function refuseTimerOfAnotherClock(): never {
            throw new Error('this timer was set by another clock',);
          };
          /**
           Puts the real clock back, whatever the race gives.
           */
          using _realClock = {
            [Symbol.dispose](): void {
              globalThis.clearTimeout = ownClear;
            },
          };
          resolve('done',);
          // oxlint-disable-next-line eslint/no-await-in-loop -- both races replace the one clock of this process, so they run one after the other.
          expect(await race,).toBe(contest.expected,);
        }
      },
    },),
  ],
},);
