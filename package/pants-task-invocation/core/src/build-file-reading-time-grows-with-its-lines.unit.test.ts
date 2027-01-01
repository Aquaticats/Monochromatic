/**
 Time to read the target declarations of one committed BUILD file grows with its lines, not with its square.

 The reader walks every character of a BUILD file and keeps the tokens it reads. The push checks and workflow step
 programs hand it committed BUILD files whose length this package does not choose. Each timing runs a file at two sizes
 in turns on this thread's processor time and checks the ratio of the two, never an absolute time. Work in proportion to
 the lines measures near 2 and work in proportion to their square near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import { targetKindInBuildText, } from './index.ts';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The repository's usual bound: a doubling measures near 2, while
 work in proportion to the square measures near 4.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Lines in the smaller BUILD file, each one target declaration with a name argument.
 */
const BUILD_LINE_COUNT = 20_000;

/**
 One line of the BUILD file, a target declaration the reader must tokenize and record.
 */
const BUILD_LINE = 'files(name="sources", sources=[])\n';

//endregion Bound

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'reads the target declarations of a long BUILD file in time that grows with its lines',
      fn: async () => {
        /**
         Files already made, by line count.
         */
        const made = new Map<number, string>();
        /**
         Timings of the two sizes.
         */
        const {
          base,
          doubled,
          ratio,
        } = expectLinearTimeGrowth({
          grow: (lineCount,) => {
            /**
             File of this size, made on the first round that asks.
             */
            const existing = made.get(lineCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made file for this size.
             */
            const created = BUILD_LINE.repeat(lineCount,);
            made.set(
              lineCount,
              created,
            );
            return created;
          },
          run: (text,) => targetKindInBuildText({
            text,
            targetName: 'later',
          },),
          size: BUILD_LINE_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        console.log(
          `BUILD file reading: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
            String(doubled.size,)
          } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
        );
      },
    },),
  ],
},);
