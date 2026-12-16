/**
 Eviction notification, deletion, expiry and recent-map insertion over the
 dual-cache state.

 Mirrors upstream `quick-lru` 8.0.0's `#emitEvictions`, `delete`,
 `#deleteIfExpired`, `#set` and `#moveToRecent`, kept together because each
 reads or changes the two maps the cache state holds.

 @module
 */

import {
  hasExpiryStamp,
  type QuickLruItem,
  type QuickLruItemEntry,
} from './quick-lru-item.ts';

//region Types

/**
 Map, size and callback access the transitions read and change.

 @typeParam Key - cache key type

 @typeParam Value - cache value type
 */
export type QuickLruMapTransitionsContext<Key, Value> = {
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
   Reads the current target maximum size.
   */
  readonly readMaxSize: () => number;
  /**
   Whether the configured eviction callback is callable.
   */
  readonly hasEvictionCallback: () => boolean;
  /**
   Notifies the configured eviction callback.
   */
  readonly notifyEviction: (
    key: Key,
    value: Value,
  ) => void;
};

/**
 Transitions the cache factory binds once over its live state.
 */
export type QuickLruMapTransitions<Key, Value> = {
  readonly emitEvictions: (items: Iterable<readonly [
    Key,
    QuickLruItem<Value>
  ]>,) => void;
  readonly deleteEntry: (key: Key,) => boolean;
  readonly deleteIfExpired: (entry: QuickLruItemEntry<Key, Value>,) => boolean;
  readonly insertRecentItem: (entry: QuickLruItemEntry<Key, Value>,) => void;
  readonly promoteItem: (entry: QuickLruItemEntry<Key, Value>,) => void;
};

//endregion Types

//region Transitions

/**
 Build the eviction, deletion, expiry and insertion transitions over one
 cache's live maps and eviction callback.

 @param context - accessors for the cache's maps, size and callback

 @returns transitions the factory calls for its members

 @example
 ```ts
 const transitions = createCacheInternals(context);
 ```
 */
export function createCacheInternals<Key, Value>(
  context: QuickLruMapTransitionsContext<Key, Value>,
): QuickLruMapTransitions<Key, Value> {
  /**
   Reads the current recent map.
   */
  const {
    hasEvictionCallback,
    notifyEviction,
    readCache,
    readOldCache,
    readMaxSize,
    writeCache,
    writeOldCache,
  } = context;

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
    if (!hasEvictionCallback())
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
      if ((!readCache()
        .has(key,)) && (!readOldCache()
          .has(key,)))
        evictions.push([
          key,
          item,
        ],);
    }
    for (const [key, item] of evictions)
      notifyEviction(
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
    const deleted = readCache()
      .delete(key,);

    return readOldCache()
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
      if (deleted && hasEvictionCallback())
        notifyEviction(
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
    readCache()
      .set(
      key,
      item,
      );

    /**
     Recent map's own size before deciding whether this insert rolls over.
     */
    const recentSize = readCache()
      .size;
    if (recentSize < readMaxSize())
      return;

    /**
     Previous old map, whose items this rollover drops.
     */
    const oldCache = readOldCache();
    writeOldCache(readCache(),);
    writeCache(new Map<Key, QuickLruItem<Value>>(),);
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
    readOldCache()
      .delete(key,);
    insertRecentItem({
      key,
      item,
    },);
  }


  return {
    emitEvictions,
    deleteEntry,
    deleteIfExpired,
    insertRecentItem,
    promoteItem,
  };
}

//endregion Transitions
