/**
 Pairs every notified cache in the coverage driver stores.

 The driver's eviction check compares its recorded reports against this list,
 so the list stays in step with the storage calls in the scenarios it drives.

 @module
 */

/**
 Pairs the coverage workload stores through `set`, `getOrInsert` and
 `getOrInsertComputed`, in the order the scenarios store them.
 */
export const STORED_PAIRS: readonly {
  /**
   Cache key.
   */
  readonly key: string;
  /**
   Cache value.
   */
  readonly value: string;
}[] = [
  {
    key: 'a',
    value: 'alpha',
  },
  {
    key: 'b',
    value: 'beta',
  },
  {
    key: 'c',
    value: 'gamma',
  },
  {
    key: 'a',
    value: 'alpha-2',
  },
  {
    key: 'd',
    value: 'delta',
  },
  {
    key: 'e',
    value: 'epsilon',
  },
  {
    key: 'f',
    value: 'zeta',
  },
  {
    key: 'b',
    value: 'beta-2',
  },
  {
    key: 'c',
    value: 'c-computed',
  },
  {
    key: 'a',
    value: 'a-unused',
  },
  {
    key: 'a',
    value: 'a',
  },
  {
    key: 'b',
    value: 'b',
  },
  {
    key: 'c',
    value: 'c',
  },
  {
    key: 'd',
    value: 'd',
  },
];
