/**
 Time to match inputs grows with their number and with the length of one
 input, not with its square.

 Matching folds and scans every input and walks the pattern's literal parts
 over it, so each timing runs one shape at two sizes in turns on this thread's
 processor time and checks the ratio of the two, never an absolute time. Work
 in proportion to the input measures near 2 and work in proportion to its
 square near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  isMatch,
  matcher,
} from '../dist/final/neutral/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Runs on 2026-12-25
 on Beam and Google Cloud measured many inputs at 1.86 to 2.51, the guarded
 fold text at 1.85 to 2.67, and many patterns at 1.89 to 2.20.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Inputs

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

/**
 Inputs already made, by size, so building the collection lands on no timed
 call.

 @param make - Builds the input for a size

 @returns Producer returning one cached input per size
 */
function cachedBySize<Input>(make: (size: number,) => Input,): (size: number,) => Input {
  /**
   Inputs made so far, by size.
   */
  const made = new Map<number, Input>();
  return function inputOfSize(size: number,): Input {
    /**
     Input of this size already made.
     */
    const existing = made.get(size,);
    if (existing !== undefined)
      return existing;
    /**
     Newly made input for this size.
     */
    const created = make(size,);
    made.set(
      size,
      created,
    );
    return created;
  };
}

//endregion Inputs

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'filters many inputs in time that grows with their number',
      fn: async () => {
        /**
         Inputs, by size.
         */
        const inputs = cachedBySize(function inputsAtSize(count: number,): readonly string[] {
          return Array.from(
            { length: count, },
            function inputAt(_unused, index,) {
              return `item${String(index,)}`;
            },
          );
        },);
        /**
         Timings of the two sizes. Every input is normalized, folded and
         tested against each compiled pattern.
         */
        const measurement = expectLinearTimeGrowth({
          grow: inputs,
          run: (values,) =>
            matcher({
              inputs: values,
              patterns: [
                'item*',
                '!item7*',
              ],
            },),
          size: 60_000,
          repeats: 15,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'many inputs',
          measurement,
        },);
      },
    },),

    it({
      name: 'searches one long text in time that grows with its length',
      fn: async () => {
        /**
         Texts, by size: one repeated dotless i holds no needle and takes the
         guarded per-character fold path, so the search walks the whole text.
         */
        const texts = cachedBySize(function textAtSize(length: number,): string {
          return 'ı'.repeat(length,);
        },);
        /**
         Timings of the two sizes. Folding rebuilds the text character by
         character and the wildcard search scans it again for the missing
         middle literal.
         */
        const measurement = expectLinearTimeGrowth({
          grow: texts,
          run: (text,) =>
            isMatch({
              inputs: text,
              patterns: '*needle*',
            },),
          size: 80_000,
          repeats: 15,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'one long text',
          measurement,
        },);
      },
    },),

    it({
      name: 'compiles many patterns in time that grows with their number',
      fn: async () => {
        /**
         Patterns, by size, each one unique so none comes from the cache.
         */
        const patterns = cachedBySize(function patternsAtSize(count: number,): readonly string[] {
          return Array.from(
            { length: count, },
            function patternAt(_unused, index,) {
              return `p${String(index,)}*`;
            },
          );
        },);
        /**
         Timings of the two sizes. Each pattern is split and folded on a cache
         miss, whose bounded cache evicts its oldest entry.
         */
        const measurement = expectLinearTimeGrowth({
          grow: patterns,
          run: (values,) =>
            matcher({
              inputs: 'p1-tail',
              patterns: values,
            },),
          size: 20_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'many patterns',
          measurement,
        },);
      },
    },),
  ],
},);
