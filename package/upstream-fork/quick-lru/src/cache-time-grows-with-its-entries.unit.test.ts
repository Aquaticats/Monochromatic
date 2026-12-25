/**
 Time to fill and to read a full cache grows with its entries, not with its
 square.

 A full cache rolls its recent map into its old map and notifies the evictions
 of the map it drops, so each timing runs one shape at two sizes in turns on
 this thread's processor time and checks the ratio of the two, never an
 absolute time. Work in proportion to the input measures near 2 and work in
 proportion to its square near 4.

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

import {
  createQuickLru,
} from '../dist/final/neutral/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Runs on 2026-12-25
 on Beam and Google Cloud measured filling a full cache that evicts at 2.53
 to 2.67 and reading every key of a full cache at 2.13 to 2.75.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Entries set per slot of `maxSize`, so the cache fills and rolls over several
 times as it is filled and evicts items on every rollover after the first.
 */
const ENTRIES_PER_SLOT = 4;

//endregion Bound

//region Inputs

/**
 Entry keys numbered by position.

 @param count - Keys to make

 @returns Keys in insertion order
 */
function keysOfSize(count: number,): readonly string[] {
  return Array.from(
    { length: count, },
    function keyAt(_unused, index,) {
      return `key${String(index,)}`;
    },
  );
}

/**
 Fills one fresh cache with the keys, with a bound that makes it evict, and
 reports how many evictions it announced.

 @param keys - Keys to store

 @returns Evictions announced by the cache
 */
function fillCache(keys: readonly string[],): number {
  /**
   Eviction count collected from the cache's callback.
   */
  const evictions = { count: 0, };
  /**
   Cache that fills and evicts over these keys.
   */
  const cache = createQuickLru<string, number>({
    maxSize: Math.max(
      1,
      Math.floor(keys.length / ENTRIES_PER_SLOT,),
    ),
    onEviction: function recordEviction(): void {
      evictions.count += 1;
    },
  },);
  for (const key of keys)
    cache.set({
      key,
      value: 1,
    },);
  return evictions.count;
}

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

//endregion Inputs

await describe({
  name: createQuickLru.name,
  concurrency: 1,
  children: [
    it({
      name: 'fills a full cache that evicts in time that grows with its entries',
      fn: async () => {
        // The callback makes every rollover walk the old map it drops, so
        // keeping evicted items or walking a growing map here would take the
        // square of the entries.
        const evictions = fillCache(keysOfSize(ENTRIES_PER_SLOT * 4,),);
        expect(evictions,).toBeGreaterThan(0,);
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: keysOfSize,
          run: fillCache,
          size: 100_000,
          repeats: 15,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'fill a full cache',
          measurement,
        },);
      },
    },),

    it({
      name: 'reads every key of a full cache in time that grows with its entries',
      fn: async () => {
        /**
         Filled caches and their keys, by size.
         */
        const inputs = new Map<number, {
          readonly cache: ReturnType<typeof createQuickLru<string, number>>;
          readonly keys: readonly string[];
        }>();
        /**
         Producer of one filled cache per size, made on the first round that
         asks.
         */
        function inputOfSize(count: number,) {
          /**
           Input of this size already made.
           */
          const existing = inputs.get(count,);
          if (existing !== undefined)
            return existing;
          /**
           Keys of this size.
           */
          const keys = keysOfSize(count,);
          /**
           Cache holding every key, so each read promotes an old entry into the
           recent map and every read is a hit.
           */
          const cache = createQuickLru<string, number>({ maxSize: count, },);
          for (const key of keys)
            cache.set({
              key,
              value: 1,
            },);
          /**
           Input with its keys and prefilled cache.
           */
          const made = {
            cache,
            keys,
          };
          inputs.set(
            count,
            made,
          );
          return made;
        }
        /**
         Timings of the two sizes. Reading an old key deletes it from the old
         map and inserts it into the recent map, which rolls over once the
         recent map fills.
         */
        const measurement = expectLinearTimeGrowth({
          grow: inputOfSize,
          run: ({
            cache,
            keys,
          },) => {
            for (const key of keys)
              cache.get(key,);
          },
          size: 80_000,
          repeats: 15,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'read every key',
          measurement,
        },);
      },
    },),
  ],
},);
