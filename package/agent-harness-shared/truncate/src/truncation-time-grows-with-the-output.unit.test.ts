/**
 Time to truncate a tool's output grows with the output, not with its square.

 Every tool answer goes through this before a model sees it, so each timing
 runs one shape of output at two sizes in turns on this thread's processor time
 and checks the ratio of the two, never an absolute time. Work in proportion to
 the output measures near 2 and work in proportion to its square near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import { truncateHead, } from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 60 to 76, measured
 1.92 to 2.22. The same shape measured 3.85 and more when the code took the
 square of the input.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 One line of output as a program prints it.
 */
const LINE = 'a line of what a program printed';

//endregion Bound

/**
 Times one shape at two sizes, fails when the time grows faster than the
 input, and prints what was measured.

 @param shape - What the shape is, for the printed line

 @param grow - Input at a given size

 @param run - Work under test

 @param size - Size of the smaller input
 */
function expectGrowsWithInput<const Input,>({
  shape,
  grow,
  run,
  size,
}: {
  readonly shape: string;
  readonly grow: (size: number,) => Input;
  readonly run: (input: Input,) => unknown;
  readonly size: number;
},): void {
  /**
   Inputs already made, by size: making one anew for every round leaves its
   collection to land on a timed call.
   */
  const made = new Map<number, Input>();
  /**
   Timings of the two sizes.
   */
  const {
    base,
    doubled,
    ratio,
  } = expectLinearTimeGrowth({
    grow: (wanted,) => {
      /**
       Input of this size, made on the first round that asks.
       */
      const input = made.get(wanted,) ?? grow(wanted,);
      made.set(
        wanted,
        input,
      );
      return input;
    },
    run,
    size,
    maxRatio: MAX_GROWTH_PER_DOUBLING,
  },);
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: truncateHead.name,
  concurrency: 1,
  children: [
    it({
      name: 'keeps all but the last line in time that grows with the output',
      fn: async () => {
        // Ceilings above all but one line, so every step reads the whole output:
        // it is measured, split, walked and joined again. Adding each line to a
        // text built so far, or measuring that text again, would take the
        // square of the lines. The default ceilings stop the walk early and do
        // nothing else that this shape does not.
        expectGrowsWithInput({
          shape: 'every line kept',
          grow: (lines,) => ({
            content: `${LINE}\n`.repeat(lines,),
            maxLines: lines - 1,
          }),
          run: ({
            content,
            maxLines,
          },) =>
            truncateHead({
              content,
              options: {
                maxLines,
                maxBytes: content.length,
              },
            },),
          size: 100_000,
        },);
      },
    },),
  ],
},);
