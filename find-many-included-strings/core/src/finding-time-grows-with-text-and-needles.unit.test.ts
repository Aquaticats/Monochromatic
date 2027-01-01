/**
 Time to find which needles each of some texts includes grows with the needles
 and the texts together, not with one times the other.

 Both double from one size to the other, so asking about every pair measures
 near 4 and reading each side once near 2. The sizes are past the fixed amount
 of work that is asked one pair at a time.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import { includedInEach, } from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Six runs of this file
 on 2026-12-25, on a 30-thread host at load average 118, measured 1.97 to 2.54,
 and 3.79 with every pair asked one at a time.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Needles, and texts, of the smaller size.
 */
const COUNT = 4_000;

/**
 What every needle and text repeats after its number, so that all begin alike.
 */
const FILLER = ' of the same words in every one';

/**
 Needles that are in no text though every text holds their beginnings, the case
 in which a search reads to the end every time.

 @param count - Needles, and texts

 @returns Needles and texts
 */
function absentNeedles(count: number,): {
  readonly needles: readonly string[];
  readonly texts: readonly string[];
} {
  return {
    needles: Array.from(
      { length: count, },
      function needle(_unused, index,): string {
        return `piece${String(index,)}${FILLER} needle`;
      },
    ),
    texts: Array.from(
      { length: count, },
      function text(_unused, index,): string {
        return `piece${String(index,)}${FILLER} text`;
      },
    ),
  };
}

/**
 Cases already made, by size, so a round times the search and not the garbage of
 making its input.
 */
const made = new Map<number, ReturnType<typeof absentNeedles>>();

//endregion Fixtures

await describe({
  name: includedInEach.name,
  concurrency: 1,
  children: [
    it({
      name: 'searches many texts for many needles in time that grows with them, not with their product',
      fn: async () => {
        /**
         Timings of the two sizes.
         */
        const {
          base,
          doubled,
          ratio,
        } = expectLinearTimeGrowth({
          grow: function caseOfSize(count: number,): ReturnType<typeof absentNeedles> {
            /**
             Case of this size, made on the first round that asks.
             */
            const known = made.get(count,) ?? absentNeedles(count,);
            made.set(
              count,
              known,
            );
            return known;
          },
          run: includedInEach,
          size: COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        console.log(
          `many needles: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
            String(doubled.size,)
          } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
        );
      },
    },),
  ],
},);
