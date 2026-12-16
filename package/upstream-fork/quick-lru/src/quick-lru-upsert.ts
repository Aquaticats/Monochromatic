/**
 Value-or-insert members shared by the cache factory.
 
 Mirrors upstream `quick-lru` 8.0.0's `getOrInsert` and
 `getOrInsertComputed`: both read through the cache's live-item lookup, which
 removes an expired item and promotes a live old-map item to the recent map,
 and store a new value only when no live item remains.
 
 @module
 */

import type {
  QuickLruItem,
} from './quick-lru-item.ts';
import type {
  QuickLruSetOptions,
} from './quick-lru-types.ts';

//region Types

/**
 Cache operations the upsert members read and call.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 */
export type UpsertContext<Key, Value> = {
  /**
   Reads one key's live item, promoting or lazily removing it.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors upstream quick-lru 8.0.0's live-item lookup, which answers undefined for a missing or expired key
  readonly findLiveItem: (key: Key,) => QuickLruItem<Value> | undefined;
  /**
   Stores one item under the key, rolling the maps over when needed.
   */
  readonly setItem: (options: QuickLruSetOptions<Key, Value>,) => void;
};

/**
 Upsert members bound to one cache.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 */
export type Upserters<Key, Value> = {
  /**
   Returns the existing live value or stores the supplied value.
   */
  readonly getOrInsert: (options: {
    /**
     Key to read or store.
     */
    readonly key: Key;
    /**
     Value stored when the key is absent.
     */
    readonly value: Value;
  },) => Value;
  /**
   Returns the existing live value or stores the computed value.
   */
  readonly getOrInsertComputed: (options: {
    /**
     Key to read or store.
     */
    readonly key: Key;
    /**
     Computes the value stored when the key is absent.
     */
    readonly computeValue: (key: Key,) => Value;
  },) => Value;
};

//endregion Types

//region Factory

/**
 Builds the value-or-insert members over one cache's live lookup and store
 hook.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 
 @param context - Live lookup and store operations.
 
 @returns Bound `getOrInsert` and `getOrInsertComputed` implementations.
 
 @example
 ```ts
 const upserters = createUpserters({ findLiveItem, setItem, });
 upserters.getOrInsert({ key: 'a', value: 1, });
 ```
 */
export function createUpserters<Key, Value>(context: UpsertContext<Key, Value>,): Upserters<Key, Value> {
  /**
   Returns the existing live value or stores the supplied value.
   
   @param key - Key to read or store.
   
   @param value - Value stored when the key is absent.
   
   @returns Existing live value, or the supplied value when stored.
   */
  function getOrInsert({
    key,
    value,
  }: {
    readonly key: Key;
    readonly value: Value;
  },): Value {
    /**
     Live item for the key, promoted from the old map when it sat there.
     */
    const item = context.findLiveItem(key,);
    if (item === undefined) {
      context.setItem({
        key,
        value,
      },);
      return value;
    }

    return item.value;
  }

  /**
   Returns the existing live value or stores the computed value.
   
   @param key - Key to read or store.
   
   @param computeValue - Computes the value stored when the key is absent.
   
   @returns Existing live value, or the computed value when stored.
   */
  function getOrInsertComputed({
    key,
    computeValue,
  }: {
    readonly key: Key;
    readonly computeValue: (key: Key,) => Value;
  },): Value {
    /**
     Live item for the key, promoted from the old map when it sat there.
     */
    const item = context.findLiveItem(key,);
    if (item === undefined) {
      /**
       Computed value stored for the missing key.
       */
      const value = computeValue(key,);
      context.setItem({
        key,
        value,
      },);
      return value;
    }

    return item.value;
  }

  return {
    getOrInsert,
    getOrInsertComputed,
  };
}

//endregion Factory
