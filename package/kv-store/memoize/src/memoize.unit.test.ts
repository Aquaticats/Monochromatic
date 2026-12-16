// The built memoize artifact imports @monochromatic-dev/kv-store-core's built entry,
// whose ABSENT symbol must be the same instance the test store returns.
import {
  ABSENT,
  createSyncStore,
} from '@monochromatic-dev/kv-store-core';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { memoize, } from '../dist/final/node/index.mjs';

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
 Return the cache key a call newly stored in a backend map.
 
 @param backend - backend map holding the store's entries
 
 @param call - memoized call expected to add one entry
 
 @returns the newly added key
 */
function keyAddedBy(
  backend: ReadonlyMap<string, string>,
  call: () => unknown,
): string {
  const before = new Set(backend.keys(),);
  call();
  const [key,] = [...backend.keys(),]
    .filter(function isNew(candidate,) {
      return !before.has(candidate,);
    },);
  if (key === undefined)
    throw new Error('expected the call to add one stored cache key',);
  return key;
}

await describe({
  name: memoize.name,
  children: [
    it({
      name: 'returns computed value on first call',
      fn: async () => {
        function double(x: number,): number {
          return x * 2;
        }
        const memoized = memoize({ fn: double, keyFn: String, },);
        expect(memoized({ args: [5,], salt: 'v1', },),).toBe(10,);
      },
    },),

    it({
      name: 'returns cached value on subsequent calls with same args and salt',
      fn: async () => {
        const calls: number[] = [];
        function double(x: number,): number {
          calls.push(x,);
          return x * 2;
        }
        const memoized = memoize({ fn: double, keyFn: String, },);

        expect(memoized({ args: [5,], salt: 'v1', },),).toBe(10,);
        expect(memoized({ args: [5,], salt: 'v1', },),).toBe(10,);
        expect(calls.length,).toBe(1,);
      },
    },),

    it({
      name: 'computes separately for different args',
      fn: async () => {
        const calls: number[] = [];
        function double(x: number,): number {
          calls.push(x,);
          return x * 2;
        }
        const memoized = memoize({ fn: double, keyFn: String, },);

        expect(memoized({ args: [5,], salt: 'v1', },),).toBe(10,);
        expect(memoized({ args: [6,], salt: 'v1', },),).toBe(12,);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'different salt produces different cache entries',
      fn: async () => {
        const calls: number[] = [];
        function double(x: number,): number {
          calls.push(x,);
          return x * 2;
        }
        const memoized = memoize({ fn: double, keyFn: String, },);

        memoized({ args: [5,], salt: 'v1', },);
        memoized({ args: [5,], salt: 'v2', },);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'composite keyFn over a multi-field argument',
      fn: async () => {
        const calls: number[] = [];
        function add({
          a,
          b,
        }: Readonly<{ a: number; b: number; }>,): number {
          calls.push(a + b,);
          return a + b;
        }
        function keyOf({
          a,
          b,
        }: Readonly<{ a: number; b: number; }>,): string {
          return `${String(a,)}:${String(b,)}`;
        }
        const memoized = memoize({ fn: add, keyFn: keyOf, },);

        expect(memoized({ args: [{ a: 1, b: 2, },], salt: 'v1', },),).toBe(3,);
        expect(memoized({ args: [{ a: 1, b: 2, },], salt: 'v1', },),).toBe(3,);
        expect(memoized({ args: [{ a: 2, b: 1, },], salt: 'v1', },),).toBe(3,);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'size reflects cache size',
      fn: async () => {
        function identity(x: number,): number {
          return x;
        }
        const memoized = memoize({ fn: identity, keyFn: String, },);

        expect(memoized.size,).toBe(0,);
        memoized({ args: [1,], salt: 'v1', },);
        expect(memoized.size,).toBe(1,);
        memoized({ args: [2,], salt: 'v1', },);
        expect(memoized.size,).toBe(2,);
        memoized({ args: [1,], salt: 'v1', },);
        expect(memoized.size,).toBe(2,);
      },
    },),

    it({
      name: 'clear empties the cache',
      fn: async () => {
        function identity(x: number,): number {
          return x;
        }
        const memoized = memoize({ fn: identity, keyFn: String, },);

        memoized({ args: [1,], salt: 'v1', },);
        memoized({ args: [2,], salt: 'v1', },);
        expect(memoized.size,).toBe(2,);
        memoized.clear();
        expect(memoized.size,).toBe(0,);
      },
    },),

    it({
      name: 'delete removes a specific entry',
      fn: async () => {
        const backend = new Map<string, string>();
        const store = createSyncStore({ storeId: 'memoize-delete-test', backends: [backend,], },);
        function identity(x: number,): number {
          return x;
        }
        const memoized = memoize({ fn: identity, keyFn: String, store, },);

        const keyForOne = keyAddedBy(backend, function callOne() {
          memoized({ args: [1,], salt: 'v1', },);
        },);
        const keyForTwo = keyAddedBy(backend, function callTwo() {
          memoized({ args: [2,], salt: 'v1', },);
        },);
        expect(memoized.size,).toBe(2,);
        memoized.delete(keyForOne,);
        expect(memoized.size,).toBe(1,);
        expect(memoized.store.get(keyForOne,),).toBe(ABSENT,);
        expect(memoized.store.get(keyForTwo,),).toBeDefined();
      },
    },),

    it({
      name: 'store provides access to the underlying SyncStore',
      fn: async () => {
        const backend = new Map<string, string>();
        const store = createSyncStore({ storeId: 'memoize-store-access', backends: [backend,], },);
        function triple(x: number,): number {
          return x * 3;
        }
        const memoized = memoize({ fn: triple, keyFn: String, store, },);

        memoized({ args: [7,], salt: 's', },);
        const storedKey = onlyStoredKey(backend,);
        expect(memoized.store.get<number>(storedKey,),).toBe(21,);
      },
    },),

    it({
      name: 'LRU eviction removes oldest entry at capacity',
      fn: async () => {
        const backend = new Map<string, string>();
        const store = createSyncStore({
          storeId: 'memoize-lru-test',
          backends: [backend,],
          eviction: [{ policy: 'lru', maxSize: 3, },],
        },);
        function identity(x: number,): number {
          return x;
        }
        const memoized = memoize({ fn: identity, keyFn: String, store, },);

        const keyForOne = keyAddedBy(backend, function callOne() {
          memoized({ args: [1,], salt: 'v1', },);
        },);
        keyAddedBy(backend, function callTwo() {
          memoized({ args: [2,], salt: 'v1', },);
        },);
        keyAddedBy(backend, function callThree() {
          memoized({ args: [3,], salt: 'v1', },);
        },);
        expect(memoized.size,).toBe(3,);

        const keyForFour = keyAddedBy(backend, function callFour() {
          memoized({ args: [4,], salt: 'v1', },);
        },);
        expect(memoized.size,).toBe(3,);
        expect(memoized.store.get(keyForOne,),).toBe(ABSENT,);
        expect(memoized.store.get(keyForFour,),).toBeDefined();
      },
    },),

    it({
      name: 'LRU access refreshes entry position',
      fn: async () => {
        const backend = new Map<string, string>();
        const store = createSyncStore({
          storeId: 'memoize-lru-refresh-test',
          backends: [backend,],
          eviction: [{ policy: 'lru', maxSize: 3, },],
        },);
        function identity(x: number,): number {
          return x;
        }
        const memoized = memoize({ fn: identity, keyFn: String, store, },);

        const keyForOne = keyAddedBy(backend, function callOne() {
          memoized({ args: [1,], salt: 'v1', },);
        },);
        const keyForTwo = keyAddedBy(backend, function callTwo() {
          memoized({ args: [2,], salt: 'v1', },);
        },);
        keyAddedBy(backend, function callThree() {
          memoized({ args: [3,], salt: 'v1', },);
        },);

        // Access 1 to refresh its position before adding a fourth entry.
        memoized({ args: [1,], salt: 'v1', },);

        // Adding 4 should evict 2 (oldest after refresh), not 1.
        keyAddedBy(backend, function callFour() {
          memoized({ args: [4,], salt: 'v1', },);
        },);
        expect(memoized.store.get(keyForOne,),).toBeDefined();
        expect(memoized.store.get(keyForTwo,),).toBe(ABSENT,);
      },
    },),

    it({
      name: 'same args with different salt are cached independently',
      fn: async () => {
        const calls: number[] = [];
        function identity(x: number,): number {
          calls.push(x,);
          return x;
        }
        const memoized = memoize({ fn: identity, keyFn: String, },);

        memoized({ args: [1,], salt: 'a', },);
        memoized({ args: [1,], salt: 'a', },);
        memoized({ args: [1,], salt: 'b', },);
        memoized({ args: [1,], salt: 'b', },);
        expect(calls.length,).toBe(2,);
      },
    },),

    it({
      name: 'custom store is used when provided',
      fn: async () => {
        const backend = new Map<string, string>();
        const customStore = createSyncStore({ storeId: 'memoize-custom', backends: [backend,], },);
        function double(x: number,): number {
          return x * 2;
        }
        const memoized = memoize({ fn: double, keyFn: String, store: customStore, },);

        memoized({ args: [5,], salt: 'v1', },);
        const storedKey = onlyStoredKey(backend,);
        expect(customStore.get<number>(storedKey,),).toBe(10,);
        expect(memoized.store,).toBe(customStore,);
      },
    },),

    it({
      name: 'keeps distinct argKey and salt pairs apart when a colon sits in either part',
      fn: async () => {
        const calls: string[] = [];
        function label(key: string,): string {
          calls.push(key,);
          return `computed-${key}`;
        }
        const memoized = memoize({ fn: label, keyFn: String, },);

        expect(memoized({ args: ['user:1',], salt: 'v2', },),).toBe('computed-user:1',);
        expect(memoized({ args: ['user',], salt: '1:v2', },),).toBe('computed-user',);
        expect(calls,).toEqual(['user:1', 'user',],);
      },
    },),

    it({
      name: 'keeps delimiter, newline and escape pairs apart',
      fn: async () => {
        const calls: string[] = [];
        function label(key: string,): string {
          calls.push(key,);
          return `computed-${key}`;
        }
        const memoized = memoize({ fn: label, keyFn: String, },);
        /** Pairs whose parts could collide if the join or its escaping were ambiguous. */
        const pairs = [
          { argKey: 'a:b', salt: 'c', },
          { argKey: 'a', salt: 'b:c', },
          { argKey: 'a%3Ab', salt: 'c', },
          { argKey: 'a\nb', salt: 'c', },
          { argKey: 'a', salt: 'b\nc', },
          { argKey: '', salt: 'a:b', },
        ];

        for (const { argKey, salt, } of pairs)
          expect(memoized({ args: [argKey,], salt, },),).toBe(`computed-${argKey}`,);
        expect(calls.length,).toBe(pairs.length,);
      },
    },),

    it({
      name: 'sees an entry stored under the former colon-joined key as missing',
      fn: async () => {
        const store = createSyncStore({ storeId: 'memoize-legacy-key-sync', },);
        /** Former full key for the pair that collided with the second call below. */
        const legacyKey = 'user:1:v2';
        store.set(legacyKey, 'stale-legacy-value',);
        const calls: string[] = [];
        function label(key: string,): string {
          calls.push(key,);
          return `fresh-${key}`;
        }
        const memoized = memoize({ fn: label, keyFn: String, store, },);

        expect(memoized({ args: ['user',], salt: '1:v2', },),).toBe('fresh-user',);
        expect(memoized({ args: ['user:1',], salt: 'v2', },),).toBe('fresh-user:1',);
        expect(calls,).toEqual(['user', 'user:1',],);
      },
    },),

    it({
      name: 'does not read another pair from a stored former key that looks length-prefixed',
      fn: async () => {
        const store = createSyncStore({ storeId: 'memoize-legacy-shape-sync', },);
        /** Former key for argKey `1` and salt `ab`, which a colon length prefix would reuse for `a` and `b`. */
        const legacyKey = '1:ab';
        store.set(legacyKey, 'stale-legacy-value',);
        const calls: string[] = [];
        function label(key: string,): string {
          calls.push(key,);
          return `fresh-${key}`;
        }
        const memoized = memoize({ fn: label, keyFn: String, store, },);

        expect(memoized({ args: ['a',], salt: 'b', },),).toBe('fresh-a',);
        expect(calls,).toEqual(['a',],);
      },
    },),

    it({
      name: 'undefined return value is cached and recomputes once',
      fn: async () => {
        const calls: number[] = [];
        function returnsUndefined(x: number,): undefined {
          calls.push(x,);
        }
        const memoized = memoize({ fn: returnsUndefined, keyFn: String, },);

        expect(memoized({ args: [1,], salt: 'v1', },),).toBeUndefined();
        expect(memoized({ args: [1,], salt: 'v1', },),).toBeUndefined();
        expect(calls.length,).toBe(1,);
      },
    },),
  ],
},);
