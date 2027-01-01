/**
 Time to read the Rust library's answer grows with the lines of its reason, not with their square.

 The library's answer carries a machine-written reason as free text that may hold line breaks, whose length this
 package does not choose. Each timing reads one answer at two sizes in turns on this thread's processor time and
 checks the ratio of the two, never an absolute time. Work in proportion to the lines measures near 2 and work in
 proportion to their square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import { resolutionFrom, } from '../dist/final/node/testing.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is one and a half times the highest ratio measured
 on unchanged code, rounded up to a half: five Google Cloud runs on 2026-12-25 on an n4-standard-2 (2 vCPUs, 8 GiB)
 measured 2.50 to 3.24.
 */
const MAX_GROWTH_PER_DOUBLING = 5;

/**
 Lines of reason the smaller timed answer carries.
 */
const REASON_LINE_COUNT = 400_000;

/**
 Mechanism the fixture answer names, one this package knows.
 */
const FIXTURE_SOURCE = 'f-fsid';

/**
 Identity the fixture answer carries, in the shape the library accepts.
 */
const FIXTURE_VALUE = 'f-fsid_12';

//endregion Bound

/**
 One line of the fixture reason, with its number so no two lines are equal.

 @param lineNumber - Position of the line in the reason

 @returns Reason line
 */
function reasonLineOf(lineNumber: number,): string {
  return `the volume mounts at /mnt/store-${String(lineNumber,)}`;
}

/**
 Builds an answer carrying one reason line per position.

 @param lineCount - Lines of reason to write

 @returns Answer text and the last line it holds
 */
function answerOfLines({ lineCount, }: { readonly lineCount: number; },): {
  readonly answer: string;
  readonly lastLine: string;
} {
  /**
   Lines of the reason.
   */
  const lines: string[] = [];
  for (let lineNumber = 0; lineNumber < lineCount; lineNumber += 1) {
    lines.push(reasonLineOf(lineNumber,),);
  }
  return {
    answer: [
      'runtime',
      FIXTURE_SOURCE,
      FIXTURE_VALUE,
      ...lines,
    ].join('\n',),
    lastLine: reasonLineOf(lineCount - 1,),
  };
}

/**
 Prints what the shape measured, so a passing run shows how far the ratio stands from the bound.

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `answer reason lines: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: resolutionFrom.name,
  concurrency: 1,
  children: [
    it({
      name: 'reads an answer with many reason lines in time that grows with its lines',
      fn: async () => {
        /**
         Answers already made, by line count.
         */
        const made = new Map<number, {
          readonly answer: string;
          readonly lastLine: string;
        }>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (lineCount,) => {
            /**
             Answer of this size, made on the first round that asks.
             */
            const existing = made.get(lineCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made answer for this size.
             */
            const created = answerOfLines({ lineCount, },);
            made.set(
              lineCount,
              created,
            );
            return created;
          },
          run: ({
            answer,
            lastLine,
          },) => {
            /**
             Resolution read from the answer.
             */
            const resolution = resolutionFrom(answer,);
            expect(resolution.value,).toBe(FIXTURE_VALUE,);
            expect(resolution.stable,).toBe(false,);
            expect(resolution.source,).toBe(FIXTURE_SOURCE,);
            expect(resolution.reason?.endsWith(lastLine,),).toBe(true,);
          },
          size: REASON_LINE_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({ measurement, },);
      },
    },),
  ],
},);
