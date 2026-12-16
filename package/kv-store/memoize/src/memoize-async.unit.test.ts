// The built memoize artifact imports @monochromatic-dev/kv-store-core's built entry,
// whose ABSENT symbol must be the same instance the test store returns.
import {
  ABSENT,
  createStore,
  type Store,
} from '@monochromatic-dev/kv-store-core';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { memoizeAsync, } from '../dist/final/node/index.mjs';

/**
 Return the one cache key stored in a backend map, so a test can address it without
 depending on the internal key format.
 
 @param backend - backend map holding the store's entries
 
 @returns the single stored key
 */
function onlyStoredKey(backend: ReadonlyMap<string, string>,): string {
  const [key,] = backend.keys();
  if (key === undefined)
    throw new Error('expected one stored cache key, found none',);
  return key;
}

/**
 Return the cache key an async call newly stored in a backend map.
 
 @param backend - backend map holding the store's entries
 
 @param call - memoized call expected to add one entry
 
 @returns the newly added key
 */
async function keyAddedBy(
  backend: ReadonlyMap<string, string>,
  call: () => Promise<unknown>,
): Promise<string> {
  const before = new Set(backend.keys(),);
  await call();
  const [key,] = [...backend.keys(),]
    .filter(function isNew(candidate,) {
      return !before.has(candidate,);
    },);
  if (key === undefined)
    throw new Error('expected the call to add one stored cache key',);
  return key;
}

await describe({
  name: memoizeAsync.name,
  children: [
    it({
      name: 'returns computed value on first call',
      fn: async () => {
        async function double(x: number,): Promise<number> {
          return x * 2;
        }
        const memoized = await memoizeAsync({ fn: double, keyFn: String, },);
        expect(await memoized({ args: [5,], salt: 'v1', },),).toBe(10,);
      },
    },),

    it({
      name: 'returns cached value on subsequent calls',
      fn: async () => {
        const calls: number[] = [];
        async function double(x: number,): Promise<number> {
          calls.push(x,);
          return x * 2;
        }
        const memoized = await memoizeAsync({ fn: double, keyFn: String, },);

        expect(await memoized({ args: [5,], salt: 'v1', },),).toBe(10,);
        expect(await memoized({ args: [5,], salt: 'v1', },),).toBe(10,);
        expect(calls.length,).toBe(1,);
      },
    },),

    it({
      name: 'deduplicates concurrent in-flight calls',
      fn: async () => {
        const calls: number[] = [];
        async function double(x: number,): Promise<number> {
          calls.push(x,);
          return x * 2;
        }
        const memoized = await memoizeAsync({ fn: double, keyFn: String, },);

        const [result1, result2,] = await Promise.all([
          memoized({ args: [5,], salt: 'v1', },),
          memoized({ args: [5,], salt: 'v1', },),
        ],);
        expect(result1,).toBe(10,);
        expect(result2,).toBe(10,);
        expect(calls.length,).toBe(1,);
      },
    },),

    it({
      name: 'rejection clears the inflight entry and recomputes on retry',
      fn: async () => {
        const calls: number[] = [];
        async function failFirst(x: number,): Promise<number> {
          calls.push(x,);
          if (calls.length
            === 1)
            throw new Error('first call fails',);
          return x * 2;
        }
        const memoized = await memoizeAsync({ fn: failFirst, keyFn: String, },);

        await expect(memoized({ args: [5,], salt: 'v1', },),).rejects.toThrow(
          'first call fails',
        );

        // The store was never populated (set is gated on fn resolving), and the
        // inflight entry was cleared on throw, so the retry recomputes.
        const result = await memoized({ args: [5,], salt: 'v1', },);
        expect(result,).toBe(10,);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'different salt recomputes for same args',
      fn: async () => {
        const calls: number[] = [];
        async function identity(x: number,): Promise<number> {
          calls.push(x,);
          return x;
        }
        const memoized = await memoizeAsync({ fn: identity, keyFn: String, },);

        expect(await memoized({ args: [1,], salt: 'a', },),).toBe(1,);
        expect(await memoized({ args: [1,], salt: 'a', },),).toBe(1,);
        expect(await memoized({ args: [1,], salt: 'b', },),).toBe(1,);
        expect(await memoized({ args: [1,], salt: 'b', },),).toBe(1,);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'clear empties the cache',
      fn: async () => {
        const calls: number[] = [];
        async function identity(x: number,): Promise<number> {
          calls.push(x,);
          return x;
        }
        const memoized = await memoizeAsync({ fn: identity, keyFn: String, },);

        await memoized({ args: [1,], salt: 'v1', },);
        await memoized.clear();

        await memoized({ args: [1,], salt: 'v1', },);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'delete removes a specific entry',
      fn: async () => {
        const backend = new Map<string, string>();
        const store = await createStore({ storeId: 'memoize-async-delete-test', backends: [backend,], },);
        const calls: number[] = [];
        async function identity(x: number,): Promise<number> {
          calls.push(x,);
          return x;
        }
        const memoized = await memoizeAsync({ fn: identity, keyFn: String, store, },);

        const keyForOne = await keyAddedBy(backend, async function callOne() {
          await memoized({ args: [1,], salt: 'v1', },);
        },);
        const keyForTwo = await keyAddedBy(backend, async function callTwo() {
          await memoized({ args: [2,], salt: 'v1', },);
        },);
        await memoized.delete(keyForOne,);

        await memoized({ args: [1,], salt: 'v1', },);
        await memoized({ args: [2,], salt: 'v1', },);
        expect(calls.length,).toBe(3,);
        expect(await store.get(keyForTwo,),).toBe(2,);
      },
    },),

    it({
      name: 'clear during an in-flight computation leaves the cache empty',
      fn: async () => {
        const backend = new Map<string, string>();
        const store = await createStore({ storeId: 'memoize-clear-inflight-test', backends: [backend,], },);
        const gate = Promise.withResolvers<number>();
        const started = Promise.withResolvers<void>();
        const calls: number[] = [];
        async function slowDoubler(x: number,): Promise<number> {
          calls.push(x,);
          started.resolve();
          return await gate.promise;
        }
        const memoized = await memoizeAsync({ fn: slowDoubler, keyFn: String, store, },);

        const pending = memoized({ args: [1,], salt: 'v1', },);
        await started.promise;
        await memoized.clear();
        gate.resolve(2,);

        expect(await pending,).toBe(2,);
        expect(backend.size,).toBe(0,);

        // The wiped key recomputes instead of being served from the repopulated cache.
        expect(await memoized({ args: [1,], salt: 'v1', },),).toBe(2,);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'delete during an in-flight computation leaves the deleted key absent',
      fn: async () => {
        const backend = new Map<string, string>();
        const store = await createStore({ storeId: 'memoize-delete-inflight-test', backends: [backend,], },);
        /** Probe memoizer that stores one entry so the test can learn the full cache key. */
        const probe = await memoizeAsync({
          fn: async function identity(x: number,): Promise<number> {
            return x;
          },
          keyFn: String,
          store,
        },);
        await probe({ args: [1,], salt: 'v1', },);
        /** Full cache key for argument 1 and salt v1. */
        const targetKey = onlyStoredKey(backend,);
        await store.delete(targetKey,);

        const gate = Promise.withResolvers<number>();
        const started = Promise.withResolvers<void>();
        const calls: number[] = [];
        async function slowDoubler(x: number,): Promise<number> {
          calls.push(x,);
          started.resolve();
          return await gate.promise;
        }
        const memoized = await memoizeAsync({ fn: slowDoubler, keyFn: String, store, },);

        const pending = memoized({ args: [1,], salt: 'v1', },);
        await started.promise;
        await memoized.delete(targetKey,);
        gate.resolve(2,);

        expect(await pending,).toBe(2,);
        expect(backend.size,).toBe(0,);

        // The deleted key recomputes instead of being served from the restored cache.
        expect(await memoized({ args: [1,], salt: 'v1', },),).toBe(2,);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'clear waits for a cache write already in progress before emptying the store',
      fn: async () => {
        const backend = new Map<string, string>();
        const base = await createStore({ storeId: 'memoize-clear-during-write', backends: [backend,], },);
        const writeGate = Promise.withResolvers<void>();
        const writeStarted = Promise.withResolvers<void>();
        const store: Store = {
          ...base,
          async set(key: string, value: unknown,): Promise<Store> {
            writeStarted.resolve();
            await writeGate.promise;
            return await base.set(key, value,);
          },
        };
        async function doubler(x: number,): Promise<number> {
          return x * 2;
        }
        const memoized = await memoizeAsync({ fn: doubler, keyFn: String, store, },);

        const pending = memoized({ args: [1,], salt: 'v1', },);
        await writeStarted.promise;
        const clearing = memoized.clear();
        writeGate.resolve();
        await clearing;

        expect(await pending,).toBe(2,);
        expect(backend.size,).toBe(0,);
      },
    },),

    it({
      name: 'clear leaves the deduplication entry of a later call in place',
      fn: async () => {
        const firstStart = Promise.withResolvers<void>();
        const secondStart = Promise.withResolvers<void>();
        const firstGate = Promise.withResolvers<number>();
        const secondGate = Promise.withResolvers<number>();
        const calls: number[] = [];
        async function firstTwoGatedDoublers(x: number,): Promise<number> {
          calls.push(x,);
          if (calls.length
            === 1) {
            firstStart.resolve();
            return await firstGate.promise;
          }
          if (calls.length
            === 2) {
            secondStart.resolve();
            return await secondGate.promise;
          }
          return x * 2;
        }
        const memoized = await memoizeAsync({ fn: firstTwoGatedDoublers, keyFn: String, },);

        const first = memoized({ args: [1,], salt: 'v1', },);
        await firstStart.promise;
        await memoized.clear();
        const second = memoized({ args: [1,], salt: 'v1', },);
        await secondStart.promise;

        // Settles after the wipe, so its cleanup runs while the second computation is registered.
        firstGate.resolve(2,);
        expect(await first,).toBe(2,);

        // Joins the second computation: a dropped deduplication entry would recompute and
        // answer 2 instead of the second computation's 4.
        secondGate.resolve(4,);
        expect(await memoized({ args: [1,], salt: 'v1', },),).toBe(4,);
        expect(await second,).toBe(4,);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'clear keeps wiping when a store write it waited for was rejected',
      fn: async () => {
        const backend = new Map<string, string>();
        const base = await createStore({ storeId: 'memoize-clear-during-rejected-write', backends: [backend,], },);
        await base.set('stale:v1', 99,);
        const writeGate = Promise.withResolvers<void>();
        const writeStarted = Promise.withResolvers<void>();
        const store: Store = {
          ...base,
          async set(): Promise<Store> {
            writeStarted.resolve();
            await writeGate.promise;
            throw new Error('cache write rejected',);
          },
        };
        async function doubler(x: number,): Promise<number> {
          return x * 2;
        }
        const memoized = await memoizeAsync({ fn: doubler, keyFn: String, store, },);

        const pending = memoized({ args: [1,], salt: 'v1', },);
        await writeStarted.promise;
        const clearing = memoized.clear();
        writeGate.resolve();

        await expect(pending,).rejects.toThrow('cache write rejected',);
        await clearing;
        expect(await base.get('stale:v1',),).toBe(ABSENT,);
        expect(backend.size,).toBe(0,);
      },
    },),

    it({
      name: 'delete waits for a cache write already in progress for that key',
      fn: async () => {
        const backend = new Map<string, string>();
        const base = await createStore({ storeId: 'memoize-delete-during-write', backends: [backend,], },);
        const writeGate = Promise.withResolvers<void>();
        const writeStarted = Promise.withResolvers<void>();
        /** Resolver carrying the full cache key the in-progress store write received. */
        const writtenKey = Promise.withResolvers<string>();
        const store: Store = {
          ...base,
          async set(key: string, value: unknown,): Promise<Store> {
            writtenKey.resolve(key,);
            writeStarted.resolve();
            await writeGate.promise;
            return await base.set(key, value,);
          },
        };
        async function doubler(x: number,): Promise<number> {
          return x * 2;
        }
        const memoized = await memoizeAsync({ fn: doubler, keyFn: String, store, },);

        const pending = memoized({ args: [1,], salt: 'v1', },);
        await writeStarted.promise;
        const deleting = memoized.delete(await writtenKey.promise,);
        writeGate.resolve();
        await deleting;

        expect(await pending,).toBe(2,);
        expect(backend.size,).toBe(0,);
      },
    },),

    it({
      name: 'store provides access to the underlying Store',
      fn: async () => {
        async function identity(x: number,): Promise<number> {
          return x;
        }
        const memoized = await memoizeAsync({ fn: identity, keyFn: String, },);

        expect(memoized.store,).toBeDefined();
        expect(memoized.store.storeId,).toBeDefined();
      },
    },),

    it({
      name: 'different args produce separate cache entries',
      fn: async () => {
        const calls: number[] = [];
        async function double(x: number,): Promise<number> {
          calls.push(x,);
          return x * 2;
        }
        const memoized = await memoizeAsync({ fn: double, keyFn: String, },);

        expect(await memoized({ args: [1,], salt: 'v1', },),).toBe(2,);
        expect(await memoized({ args: [2,], salt: 'v1', },),).toBe(4,);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'LRU eviction at capacity recomputes evicted entries',
      fn: async () => {
        const calls: number[] = [];
        async function identity(x: number,): Promise<number> {
          calls.push(x,);
          return x;
        }
        const store = await createStore({
          storeId: 'memoize-lru-async-test',
          eviction: [{ policy: 'lru', maxSize: 2, },],
        },);
        const memoized = await memoizeAsync({ fn: identity, keyFn: String, store, },);

        await memoized({ args: [1,], salt: 'v1', },);
        await memoized({ args: [2,], salt: 'v1', },);
        await memoized({ args: [3,], salt: 'v1', },);

        // Entry 1 was evicted when 3 pushed past maxSize 2, so re-fetching 1 recomputes.
        const before = calls.length;
        await memoized({ args: [1,], salt: 'v1', },);
        expect(calls.length
          - before,).toBe(1,);
      },
    },),

    it({
      name: 'keeps distinct argKey and salt pairs apart when a colon sits in either part',
      fn: async () => {
        const calls: string[] = [];
        async function label(key: string,): Promise<string> {
          calls.push(key,);
          return `computed-${key}`;
        }
        const memoized = await memoizeAsync({ fn: label, keyFn: String, },);

        expect(await memoized({ args: ['user:1',], salt: 'v2', },),).toBe('computed-user:1',);
        expect(await memoized({ args: ['user',], salt: '1:v2', },),).toBe('computed-user',);
        expect(calls,).toEqual(['user:1', 'user',],);
      },
    },),

    it({
      name: 'keeps delimiter, newline and escape pairs apart',
      fn: async () => {
        const calls: string[] = [];
        async function label(key: string,): Promise<string> {
          calls.push(key,);
          return `computed-${key}`;
        }
        const memoized = await memoizeAsync({ fn: label, keyFn: String, },);
        /** Pairs whose parts could collide if the join or its escaping were ambiguous. */
        const pairs = [
          { argKey: 'a:b', salt: 'c', },
          { argKey: 'a', salt: 'b:c', },
          { argKey: 'a%3Ab', salt: 'c', },
          { argKey: 'a\nb', salt: 'c', },
          { argKey: 'a', salt: 'b\nc', },
          { argKey: '', salt: 'a:b', },
        ];

        const results = await Promise.all(
          pairs.map(async function callPair({ argKey, salt, },) {
            return await memoized({ args: [argKey,], salt, },);
          },),
        );
        expect(results,).toEqual(pairs.map(function expected({ argKey, },) {
          return `computed-${argKey}`;
        },),);
        expect(calls.length,).toBe(pairs.length,);
      },
    },),

    it({
      name: 'sees an entry stored under the former colon-joined key as missing',
      fn: async () => {
        const store = await createStore({ storeId: 'memoize-legacy-key-async', },);
        /** Former full key for the pair that collided with the second call below. */
        const legacyKey = 'user:1:v2';
        await store.set(legacyKey, 'stale-legacy-value',);
        const calls: string[] = [];
        async function label(key: string,): Promise<string> {
          calls.push(key,);
          return `fresh-${key}`;
        }
        const memoized = await memoizeAsync({ fn: label, keyFn: String, store, },);

        expect(await memoized({ args: ['user',], salt: '1:v2', },),).toBe('fresh-user',);
        expect(await memoized({ args: ['user:1',], salt: 'v2', },),).toBe('fresh-user:1',);
        expect(calls,).toEqual(['user', 'user:1',],);
      },
    },),

    it({
      name: 'does not read another pair from a stored former key that looks length-prefixed',
      fn: async () => {
        const store = await createStore({ storeId: 'memoize-legacy-shape-async', },);
        /** Former key for argKey `1` and salt `ab`, which a colon length prefix would reuse for `a` and `b`. */
        const legacyKey = '1:ab';
        await store.set(legacyKey, 'stale-legacy-value',);
        const calls: string[] = [];
        async function label(key: string,): Promise<string> {
          calls.push(key,);
          return `fresh-${key}`;
        }
        const memoized = await memoizeAsync({ fn: label, keyFn: String, store, },);

        expect(await memoized({ args: ['a',], salt: 'b', },),).toBe('fresh-a',);
        expect(calls,).toEqual(['a',],);
      },
    },),

    it({
      name: 'undefined resolution is cached and recomputes once',
      fn: async () => {
        const calls: number[] = [];
        async function resolvesUndefined(x: number,): Promise<undefined> {
          calls.push(x,);
        }
        const memoized = await memoizeAsync({ fn: resolvesUndefined, keyFn: String, },);

        expect(await memoized({ args: [1,], salt: 'v1', },),).toBeUndefined();
        expect(await memoized({ args: [1,], salt: 'v1', },),).toBeUndefined();
        expect(calls.length,).toBe(1,);
      },
    },),
  ],
},);
