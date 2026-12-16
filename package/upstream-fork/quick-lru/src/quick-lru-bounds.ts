/**
 Bound-change and manual-eviction members shared by the cache factory.
 
 Mirrors upstream `quick-lru` 8.0.0's `resize` and `evict`: both validate
 the requested `maxSize`, collect live items through the cache's ascending
 walk, and notify evictions only after the maps are updated.
 
 @module
 */

import type {
  QuickLruItem,
} from './quick-lru-item.ts';
import {
  validateMaxSize,
} from './quick-lru-options.ts';

//region Types

/**
 Cache state and hooks the bound members read and write.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 */
export type BoundsContext<Key, Value> = {
  /**
   Reads the current recent map.
   */
  readonly readCache: () => Map<Key, QuickLruItem<Value>>;
  /**
   Installs a replacement recent map.
   */
  readonly writeCache: (cache: Map<Key, QuickLruItem<Value>>,) => void;
  /**
   Reads the current old map.
   */
  readonly readOldCache: () => Map<Key, QuickLruItem<Value>>;
  /**
   Installs a replacement old map.
   */
  readonly writeOldCache: (oldCache: Map<Key, QuickLruItem<Value>>,) => void;
  /**
   Stores the target maximum number of items.
   */
  readonly writeMaxSize: (maxSize: number,) => void;
  /**
   Live items oldest first, as the cache's ascending walk yields them.
   */
  readonly iterateItemEntriesAscending: () => IterableIterator<readonly [
    Key,
    QuickLruItem<Value>
  ]>;
  /**
   Notifies the eviction callback for each leaving item.
   */
  readonly emitEvictions: (items: Iterable<readonly [
    Key,
    QuickLruItem<Value>
  ]>,) => void;
  /**
   Removes one item from both maps.
   */
  readonly deleteEntry: (key: Key,) => boolean;
};

/**
 Bound members exposed by the cache.
 */
export type Bounders = {
  /**
   Updates the target maximum in place.
   */
  readonly resize: (maxSize: number,) => void;
  /**
   Evicts the least recently used items, keeping at least one.
   */
  readonly evict: (count: unknown,) => void;
};

//endregion Types

//region Factory

/**
 Builds the `resize` and `evict` members over one cache state.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 
 @param readCache - Reads the recent map.
 
 @param writeCache - Installs a recent map.
 
 @param readOldCache - Reads the old map.
 
 @param writeOldCache - Installs an old map.
 
 @param writeMaxSize - Stores the target maximum.
 
 @param iterateItemEntriesAscending - Live-item ascending walk.
 
 @param emitEvictions - Eviction notification hook.
 
 @param deleteEntry - Removes a key from both maps.
 
 @returns Bound `resize` and `evict` implementations.
 
 @example
 ```ts
 const bounds = createBounders({ ...context, });
 bounds.resize(10,);
 ```
 */
export function createBounders<Key, Value>({
  readCache,
  writeCache,
  readOldCache,
  writeOldCache,
  writeMaxSize,
  iterateItemEntriesAscending,
  emitEvictions,
  deleteEntry,
}: BoundsContext<Key, Value>,): Bounders {
  /**
   Updates the target maximum in place, mirroring upstream's `resize`:
   growing keeps every item, shrinking evicts the oldest ones first with
   notifications after the maps are rebuilt.
   
   @param maxSize - New target maximum number of items.
   
   @throws InvalidMaxSizeError when the value is not a positive whole
   number or `Infinity`.
   */
  function resize(maxSize: number,): void {
    /**
     Validated new bound, stored exactly as upstream stores it.
     */
    const validatedMaxSize = validateMaxSize(maxSize,);
    /**
     Live items oldest first, collected through the same lazy-expiry walk
     upstream uses.
     */
    const items = [...iterateItemEntriesAscending()];
    /**
     How many oldest items the new bound no longer fits.
     */
    const removeCount = items.length - validatedMaxSize;

    if (removeCount < 0) {
      writeCache(new Map(items,),);
      writeOldCache(new Map<Key, QuickLruItem<Value>>(),);
    }
    else {
      writeOldCache(new Map(
        items.slice(removeCount,),
      ),);
      writeCache(new Map<Key, QuickLruItem<Value>>(),);
    }

    writeMaxSize(validatedMaxSize,);

    if (removeCount > 0)
      emitEvictions(items.slice(
        0,
        removeCount,
      ),);
  }

  /**
   Evicts the least recently used items with notifications, keeping at
   least one, mirroring upstream's `evict`.
   
   @param count - Number of items to evict; coerced exactly as upstream
   coerces it, so out-of-type runtime values behave identically.
   
   @defaultValue 1
   */
  function evict(count: unknown = 1,): void {
    /**
     Coerced eviction request, invalid exactly when upstream gives up
     before touching the cache.
     */
    const requested = Number(count,);
    if ((!requested) || (requested <= 0))
      return;

    /**
     Live items oldest first, collected through the same lazy-expiry walk
     upstream uses.
     */
    const items = [...iterateItemEntriesAscending()];
    /**
     How many oldest items leave, never the final item.
     */
    const evictCount = Math.min(
      Math.trunc(requested,),
      Math.max(
        items.length - 1,
        0,
      ),
    );
    if (evictCount <= 0)
      return;

    /**
     Items removed from both maps, collected for notification after every
     removal so a callback cannot undo the removals.
     */
    const evicted: (readonly [
      Key,
      QuickLruItem<Value>
    ])[] = [];
    for (const [key] of items.slice(
      0,
      evictCount,
    )) {
      /**
       Current item for the key, absent once removed by earlier work.
       */
      const item = readCache()
        .get(key,)
        ?? readOldCache()
          .get(key,);
      if ((item !== undefined) && deleteEntry(key,))
        evicted.push([
          key,
          item,
        ],);
    }
    emitEvictions(evicted,);
  }

  return {
    resize,
    evict,
  };
}

//endregion Factory
