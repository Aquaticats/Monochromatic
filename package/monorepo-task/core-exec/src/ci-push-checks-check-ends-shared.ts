/**
 The shared pieces of a check's end on both machines: its result, selected folders, assumption line and longest shard.

 @module
 */

import {
  listedFoldersOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';
import { measuredTimeSourceTextOf, } from './ci-push-checks-measured-time-sources.data.ts';

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How many selected items the source line names one by one before it groups them by source.
 */
const DETAILED_SOURCE_ITEM_LIMIT = 3;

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
   What the plan assumed for a time the measured lists do not hold.
   */
  readonly assumptions: readonly string[];
  /**
   Where each selected item's expected time came from, or that it was assumed, for the plan's log line.
   */
  readonly sources: readonly string[];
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
 The source line of each selected item's expected time, or of its assumed default, for the plan's log line.

 @param id - the check's id

 @param list - the measured-time list name

 @param items - the selected folders

 @param measured - the table of measured times, by folder

 @param defaultMilliseconds - the time one unmeasured item counts as

 @returns one line per item up to three, or one line per source past three

 @example
 ```ts
 measuredTimeSourcesOf({ id: 'rust-tests', list: 'rust-tests', items: ['package/a/core'], measured: {}, defaultMilliseconds: 30_000 });
 ```
 */
export function measuredTimeSourcesOf({
  id,
  list,
  items,
  measured,
  defaultMilliseconds,
}: {
  readonly id: string;
  readonly list: string;
  readonly items: readonly string[];
  readonly measured: Readonly<Record<string, number>>;
  readonly defaultMilliseconds: number;
},): readonly string[] {
  if (items.length === 0) return [];
  if (items.length <= DETAILED_SOURCE_ITEM_LIMIT) {
    return items.map(function sourceLine(item: string,): string {
      /**
       The item's measured time, or nothing when no run measured it.
       */
      const milliseconds = measured[item];
      if (milliseconds === undefined) {
        return `${id} ${item}: expected ${String(defaultMilliseconds,)} ms assumed, no measured time`;
      }
      /**
       The item's source in words.
       */
      const source = measuredTimeSourceTextOf({
        list,
        item,
      },);
      return `${id} ${item}: expected ${(milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,)} s (${String(milliseconds,)} ms) measured, ${source}`;
    },);
  }
  /**
   The selected items a measured list names.
   */
  const measuredItems = items.filter(function isMeasured(item: string,): boolean {
    return measured[item] !== undefined;
  },);
  /**
   The selected items no measured list names.
   */
  const missing = items.length - measuredItems.length;
  /**
   How many selected items each recorded source holds.
   */
  const bySource = new Map<string, number>();
  for (const item of measuredItems) {
    /**
     The item's source in words.
     */
    const source = measuredTimeSourceTextOf({
      list,
      item,
    },);
    bySource.set(
      source,
      (bySource.get(source,) ?? 0) + 1,
    );
  }
  return [
    ...[...bySource,].map(function groupedSourceLine([source, count,]: readonly [
      string,
      number
    ],): string {
      return `${id}: ${String(count,)} selected item(s) expected from ${source}`;
    },),
    ...(missing === 0 ? [] : [`${id}: ${String(missing,)} of ${String(items.length,)} selected items have no measured time, assumed ${String(defaultMilliseconds,)} ms each`]),
  ];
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

 @param matrix - the matrix text the plan writes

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
