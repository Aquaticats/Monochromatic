/**
 Time to fill and evict a memoized cache grows with its entries, not with its
 square.

 A memoized function keeps its results in an LRU store, so every missed call
 writes an entry and a full cache drops its oldest one. Each timing drives one
 store at two cache sizes in turns on this thread's processor time and checks
 the ratio of the two, never an absolute time. Work in proportion to the calls
 measures near 2 and work in proportion to their square near 4.

 @module
 */

// The built memoize artifact imports @monochromatic-dev/kv-store-core's built entry,
// whose ABSENT symbol must be the same instance the test store returns.
import {
  createSyncStore,
} from '@monochromatic-dev/kv-store-core';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import { memoize, } from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; three GitHub runs on 2026-12-25 measured 1.98 to 2.09
 for this shape.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Calls made for each cache entry, so the cache fills and then evicts for every
 call after the first pass.
 */
const CALLS_PER_ENTRY = 2;

//endregion Bound

/**
 Settles the default logger's sink probes before timing, so the store's own
 work is measured rather than the logger's startup buffer. The bundled logger
 keeps records for undecided sinks and drops the oldest from an array of the
 cap size on each log call until every probe answers.

 @returns Nothing once a zero-delay timer has passed after a warmup call
 */
async function settleDefaultLogger(): Promise<void> {
  process.env.MONOCHROMATIC_LOG_FILE = 'off';
  /**
   Store whose creation starts the default logger's probes.
   */
  const warmup = createSyncStore({ storeId: 'logger-warmup', },);
  warmup.set(
    'warmup',
    1,
  );
  await new Promise<void>(function waitForProbes(resolve) {
    setTimeout(
      resolve,
      0,
    );
  },);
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

await describe({
  name: memoize.name,
  concurrency: 1,
  children: [
    it({
      name: 'fills and evicts a full cache in time that grows with its entries',
      fn: async () => {
        // Twice as many distinct calls as the cache can hold: the first half
        // fills it and every call of the second half evicts the least recently
        // used entry. Looking through the tracked keys for the oldest or
        // rebuilding the ordering for each write would take the square of the
        // entries.
        await settleDefaultLogger();
        /**
         Keys by size, made once so their creation does not land on a timed
         call.
         */
        const keysBySize = new Map<number, readonly string[]>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (entries,) => {
            /**
             Keys of this size, made on the first round that asks.
             */
            const keys = keysBySize.get(entries,)
              ?? Array.from(
                { length: entries * CALLS_PER_ENTRY, },
                function keyAt(_unused, index,) {
                  return `key-${String(index,)}`;
                },
              );
            keysBySize.set(
              entries,
              keys,
            );
            return {
              memoized: memoize({
                fn: (key: string,) => key.length,
                keyFn: (key: string,) => key,
                store: createSyncStore({
                  storeId: 'memoize-growth',
                  eviction: [{
                    policy: 'lru',
                    maxSize: entries,
                  },],
                },),
              }),
              keys,
              entries,
            };
          },
          run: ({
            memoized,
            keys,
            entries,
          },) => {
            for (const key of keys)
              memoized({
                args: [key,],
                salt: 'v1',
              },);
            expect(memoized.size,).toBe(entries,);
            // Drop the entries this round made, so a collection during the
            // larger round does not scan the kept round before it.
            memoized.clear();
          },
          size: 2_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'fill and evict',
          measurement,
        },);
      },
    },),
  ],
},);
