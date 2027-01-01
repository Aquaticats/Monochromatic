/**
 How fast a post is, told by comparing: no test here holds a time against a number typed in.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { postNotification, } from '../dist/final/node/index.mjs';
import { startRecordingService, } from './recording-service-fixture.ts';
import { runPostingProgram, } from './run-posting-program-fixture.ts';
import { buildRustPrograms, } from './rust-programs-fixture.ts';

/**
 Why the tests are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the tests post on a private D-Bus bus, which is Linux';

/**
 The Rust programs, built once.
 */
const programs = process.platform === 'linux'
  ? await buildRustPrograms()
  : {
    recordingService: '',
    postOnce: '',
  };

/**
 Turns of each way, as many as the measurement the loaded library was chosen on
 (`doc/decision/plain-notify-send-is-deprecated-everywhere.md`).
 */
const ROUNDS = 40;

/**
 Delay of a service that answers late.
 */
const LATE_MILLISECONDS = 500;

/**
 Middle value of some times.

 @param times - at least one

 @returns the median, the upper one of two
 */
function median(times: readonly number[],): number {
  return times.toSorted((left, right,) => left - right)[Math.floor(times.length / 2,)] ?? Number.NaN;
}

await describe({
  name: `${postNotification.name} speed`,
  // One at a time, so that neither test is timed while the other runs.
  concurrency: 1,
  children: [
    it({
      name: 'posts through the loaded library in less time than starting a program for each notification',
      skip: LINUX_ONLY,
      fn: async () => {
        await using service = await startRecordingService({ program: programs.recordingService, },);
        /**
         A process that takes turns between the two ways.
         */
        const ran = await runPostingProgram({
          job: {
            step: 'take-turns-with-a-program',
            program: programs.postOnce,
            rounds: ROUNDS,
          },
          address: service.address,
        },);
        expect(ran.ending,).toBe('exit 0',);
        /**
         Middle time of each way.
         */
        const medians = {
          library: median(ran.report.libraryTimes ?? [],),
          program: median(ran.report.programTimes ?? [],),
        };
        console.info(
          `median of ${ROUNDS} turns: loaded library ${medians.library.toFixed(2,)} ms, `
            + `a program for each ${medians.program.toFixed(2,)} ms`,
        );
        expect(medians.library,).toBeLessThan(medians.program,);
        // Every turn of both ways arrived, and the one that loaded the library.
        expect(await service.calls(),).toHaveLength((2 * ROUNDS) + 1,);
      },
    },),
    it({
      name: 'keeps Node running while the service is slow, and adds less to the wait than the wait itself',
      skip: LINUX_ONLY,
      fn: async () => {
        await using service = await startRecordingService({
          program: programs.recordingService,
          args: [
            '--delay-milliseconds',
            String(LATE_MILLISECONDS,),
          ],
        },);
        /**
         A process that counts how long its event loop is held up.
         */
        const ran = await runPostingProgram({
          job: {
            step: 'post-while-timers-run',
            notification: {
              appName: 'speed test',
              title: 'late',
            },
          },
          address: service.address,
        },);
        expect(ran.ending,).toBe('exit 0',);
        /**
         How long the post took, and the longest the event loop stood still during it.
         */
        const {
          postMilliseconds = Number.NaN,
          longestHoldUpMilliseconds = Number.NaN,
        } = ran.report;
        console.info(
          `service answers after ${LATE_MILLISECONDS} ms: post took ${postMilliseconds.toFixed(1,)} ms, `
            + `longest hold-up ${longestHoldUpMilliseconds.toFixed(2,)} ms`,
        );
        expect(ran.report.outcomes?.map((outcome,) => outcome.shown),).toEqual([true,],);
        expect(postMilliseconds,).toBeGreaterThanOrEqual(LATE_MILLISECONDS,);
        expect(postMilliseconds,).toBeLessThan(2 * LATE_MILLISECONDS,);
        expect(longestHoldUpMilliseconds,).toBeLessThan(LATE_MILLISECONDS / 2,);
      },
    },),
  ],
},);
