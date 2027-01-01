/**
 Dual-cache iteration orderings shared by the cache's public iterators.
 
 The orderings pin upstream `quick-lru` 8.0.0's walks exactly: every public
 iterator walks the old map's keys that are not in the recent map first and
 the recent map's keys second, the default iterator is `entriesAscending`,
 and `entriesDescending` reverses that key snapshot. Items that expire during
 a walk are dropped with the same lazy removal upstream performs
 mid-iteration.
 
 @module
 */

import type {
  QuickLruItem,
  QuickLruItemEntry,
} from './quick-lru-item.ts';

//region Types

/**
 The live cache state the orderings read, plus the lazy-expiry hook they
 call on every item they touch.
 
 The maps are read through the readers at each walk's entry and each lookup,
 not captured, so a mid-walk rollover is observed exactly as upstream's
 `this.#cache` reads observe it.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 */
export type IterationContext<Key, Value> = {
  /**
   Reads the current recent map, replaced wholesale at every rollover.
   */
  readonly readCache: () => Map<Key, QuickLruItem<Value>>;
  /**
   Reads the current old map, replaced wholesale at every rollover.
   */
  readonly readOldCache: () => Map<Key, QuickLruItem<Value>>;
  /**
   Lazily expires one item when its stamp has passed, notifying and
   removing it exactly as upstream's `#deleteIfExpired` does.
   */
  readonly deleteIfExpired: (entry: QuickLruItemEntry<Key, Value>,) => boolean;
};

/**
 The six orderings over one dual cache.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 */
export type Iteration<Key, Value> = {
  /**
   Raw stored items in walk order, duplicates skipped.
   */
  readonly iterateItemEntriesAscending: () => IterableIterator<readonly [
    Key,
    QuickLruItem<Value>
  ]>;
  /**
   Live entries, old map's unique keys before the recent map's keys.
   */
  readonly iterateEntries: () => IterableIterator<[
    Key,
    Value
  ]>;
  /**
   Live entries, the walk order reversed.
   */
  readonly iterateEntriesDescending: () => IterableIterator<[
    Key,
    Value
  ]>;
  /**
   Live entries, old map's unique keys before the recent map's keys.
   */
  readonly iterateEntriesAscending: () => IterableIterator<[
    Key,
    Value
  ]>;
  /**
   Live keys, old map's unique keys before the recent map's keys.
   */
  readonly iterateKeys: () => IterableIterator<Key>;
  /**
   Live values, old map's unique keys before the recent map's keys.
   */
  readonly iterateValues: () => IterableIterator<Value>;
};

//endregion Types

//region Factory

/**
 Builds the six orderings over one cache state.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 
 @param context - Live maps and the lazy-expiry hook.
 
 @returns Bound zero-argument generators matching upstream's walks.
 
 @example
 ```ts
 const iteration = createIteration(state,);
 [...iteration.iterateKeys()];
 ```
 */
export function createIteration<Key, Value>(context: IterationContext<Key, Value>): Iteration<Key, Value> {
  /**
   Walks one live-item snapshot in upstream's `#walk` order: the old map's
   keys absent from the recent map first, then the recent map's keys,
   reversed when asked. Each key is looked up with the recent map winning
   and lazily expired through the shared hook.
   
   @param descending - Whether to reverse the key snapshot.
   
   @returns Iterator over live key and item pairs in walk order.
   */
  function* walkLiveItems(descending: boolean,): IterableIterator<readonly [
    Key,
    QuickLruItem<Value>
  ]> {
    /**
     Old-map keys not duplicated in the recent map, in old-map order.
     */
    const olderKeys: Key[] = [];
    for (const key of context.readOldCache()
      .keys()) {
      if (!context.readCache()
        .has(key,))
        olderKeys.push(key,);
    }
    /**
     Snapshot of keys the walk visits, so writes during the walk cannot
     make it visit a key twice or loop forever.
     */
    const keys = [
      ...olderKeys,
      ...context.readCache()
        .keys(),
    ];
    if (descending)
      keys.reverse();

    for (const key of keys) {
      /**
       Current live item for this key, recent map winning over a stale old
       copy, or absent once lazily expired.
       */
      const item = context.readCache()
        .get(key,)
        ?? context.readOldCache()
          .get(key,);
      if (item === undefined)
        continue;
      if (context.deleteIfExpired({
        key,
        item,
      },))
        continue;
      yield [
        key,
        item,
      ];
    }
  }

  /**
   Iterates raw stored items in walk order, skipping keys duplicated in the
   recent map and dropping items that expire during iteration, mirroring
   upstream's `#walk` item mode.
   
   @returns Iterator over old-map entries then recent-map entries.
   */
  function iterateItemEntriesAscending(): IterableIterator<readonly [
    Key,
    QuickLruItem<Value>
  ]> {
    return walkLiveItems(false,);
  }

  /**
   Iterates live entries in `entriesAscending` order, mirroring upstream's
   `Map`-compatible default iterator.
   
   @returns Iterator over old-map entries then recent-map entries.
   */
  function iterateEntries(): IterableIterator<[
    Key,
    Value
  ]> {
    return iterateEntriesAscending();
  }

  /**
   Iterates live entries newest first, mirroring upstream's
   `entriesDescending`.
   
   @returns Iterator over recent-map entries then old-map entries, each
   map walked in reverse insertion order.
   */
  function* iterateEntriesDescending(): IterableIterator<[
    Key,
    Value
  ]> {
    for (const [key, item] of walkLiveItems(true,))
      yield [
        key,
        item.value,
      ];
  }

  /**
   Iterates live entries oldest first, mirroring upstream's
   `entriesAscending`.
   
   @returns Iterator over old-map entries then recent-map entries.
   */
  function* iterateEntriesAscending(): IterableIterator<[
    Key,
    Value
  ]> {
    for (const [key, item] of walkLiveItems(false,))
      yield [
        key,
        item.value,
      ];
  }

  /**
   Iterates live keys oldest first, mirroring upstream's `keys`.
   
   @returns Iterator over live keys in `entriesAscending` order.
   */
  function* iterateKeys(): IterableIterator<Key> {
    for (const [key] of walkLiveItems(false,))
      yield key;
  }

  /**
   Iterates live values oldest first, mirroring upstream's `values`.
   
   @returns Iterator over live values in `entriesAscending` order.
   */
  function* iterateValues(): IterableIterator<Value> {
    for (const [, item] of walkLiveItems(false,))
      yield item.value;
  }

  return {
    iterateItemEntriesAscending,
    iterateEntries,
    iterateEntriesDescending,
    iterateEntriesAscending,
    iterateKeys,
    iterateValues,
  };
}

//endregion Factory
