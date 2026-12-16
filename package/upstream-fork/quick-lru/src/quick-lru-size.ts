/**
 Stored item count computation for the dual cache.
 
 Mirrors upstream `quick-lru` 8.0.0's `size` getter: the recent and old
 maps' sizes add up with keys duplicated across both maps counted once and
 the total capped at `maxSize`, walking the smaller map to find duplicates.
 
 @module
 */

import type {
  QuickLruItem,
} from './quick-lru-item.ts';

//region Types

/**
 State the size computation reads.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 */
export type CacheSizeInput<Key, Value> = {
  /**
   Recent map.
   */
  readonly cache: Map<Key, QuickLruItem<Value>>;
  /**
   Old map.
   */
  readonly oldCache: Map<Key, QuickLruItem<Value>>;
  /**
   Target maximum number of items.
   */
  readonly maxSize: number;
};

//endregion Types

//region Computation

/**
 Computes the cache's reported item count, capped at `maxSize`, with a key
 duplicated across both maps counted once.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 
 @param cache - Recent map.
 
 @param oldCache - Old map.
 
 @param maxSize - Target maximum number of items.
 
 @returns Stored item count as upstream reports it.
 
 @example
 ```ts
 computeCacheSize({
   cache: new Map(),
   oldCache: new Map(),
   maxSize: 5,
 }); // => 0
 ```
 */
export function computeCacheSize<Key, Value>({
  cache,
  oldCache,
  maxSize,
}: CacheSizeInput<Key, Value>,): number {
  /**
   Recent map's own size.
   */
  const recentSize = cache
    .size;
  /**
   Old map's own size.
   */
  const olderSize = oldCache
    .size;
  if ((recentSize === 0) || (olderSize === 0))
    return Math.min(
      recentSize + olderSize,
      maxSize,
    );

  /**
   Smaller map walked for duplicate keys, with the other checked,
   matching upstream's accounting.
   */
  const sides: {
    walked: Map<Key, QuickLruItem<Value>>;
    checked: Map<Key, QuickLruItem<Value>>;
  } = {
    walked: cache,
    checked: oldCache,
  };
  if (olderSize < recentSize) {
    sides.walked = oldCache;
    sides.checked = cache;
  }

  /**
   Keys present in both maps, counted in a container because repository
   lint bans function-root `let` bindings.
   */
  const tally = {
    duplicates: 0,
  };
  for (const key of sides.walked
    .keys()) {
    if (sides.checked
      .has(key,))
      tally.duplicates += 1;
  }

  /**
   Combined live count before capping at the target maximum.
   */
  const combinedSize = recentSize + olderSize;
  return Math.min(
    combinedSize - tally.duplicates,
    maxSize,
  );
}

//endregion Computation
