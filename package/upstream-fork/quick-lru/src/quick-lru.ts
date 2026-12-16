/**
 TypeScript fork of [`quick-lru`](https://github.com/sindresorhus/quick-lru) by
 Sindre Sorhus (MIT): a dual-cache Least Recently Used map with lazy `maxAge`
 expiry, eviction notifications, `resize`, and `evict`.
 
 Derived from `quick-lru` 8.0.0; see `LICENSES/MIT.txt` and this package's
 README for the full attribution. Cache semantics match upstream exactly,
 including its dual-cache size variance and coercion quirks. The API-shape
 deviations are: the cache is a factory-built object instead of a `Map`
 subclass instance, `set` takes a destructured options object instead of
 three positional parameters, and `forEach` takes one destructured options
 object, all lint-mandated; invalid configuration throws `InvalidMaxSizeError`
 or `InvalidMaxAgeError` instead of a bare `TypeError`.
 
 @example
 ```ts
 import { createQuickLru, } from '\@monochromatic-dev/upstream-fork-quick-lru';
 
 const lru = createQuickLru<string, string>({ maxSize: 1000, });
 lru.set({
   key: '🦄',
   value: '🌈',
 },);
 lru.get('🦄',); // => '🌈'
 ```
 
 @packageDocumentation
 */

import {
  hasExpiryStamp,
  type QuickLruItem,
  type QuickLruItemEntry,
} from './quick-lru-item.ts';
import {
  attachMembers,
  NODE_INSPECT_SYMBOL,
} from './quick-lru-members.ts';
import {
  createIteration,
} from './quick-lru-iteration.ts';
import {
  resolveQuickLruOptions,
  type QuickLruOptions,
  validateMaxSize,
} from './quick-lru-options.ts';
import {
  createUpserters,
} from './quick-lru-upsert.ts';
import {
  computeCacheSize,
} from './quick-lru-size.ts';
import {
  createBounders,
} from './quick-lru-bounds.ts';
import type {
  QuickLru,
  QuickLruForEachOptions,
  QuickLruSetOptions,
} from './quick-lru-types.ts';

//region Cache

/**
 Creates one dual-cache LRU map over upstream `quick-lru`'s constructor
 shape.
 
 The cache keeps between `maxSize` and `2 × maxSize` items because the
 dual-cache design avoids per-write deletes; `size` still reports at most
 `maxSize`, matching upstream.
 
 @param options - `maxSize` plus optional global `maxAge` and `onEviction`.
 
 @returns Cache object with upstream `quick-lru`'s full member surface.
 
 @throws InvalidMaxSizeError when `maxSize` is not a positive whole number
 or `Infinity`.
 
 @throws InvalidMaxAgeError when `maxAge` is a number not greater than
 zero.
 
 @throws TypeError when `options` is `null`, from the same property read
 upstream performs, matching upstream `quick-lru`.
 
 @example
 ```ts
 import { createQuickLru, } from '\@monochromatic-dev/upstream-fork-quick-lru';
 
 const lru = createQuickLru<string, number>({
   maxSize: 2,
   onEviction: function reportEvicted(key: string, value: number): void {
     console.log('evicted', key, value);
   },
 },);
 ```
 */
export function createQuickLru<Key, Value>(options: QuickLruOptions<Key, Value>,): QuickLru<Key, Value> {
  /**
   Validated bounds; resolving first keeps every later branch free of input
   shape checks.
   */
  const resolved = resolveQuickLruOptions(options,);
  /**
   Mutable cache state, read and written by the closures below. The two
   maps mirror upstream's `#cache` (recent) and `#oldCache` (older).
   */
  const state = {
    /**
     Recently used items, mirroring upstream `quick-lru`'s `#cache`.
     */
    cache: new Map<Key, QuickLruItem<Value>>(),
    /**
     Less recently used items, mirroring upstream `quick-lru`'s
     `#oldCache`.
     */
    oldCache: new Map<Key, QuickLruItem<Value>>(),
    /**
     Target maximum number of items, replaceable through `resize`.
     */
    maxSize: resolved.maxSize,
    /**
     Global lifetime bound in milliseconds.
     */
    maxAge: resolved.maxAge,
    /**
     Eviction callback as passed in, `undefined` when the input carried
     none, mirroring upstream `quick-lru`'s `#onEviction`.
     */
    onEviction: options.onEviction,
  };
  /**
   The cache object handed to callers. Every member is attached below with
   upstream's prototype descriptor flags, so the surface check in the fuzz
   sidecar can pin it against upstream `quick-lru`.
   */
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- `self` gains every QuickLru member through the members table and attachMembers call below before it is returned; the empty shell exists so closures can return the cache itself for chaining
  const self = {} as QuickLru<Key, Value>;

  //region Cache internals

  /**
   Notifies the eviction callback for each item leaving the cache, exactly
   as upstream `#emitEvictions` does: no notification and no iteration at
   all when the input carried no callable callback, and stale copies whose
   keys still sit in either map are filtered out before notifying.
   
   @param items - Leaving items as key and item pairs, map or snapshot.
   */
  function emitEvictions(items: Iterable<readonly [
    Key,
    QuickLruItem<Value>
  ]>,): void {
    /**
     Eviction callback, absent or non-callable exactly when upstream skips
     notification.
     */
    const notify = state.onEviction;
    if ((typeof notify) !== 'function')
      return;

    /**
     Items that truly left both maps; a stale duplicate whose key survives
     is not an eviction, and filtering before notifying keeps a callback's
     reads from changing the set halfway through.
     */
    const evictions: (readonly [
      Key,
      QuickLruItem<Value>
    ])[] = [];
    for (const [key, item] of items) {
      if ((!state.cache
        .has(key,)) && (!state.oldCache
          .has(key,)))
        evictions.push([
          key,
          item,
        ],);
    }
    for (const [key, item] of evictions)
      notify(
        key,
        item.value,
      );
  }

  /**
   Removes one item from both maps, mirroring upstream's `delete`.
   
   @param key - Key to remove.
   
   @returns Whether an item was removed.
   */
  function deleteEntry(key: Key,): boolean {
    /**
     Whether the recent map held the key.
     */
    const deleted = state.cache
      .delete(key,);

    return state.oldCache
      .delete(key,)
      || deleted;
  }

  /**
   Lazily expires one item, notifying and removing it when its expiry has
   passed, mirroring upstream's `#deleteIfExpired`.
   
   @param key - Key the item is stored under.
   
   @param item - Stored item to check.
   
   @returns Whether the item expired and was removed now.
   */
  function deleteIfExpired({
    key,
    item,
  }: QuickLruItemEntry<Key, Value>,): boolean {
    if (hasExpiryStamp(item) && (item.expiry <= Date.now())) {
      /**
       Whether this removal actually removed a stored item.
       */
      const deleted = deleteEntry(key,);
      /**
       Eviction callback, notified after removal so a callback that reads
       the cache does not see the expired item.
       */
      const notify = state.onEviction;
      if (deleted && ((typeof notify) === 'function'))
        notify(
          key,
          item.value,
        );

      return deleted;
    }

    return false;
  }

  /**
   Inserts one item into the recent map, rolling the maps over when the
   recent one fills, mirroring upstream's `#set`.
   
   @param key - Key to store the item under.
   
   @param item - Stored item to insert.
   */
  function insertRecentItem({
    key,
    item,
  }: QuickLruItemEntry<Key, Value>,): void {
    state.cache
      .set(
      key,
      item,
      );

    /**
     Recent map's own size before deciding whether this insert rolls over.
     */
    const recentSize = state.cache
      .size;
    if (recentSize < state.maxSize)
      return;

    /**
     Previous old map, whose items this rollover drops.
     */
    const { oldCache, } = state;
    state.oldCache = state.cache;
    state.cache = new Map<Key, QuickLruItem<Value>>();
    emitEvictions(oldCache,);
  }

  /**
   Moves one old item back into the recent map, marking it most recently
   used, mirroring upstream's `#moveToRecent`.
   
   @param key - Key the item is stored under.
   
   @param item - Stored item to promote.
   */
  function promoteItem({
    key,
    item,
  }: QuickLruItemEntry<Key, Value>,): void {
    state.oldCache
      .delete(key,);
    insertRecentItem({
      key,
      item,
    },);
  }

  //endregion Cache internals

  //region Iteration context

  /**
   Reads the current recent map for the iteration orderings.
   
   @returns The recent map as currently installed.
   */
  function readCache(): Map<Key, QuickLruItem<Value>> {
    return state.cache;
  }

  /**
   Reads the current old map for the iteration orderings.
   
   @returns The old map as currently installed.
   */
  function readOldCache(): Map<Key, QuickLruItem<Value>> {
    return state.oldCache;
  }

  /**
   The six dual-cache orderings, bound to this cache's live maps and
   lazy-expiry hook.
   */
  const iteration = createIteration({
    readCache,
    readOldCache,
    deleteIfExpired,
  },);

  //endregion Iteration context

  //region Cache members

  /**
   Stores one value under one key with an optional per-item lifetime,
   refreshing its expiry, mirroring upstream's `set`.
   
   @param key - Key to store the value under.
   
   @param value - Value to store.
   
   @param maxAge - Milliseconds this item may live; falls back to the
   cache's global bound when absent.
   
   @returns The cache itself, so calls chain.
   
   @example
   ```ts
   lru.set({
     key: 'a',
     value: 1,
     maxAge: 500,
   },);
   ```
   */
  function set({
    key,
    value,
    maxAge = state.maxAge,
  }: QuickLruSetOptions<Key, Value>,): QuickLru<Key, Value> {
    /**
     Absolute expiry timestamp, `undefined` for items that never expire,
     computed exactly as upstream computes it.
     */
    const expiry = (((typeof maxAge) === 'number') && (maxAge !== Number.POSITIVE_INFINITY))
      ? (Date.now() + maxAge)
      : undefined;
    /**
     Stored item matching upstream's `{value, expiry}` shape: the stamp is
     present only when the item expires.
     */
    const item = (expiry === undefined)
      ? {
        value,
      }
      : {
        value,
        expiry,
      };

    insertRecentItem({
      key,
      item,
    },);

    return self;
  }

  /**
   Reads one key's live item, promoting it from the old map and removing it
   when expired, mirroring upstream's `#getLiveItem`.
   
   @param key - Key to read.
   
   @returns Live item, or `undefined` when the key is absent or expired
   during this read.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors upstream quick-lru 8.0.0's live-item lookup, which answers undefined for a missing or expired key
  function findLiveItem(key: Key,): QuickLruItem<Value> | undefined {
    /**
     Item stored in the recent map, when present.
     */
    const recentItem = state.cache
      .get(key,);
    if (recentItem === undefined) {
      /**
       Item stored in the old map, when present.
       */
      const oldItem = state.oldCache
        .get(key,);
      if ((oldItem === undefined) || deleteIfExpired({
        key,
        item: oldItem,
      },))
        return undefined;
      promoteItem({
        key,
        item: oldItem,
      },);
      return oldItem;
    }

    if (deleteIfExpired({
      key,
      item: recentItem,
    },))
      return undefined;
    return recentItem;
  }

  /**
   Reads one value and marks it most recently used when it sat in the old
   map, mirroring upstream's `get`.
   
   @param key - Key to read.
   
   @returns Stored value, or `undefined` when the key is absent or expired
   during this read.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors upstream quick-lru 8.0.0's `get(key): ValueType | undefined` return; absence stays `undefined` so migrating callers and the fuzz differential oracle observe the upstream shape
  function get(key: Key,): Value | undefined {
    /**
     Live item for the key, promoted from the old map when it sat there.
     */
    const item = findLiveItem(key,);
    return item === undefined
      ? undefined
      : item.value;
  }

  /**
   Reads one value without marking it recently used, mirroring upstream's
   `peek`.
   
   @param key - Key to read.
   
   @returns Stored value, or `undefined` when the key is absent or expired
   during this read.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors upstream quick-lru 8.0.0's `peek(key): ValueType | undefined` return; absence stays `undefined` so migrating callers and the fuzz differential oracle observe the upstream shape
  function peek(key: Key,): Value | undefined {
    /**
     Item stored under the key in either map, recent map taking precedence
     exactly as upstream reads it.
     */
    const item = state.cache
      .get(key,)
      ?? state.oldCache
        .get(key,);
    if (item === undefined)
      return undefined;
    return deleteIfExpired({
      key,
      item,
    },)
      ? undefined
      : item.value;
  }

  /**
   Checks one key without marking it recently used, mirroring upstream's
   `has`.
   
   @param key - Key to check.
   
   @returns Whether a live item exists under the key.
   */
  function has(key: Key,): boolean {
    /**
     Item stored in the recent map, when present.
     */
    const recentItem = state.cache
      .get(key,);
    if (recentItem !== undefined)
      return !deleteIfExpired({
        key,
        item: recentItem,
      },);

    /**
     Item stored in the old map, when present.
     */
    const oldItem = state.oldCache
      .get(key,);
    if (oldItem !== undefined)
      return !deleteIfExpired({
        key,
        item: oldItem,
      },);

    return false;
  }

  /**
   Reads one item's remaining lifetime without lazily expiring it,
   mirroring upstream's `expiresIn`.
   
   @param key - Key to inspect.
   
   @returns Remaining milliseconds, `Number.POSITIVE_INFINITY` for items
   without expiry, or `undefined` when the key is absent.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors upstream quick-lru 8.0.0's `expiresIn(key): number | undefined` return; absence stays `undefined` so migrating callers and the fuzz differential oracle observe the upstream shape
  function expiresIn(key: Key,): number | undefined {
    /**
     Item stored under the key in either map, recent map taking precedence
     exactly as upstream reads it.
     */
    const item = state.cache
      .get(key,)
      ?? state.oldCache
        .get(key,);
    if (item !== undefined)
      return hasExpiryStamp(item)
        ? (item.expiry - Date.now())
        : Number.POSITIVE_INFINITY;

    return undefined;
  }

  /**
   Removes every item without eviction notifications, mirroring upstream's
   `clear`.
   */
  function clear(): void {
    state.cache
      .clear();
    state.oldCache
      .clear();
  }

  /**
   Runs one visitor per live entry oldest first, mirroring upstream's
   `forEach`.
   
   @param callback - Visitor run per live entry, oldest first.
   
   @param thisArgument - `this` value the visitor is called with; defaults
   to the cache itself, matching upstream.
   */
  function forEach({
    callback,
    thisArgument = self,
  }: QuickLruForEachOptions<Key, Value>,): void {
    for (const [key, value] of iteration.iterateEntriesAscending())
      callback.call(
        thisArgument,
        value,
        key,
        self,
      );
  }

  /**
   Reports the stored item count capped at the target maximum, mirroring
   upstream's `size` getter and its duplicate-key accounting.
   
   @returns Stored item count as upstream reports it.
   */
  function readSize(): number {
    return computeCacheSize({
      cache: state.cache,
      oldCache: state.oldCache,
      maxSize: state.maxSize,
    },);
  }

  /**
   Renders the cache like upstream's `toString`.
   
   @returns `QuickLRU(<size>/<maxSize>)`.
   */
  function toString(): string {
    return `QuickLRU(${readSize()}/${state.maxSize})`;
  }

  /**
   Handles `Node.js` custom inspection like upstream: the same text as
   `toString`.
   
   @returns `QuickLRU(<size>/<maxSize>)`.
   */
  function inspectCustom(): string {
    return toString();
  }

  /**
   Value-or-insert members over this cache's live lookup and store hook.
   */
  const upserters = createUpserters({
    findLiveItem,
    setItem: function setItem(item: QuickLruSetOptions<Key, Value>,): void {
      set(item,);
    },
  },);
  /**
   Bound-change and manual-eviction members over this cache's state.
   */
  const bounders = createBounders({
    readCache,
    writeCache: function writeCache(cache: Map<Key, QuickLruItem<Value>>,): void {
      state.cache = cache;
    },
    readOldCache,
    writeOldCache: function writeOldCache(oldCache: Map<Key, QuickLruItem<Value>>,): void {
      state.oldCache = oldCache;
    },
    writeMaxSize: function writeMaxSize(maxSize: number,): void {
      state.maxSize = maxSize;
    },
    iterateItemEntriesAscending: iteration.iterateItemEntriesAscending,
    emitEvictions,
    deleteEntry,
  },);

  //endregion Cache members

  //region Attachment

  /**
   Every member exactly as upstream's class body carries it: methods are
   writable-or-accessor entries and `attachMembers` pins `enumerable:
   false` to match upstream's class-prototype flags.
   */
  const members = {
    set,
    get,
    getOrInsert: function getOrInsert(
      key: Key,
      value: Value,
    ): Value {
      return upserters.getOrInsert({
        key,
        value,
      },);
    },
    getOrInsertComputed: function getOrInsertComputed(
      key: Key,
      computeValue: (key: Key,) => Value,
    ): Value {
      return upserters.getOrInsertComputed({
        key,
        computeValue,
      },);
    },
    has,
    peek,
    delete: deleteEntry,
    clear,
    expiresIn,
    resize: function resize(maxSize: number,): void {
      bounders.resize(maxSize,);
    },
    evict: function evict(count?: unknown,): void {
      bounders.evict(count,);
    },
    keys: iteration.iterateKeys,
    values: iteration.iterateValues,
    entries: iteration.iterateEntriesAscending,
    entriesAscending: iteration.iterateEntriesAscending,
    entriesDescending: iteration.iterateEntriesDescending,
    forEach,
    toString,
    [Symbol.iterator]: iteration.iterateEntries,
    [NODE_INSPECT_SYMBOL]: inspectCustom,
    /**
     Stored item count, capped at `maxSize` like upstream's `size` getter.
     */
    get size(): number { return readSize(); },
    /**
     The set maximum number of items.
     */
    get maxSize(): number { return state.maxSize; },
    /**
     The set global lifetime in milliseconds.
     */
    get maxAge(): number { return state.maxAge; },
    /**
     The old cache's raw items, upstream `quick-lru`'s `__oldCache` test
     hook.
     */
    get __oldCache(): Map<Key, QuickLruItem<Value>> { return state.oldCache; },
    /**
     `Object.prototype.toString` tag, kept at upstream's `QuickLRU`.
     */
    get [Symbol.toStringTag](): string { return 'QuickLRU'; },
  };

  attachMembers({
    self,
    members,
  },);

  //endregion Attachment

  return self;
}

//endregion Cache
