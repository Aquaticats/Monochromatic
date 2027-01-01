/**
 Time to map an iterable grows with its items, not with its square.

 The mapper starts one asynchronous call per item and joins their results, so
 each timing maps one iterable at two sizes in turns on this thread's
 processor time and checks the ratio of the two, never an absolute time. Work
 in proportion to the items measures near 2 and work in proportion to their
 square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import { mapIterableAsync, } from '../dist/final/neutral/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; three GitHub runs on 2026-12-25 measured 1.86 to 2.09
 for this shape.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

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

await describe({
  name: mapIterableAsync.name,
  concurrency: 1,
  children: [
    it({
      name: 'maps very many items in time that grows with their number',
      fn: async () => {
        // Many items mapped at once, as a user passing a collected list of
        // URLs does: every started promise is collected and joined once.
        /**
         Input items already made, by size, so their collection does not land
         on a timed call.
         */
        const made = new Map<number, readonly number[]>();
        /**
         Timings of the two sizes.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (items,) => {
            /**
             Items of this size, made on the first round that asks.
             */
            const input = made.get(items,)
              ?? Array.from(
                { length: items, },
                function itemAt(_unused, index,) {
                  return index;
                },
              );
            made.set(
              items,
              input,
            );
            return input;
          },
          run: async (items,) => {
            /**
             Mapped results, one per item and in input order.
             */
            const mapped = await mapIterableAsync({
              fn: async (item: number,) => item + 1,
              iterable: items,
            },);
            expect(mapped.length,).toBe(items.length,);
          },
          size: 80_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'many items',
          measurement,
        },);
      },
    },),
  ],
},);
