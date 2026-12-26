/**
 Time to read the recorded findings grows with the lines of the matches log,
 not with its square.

 A start of the watcher reads the whole matches log before it watches anything,
 so that no finding the log already holds is recorded again, and the number of
 lines in it is not chosen by the watcher. Each timing compares one log at two
 sizes in turns on this thread's processor time and checks the ratio of the
 two, never an absolute time. Work in proportion to the lines measures near 2
 and work in proportion to their square near 4.

 @module
 */

import {
  writeFileSync,
} from 'node:fs';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  usingTempDirectorySync,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  readJsonLines,
} from './state-files.ts';

//region Bound

/**
 Time ratio per doubling that separates the two growths.

 Five runs of this file on 2026-12-25 on a rented Google Cloud
 n2-standard-4 (4 vCPUs, 16 GiB, Node 26.15.1) measured 1.79 to 2.36.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Disposable folder holding the matches logs of both sizes.
 */
using fixture = usingTempDirectorySync({ prefix: 'hardware-error-watch-log-growth-', },);

/**
 One finding line as `matches.jsonl` holds it, copied from the shape the
 recorder appends.
 */
const FINDING_LINE = `${JSON.stringify({
  verdict: 'observed',
  kind: 'fatal-signal',
  at: '2026-11-29T22:46:36.560015Z',
  message: 'Process 3761929 (strace) of user 100999 terminated abnormally with signal 6/ABRT, processing...',
  reason: 'systemd-coredump recorded a process ending on a fatal signal',
  source: 'journal',
  screen: 'counted',
  screenWhy: 'the record names signal 6/ABRT, which no hardware exception delivers',
},)}\n`;

/**
 Writes one matches log of the requested size.

 @param count - Finding lines in the log

 @param folder - Folder holding this log

 @returns Path of the written log
 */
function logWithLines({
  count,
  folder,
}: {
  readonly count: number;
  readonly folder: string;
},): string {
  /**
   Path of the log this size is written to.
   */
  const path = join(
    folder,
    `matches-${String(count,)}.jsonl`,
  );
  writeFileSync(
    path,
    FINDING_LINE.repeat(count,),
  );
  return path;
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param measurement - Timings of the two sizes
 */
function printMeasurement(measurement: TwoSizeMeasurement,): void {
  console.log(
    `matches log: size ${String(measurement.base.size,)} lines best ${
      measurement.base.bestMs.toFixed(1,)
    } ms, size ${String(measurement.doubled.size,)} lines best ${
      measurement.doubled.bestMs.toFixed(1,)
    } ms, ratio ${measurement.ratio.toFixed(2,)}`,
  );
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'reads a matches log in time that grows with its finding lines',
      fn: async () => {
        /**
         Logs already written, by size, so that writing one lands on no timed
         call.
         */
        const made = new Map<number, Readonly<{
          path: string;
          lines: number;
        }>>();
        /**
         Timings of the two sizes. Every line is parsed and kept once; a
         lookup that scanned the findings already read for each new line would
         take the square of the lines.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: function logOfSize(wanted: number,) {
            /**
             Log of that size, written on the first round that asks.
             */
            const existing = made.get(wanted,);
            if (existing !== undefined)
              return existing;
            /**
             Newly written log for that size.
             */
            const created = {
              path: logWithLines({
                count: wanted,
                folder: fixture.path,
              },),
              lines: wanted,
            };
            made.set(
              wanted,
              created,
            );
            return created;
          },
          run: async function readLog({
            path,
            lines,
          }: Readonly<{
            path: string;
            lines: number;
          }>,) {
            /**
             Findings the log held.
             */
            const findings = await readJsonLines<unknown>({
              path,
              onUnreadable: function unreadable() {},
              onTornLine: function torn() {},
            },);
            expect(findings,).toHaveLength(lines,);
          },
          size: 5_000,
          repeats: 15,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement(measurement,);
      },
    },),
  ],
},);
