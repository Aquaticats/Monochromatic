/**
 The shared pieces of a check's end on both machines: its result, selected folders, assumption line and longest shard.

 @module
 */

import {
  listedFoldersOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How many selected items the plan's log line names one by one before it only counts them.
 */
const DETAILED_ITEM_LIMIT = 3;

/**
 One check's end on both machines and what the plan had to assume to get it.
 */
export type CheckEnds = {
  /**
   When the check ends on GitHub's machines, longest shard and setup included.
   */
  readonly githubEndMilliseconds: number;
  /**
   When the check would end on Namespace machines, longest leg and setup included, or absent when it may not move.
   */
  readonly namespaceEndMilliseconds?: number;
  /**
   What the check chooser assumed for a time the measured lists do not hold.
   */
  readonly assumptions: readonly string[];
  /**
   Whether each selected item's expected time was measured or assumed, for the plan's log line.
   */
  readonly expectedTimes: readonly string[];
  /**
   Whether a selected item is known or was seen not to end inside its task's limit on GitHub's machines.
   */
  readonly overTaskLimit?: boolean;
};

/**
 The selected folders of a package list, each once, in path order.

 @param packages - the plan's space-separated package list

 @returns the selected folders

 @example
 ```ts
 selectedFoldersOf({ packages: 'package/b/core package/a/core' }); // ['package/a/core', 'package/b/core']
 ```
 */
export function selectedFoldersOf({ packages, }: { readonly packages: string; },): readonly string[] {
  return orderedFoldersOf(listedFoldersOf({ packages, },),);
}

/**
 What the plan's log line says about each selected item's expected time: measured, or assumed for want of a measurement.

 @param id - the check's id

 @param items - the selected folders

 @param measured - the table of measured times, by folder

 @param defaultMilliseconds - the time one unmeasured item counts as

 @returns one line for each item up to three, or how many of them are measured past three

 @example
 ```ts
 expectedTimeLinesOf({ id: 'rust-tests', items: ['package/a/core'], measured: {}, defaultMilliseconds: 30_000 });
 // ['rust-tests package/a/core: 30.0 s assumed, no measured time']
 ```
 */
export function expectedTimeLinesOf({
  id,
  items,
  measured,
  defaultMilliseconds,
}: {
  readonly id: string;
  readonly items: readonly string[];
  readonly measured: Readonly<Record<string, number>>;
  readonly defaultMilliseconds: number;
},): readonly string[] {
  if (items.length === 0) return [];
  if (items.length <= DETAILED_ITEM_LIMIT) {
    return items.map(function expectedLine(item: string,): string {
      /**
       The item's measured time, or nothing when no run measured it.
       */
      const milliseconds = measured[item];
      return `${id} ${item}: ${((milliseconds ?? defaultMilliseconds) / MILLISECONDS_PER_SECOND).toFixed(1,)} s ${milliseconds === undefined ? 'assumed, no measured time' : 'measured'}`;
    },);
  }
  /**
   How many selected items a measured list names.
   */
  const measuredCount = items.filter(function isMeasured(item: string,): boolean {
    return measured[item] !== undefined;
  },)
    .length;
  return [`${id}: ${String(measuredCount,)} of ${String(items.length,)} selected items have a measured time`,];
}

/**
 The assumption line for selected items that no measured list names, or none when every one has a time.

 @param id - the check's id

 @param items - the selected folders

 @param measured - the table of measured times, by folder

 @param defaultMilliseconds - the time one unmeasured item counts as

 @returns the assumption line, or an empty list

 @example
 ```ts
 unmeasuredAssumptionOf({ id: 'rust-tests', items: ['package/a/core'], measured: {}, defaultMilliseconds: 30_000 });
 ```
 */
export function unmeasuredAssumptionOf({
  id,
  items,
  measured,
  defaultMilliseconds,
}: {
  readonly id: string;
  readonly items: readonly string[];
  readonly measured: Readonly<Record<string, number>>;
  readonly defaultMilliseconds: number;
},): readonly string[] {
  /**
   The selected items with no measured time.
   */
  const missing = items.filter(function hasNoTime(folder: string,): boolean {
    return measured[folder] === undefined;
  },);
  if (missing.length === 0) return [];
  return [`${id}: ${String(missing.length,)} of ${String(items.length,)} selected items have no measured time, assumed ${String(defaultMilliseconds,)} ms each`];
}

/**
 Whether any selected item is known or was seen not to end inside its task's limit on a GitHub machine.

 @param items - the selected items

 @param millisecondsOf - the measured time of one item

 @param limitMilliseconds - the task's limit on a GitHub machine

 @returns whether an item takes at least the limit

 @example
 ```ts
 overTaskLimitOf({ items: ['a', 'b'], millisecondsOf: () => 5, limitMilliseconds: 5 }); // true
 ```
 */
export function overTaskLimitOf<Item>({
  items,
  millisecondsOf,
  limitMilliseconds,
}: {
  readonly items: readonly Item[];
  readonly millisecondsOf: (item: Item,) => number;
  readonly limitMilliseconds: number;
},): boolean {
  return items.some(function cannotEndInsideLimit(item: Item,): boolean {
    return millisecondsOf(item,) >= limitMilliseconds;
  },);
}

/**
 The sum of the times of some items.

 @param items - the items

 @param millisecondsOf - the time of one item

 @returns the total in milliseconds

 @example
 ```ts
 sumOf({ items: ['a', 'b'], millisecondsOf: () => 5 }); // 10
 ```
 */
export function sumOf<Item>({
  items,
  millisecondsOf,
}: {
  readonly items: readonly Item[];
  readonly millisecondsOf: (item: Item,) => number;
},): number {
  return items.reduce(
    function addItem(
      total: number,
      item: Item,
    ): number {
      return total + millisecondsOf(item,);
    },
    0,
  );
}

/**
 How many legs a matrix's JSON names.

 @param matrix - the matrix text the check chooser writes

 @returns the number of legs

 @example
 ```ts
 legCountOf('[{"shard":1,"shards":2},{"shard":2,"shards":2}]'); // 2
 ```
 */
export function legCountOf(matrix: string,): number {
  /**
   The parsed JSON value, which a shard matrix writes as an array.
   */
  const parsed: unknown = JSON.parse(matrix,);
  if (!Array.isArray(parsed,)) throw new Error('a shard matrix is not an array',);
  return parsed.length;
}

/**
 The longest GitHub shard of a check with the given shards and work per shard.

 @param shards - how many shards the matrix has

 @param setupMilliseconds - what each leg spends before its first item

 @param workOfShard - the work of one shard

 @returns the longest leg's end in milliseconds

 @example
 ```ts
 longestShardEndOf({ shards: 1, setupMilliseconds: 100, workOfShard: () => 50 }); // 150
 ```
 */
export function longestShardEndOf({
  shards,
  setupMilliseconds,
  workOfShard,
}: {
  readonly shards: number;
  readonly setupMilliseconds: number;
  readonly workOfShard: (shard: PackageShard,) => number;
},): number {
  /**
   The latest leg end seen so far.
   */
  let latest = 0;
  for (let index = 1; index <= shards; index += 1) {
    /**
     This leg's end beside its setup.
     */
    const end = setupMilliseconds + workOfShard({
      index,
      total: shards,
    },);
    if (end > latest) latest = end;
  }
  return latest;
}
