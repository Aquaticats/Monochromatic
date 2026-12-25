/**
 Time to fill and evict a key-value store grows with its entries, not with its
 square.

 Both store variants track LRU order, so every write to a full cache drops its
 oldest entry. Each timing fills one store at two cache sizes in turns on this
 thread's processor time and checks the ratio of the two, never an absolute
 time. Work in proportion to the calls measures near 2 and work in proportion
 to their square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  createStore,
  createSyncStore,
  type Store,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; three GitHub runs on 2026-12-25 measured 1.95 to 2.08
 for the synchronous store and 1.95 to 2.06 for the asynchronous store.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Calls made for each cache entry, so the cache fills and then evicts for every
 call after the first pass.
 */
const CALLS_PER_ENTRY = 2;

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
 Keys of one size, made once so their creation does not land on a timed call.

 @param entries - Cache capacity the keys fill and then overflow

 @returns Distinct keys, twice the cache capacity
 */
function keysOfSize(entries: number,): readonly string[] {
  return Array.from(
    { length: entries * CALLS_PER_ENTRY, },
    function keyAt(_unused, index,) {
      return `key-${String(index,)}`;
    },
  );
}

await describe({
  name: createSyncStore.name,
  concurrency: 1,
  children: [
    it({
      name: 'fills and evicts a full synchronous cache in time that grows with its entries',
      fn: async () => {
        // Twice as many distinct writes as the cache holds: the first half
        // fills it and every write of the second half evicts the least
        // recently used entry. Looking through the tracked keys for the oldest
        // one on each write would take the square of the entries.
        await settleDefaultLogger();
        /**
         Keys by size, made once.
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
            const keys = keysBySize.get(entries,) ?? keysOfSize(entries,);
            keysBySize.set(
              entries,
              keys,
            );
            return {
              store: createSyncStore({
                storeId: 'sync-eviction-growth',
                eviction: [{
                  policy: 'lru',
                  maxSize: entries,
                },],
              },),
              keys,
              entries,
            };
          },
          run: ({
            store,
            keys,
            entries,
          },) => {
            for (const key of keys)
              store.set(
                key,
                1,
              );
            expect(store.size,).toBe(entries,);
            // Drop the entries this round made, so a collection during the
            // larger round does not scan the kept round before it.
            store.clear();
          },
          size: 20_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'sync fill and evict',
          measurement,
        },);
      },
    },),
  ],
},);

await describe({
  name: createStore.name,
  concurrency: 1,
  children: [
    it({
      name: 'fills and evicts a full asynchronous cache in time that grows with its entries',
      fn: async () => {
        // The asynchronous twin writes every entry through awaited backend
        // calls: the same full cache that evicts on every later write.
        await settleDefaultLogger();
        /**
         Keys by size, made once.
         */
        const keysBySize = new Map<number, readonly string[]>();
        /**
         Timings of the two sizes.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: async (entries,) => {
            /**
             Keys of this size, made on the first round that asks.
             */
            const keys = keysBySize.get(entries,) ?? keysOfSize(entries,);
            keysBySize.set(
              entries,
              keys,
            );
            /**
             In-memory backend the store writes to.
             */
            const backend = new Map<string, string>();
            /**
             Store at this size; creating one is setup, not the work being
             timed.
             */
            const store: Store = await createStore({
              storeId: 'async-eviction-growth',
              backends: [backend,],
              eviction: [{
                policy: 'lru',
                maxSize: entries,
              },],
            },);
            return {
              store,
              backend,
              keys,
              entries,
            };
          },
          run: async ({
            store,
            backend,
            keys,
            entries,
          },) => {
            // Each write settles before the next, so the awaited backend
            // path is timed one call at a time.
            await keys.reduce(
              async function setAfterPrevious(previous, key,) {
                await previous;
                await store.set(
                  key,
                  1,
                );
              },
              Promise.resolve(),
            );
            expect(backend.size,).toBe(entries,);
            // Drop the entries this round made, so a collection during the
            // larger round does not scan the kept round before it.
            await store.clear();
          },
          size: 5_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'async fill and evict',
          measurement,
        },);
      },
    },),
  ],
},);
