/**
 Time to map an iterable grows with its items, not with its square.

 The engine pulls each item once, runs its mapper under the concurrency bound
 and collects its result by position, so each timing runs one shape at two
 sizes in turns on this thread's processor time and checks the ratio of the
 two, never an absolute time. Work in proportion to the input measures near 2
 and work in proportion to its square near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  pMap,
  pMapStop,
} from '../dist/final/neutral/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Measured in this
 run on the rented machine, see the report beside the branch.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Items the mapper may run at once in the waiting-task shape, so later items
 wait for an earlier task to finish.
 */
const CONCURRENCY = 4;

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
 Items already made, by size, so building the collection lands on no timed
 call.

 @param make - Builds the items for a size

 @returns Producer returning one cached item list per size
 */
function cachedItems(make: (size: number,) => readonly number[],): (size: number,) => readonly number[] {
  /**
   Item lists made so far, by size.
   */
  const made = new Map<number, readonly number[]>();
  return function itemsOfSize(size: number,): readonly number[] {
    /**
     Items of this size already made.
     */
    const existing = made.get(size,);
    if (existing !== undefined)
      return existing;
    /**
     Newly made items for this size.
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
  name: pMap.name,
  concurrency: 1,
  children: [
    it({
      name: 'maps very many items in time that grows with their number',
      fn: async () => {
        /**
         Items, by size.
         */
        const itemsOfSize = cachedItems(function itemsAtSize(count: number,) {
          return Array.from(
            { length: count, },
            function itemAt(_unused, index,) {
              return index;
            },
          );
        },);
        /**
         Timings of the two sizes. Every item is pulled, awaited, mapped and
         stored at its position.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: itemsOfSize,
          run: (items,) =>
            pMap({
              iterable: items,
              mapper: function identity(value: number,): number {
                return value;
              },
              options: { concurrency: CONCURRENCY, },
            },),
          size: 10_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'many items',
          measurement,
        },);
      },
    },),

    it({
      name: 'stops at the first item after many tasks wait in time that grows with the items',
      fn: async () => {
        /**
         Items, by size.
         */
        const itemsOfSize = cachedItems(function itemsAtSize(count: number,) {
          return Array.from(
            { length: count, },
            function itemAt(_unused, index,) {
              return index;
            },
          );
        },);
        /**
         Timings of the two sizes. A mapper that stops at the first item leaves
         the tasks already pulled waiting for their slot or already running;
         settling must not walk them again for every finished task.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: itemsOfSize,
          run: (items,) =>
            pMap({
              iterable: items,
              mapper: function stop(value: number,): number | typeof pMapStop {
                return value === 0 ? pMapStop : value;
              },
              options: { concurrency: CONCURRENCY, },
            },),
          size: 10_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'stop with waiting tasks',
          measurement,
        },);
      },
    },),
  ],
},);
