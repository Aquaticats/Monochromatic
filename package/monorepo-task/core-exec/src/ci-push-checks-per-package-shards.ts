/**
 Splitting the packages of a per-package check over the matrix jobs of one run: how a shard is named, how many shards a
 run needs from measured times, and which packages each shard takes.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Parsing and building one shard's name

/**
 One shard of a per-package check: its one-based number and how many shards the matrix has.
 */
export type PackageShard = {
  /**
   The shard's one-based number.
   */
  readonly index: number;
  /**
   How many shards the matrix has.
   */
  readonly total: number;
};

/**
 A shard value that cannot name a leg of a matrix.
 */
export class PackageShardError extends Error {
  /**
   Creates the failure.

   @param message - what was asked and what answered
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'PackageShardError';
  }
}

/**
 Whether text is a positive whole number in decimal digits.

 @param text - the text to read

 @returns whether every character is a digit and the number is at least one

 @example
 ```ts
 isPositiveWholeNumber('4'); // true
 ```
 */
function isPositiveWholeNumber(text: string,): boolean {
  if (text === '') return false;
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character at this position.
     */
    const character = text.charAt(at,);
    if ((character < '0') || (character > '9')) return false;
  }
  return Number(text,) >= 1;
}

/**
 The shard one `<index>/<total>` value names, or nothing when the value is malformed.

 @param text - the value, as `1/4`

 @returns the shard, or nothing when the value names none

 @example
 ```ts
 shardOfText({ text: '1/4' }); // present({ index: 1, total: 4 })
 ```
 */
export function shardOfText({ text, }: { readonly text: string; },): Absence<PackageShard> {
  /**
   Where the index ends and the total begins.
   */
  const slashAt = text.indexOf('/',);
  if (slashAt <= 0) return NOTHING_FOUND;
  /**
   The index and total texts around the slash.
   */
  const indexText = text.slice(
    0,
    slashAt,
  );
  /**
   The total text after the slash.
   */
  const totalText = text.slice(slashAt + 1,);
  if ((!isPositiveWholeNumber(indexText,)) || (!isPositiveWholeNumber(totalText,))) return NOTHING_FOUND;
  /**
   The parsed index and total.
   */
  const index = Number(indexText,);
  /**
   The parsed shard count.
   */
  const total = Number(totalText,);
  if (!Number.isSafeInteger(index,)) return NOTHING_FOUND;
  if (!Number.isSafeInteger(total,)) return NOTHING_FOUND;
  if (index > total) return NOTHING_FOUND;
  return present({
    index,
    total,
  },);
}

/**
 The shard a workflow's `SHARD` value names, which defaults to the only shard when the value is empty.

 @param text - the `SHARD` value, as `1/4`, or empty when unset

 @returns the shard

 @throws {@link PackageShardError} When the value is not a `<index>/<total>` pair

 @example
 ```ts
 parsePackageShard({ text: '2/4' }); // { index: 2, total: 4 }
 ```
 */
export function parsePackageShard({ text, }: { readonly text: string; },): PackageShard {
  if (text === '') return {
    index: 1,
    total: 1,
  };
  /**
   The shard the value names, or nothing when it is malformed.
   */
  const shard = shardOfText({ text, },);
  if (!shard.present) throw new PackageShardError(`SHARD is not <index>/<total>: ${text}`,);
  return shard.value;
}

/**
 The record step token one shard carries, or an empty string for a run with one shard.

 @param shard - the shard

 @returns `part=<index>/<total>` for a matrix with more than one shard, and empty otherwise

 @example
 ```ts
 shardTokenOf({ shard: { index: 1, total: 4 } }); // 'part=1/4'
 ```
 */
export function shardTokenOf({ shard, }: { readonly shard: PackageShard; },): string {
  if (shard.total === 1) return '';
  return `part=${String(shard.index,)}/${String(shard.total,)}`;
}

//endregion Parsing and building one shard's name

//region Sizing the shards

/**
 The package folders a space-separated plan package list names, as listed.

 @param packages - the plan's package list

 @returns each named folder

 @example
 ```ts
 listedFoldersOf({ packages: 'package/a/core  package/b/core' }); // ['package/a/core', 'package/b/core']
 ```
 */
export function listedFoldersOf({ packages, }: { readonly packages: string; },): readonly string[] {
  return packages.split(' ',)
    .filter(function hasText(folder: string,): boolean {
      return folder !== '';
    },);
}

/**
 How many shards some measured package work needs, when each shard spends its setup time before its first package.

 @param estimatedMilliseconds - the package work of the whole selection

 @param targetMilliseconds - the wall time one shard aims for

 @param setupMilliseconds - the time one shard spends before its first package

 @param packageCount - how many packages there are, so no shard is left without one, which its step would refuse

 @returns at least one shard, because GitHub refuses an empty matrix before a job's condition can skip it, and no more than
   there are packages

 @example
 ```ts
 shardCountOfWork({ estimatedMilliseconds: 1_500_000, targetMilliseconds: 600_000, setupMilliseconds: 100_000 }); // 3
 ```
 */
export function shardCountOfWork({
  estimatedMilliseconds,
  targetMilliseconds,
  setupMilliseconds,
  packageCount = Number.POSITIVE_INFINITY,
}: {
  readonly estimatedMilliseconds: number;
  readonly targetMilliseconds: number;
  readonly setupMilliseconds: number;
  readonly packageCount?: number;
},): number {
  /**
   The package work one shard may take beside its setup time.
   */
  const budget = Math.max(
    1,
    targetMilliseconds - setupMilliseconds,
  );
  return Math.max(
    1,
    Math.min(
      Math.ceil(estimatedMilliseconds / budget,),
      packageCount,
    ),
  );
}

/**
 The matrix a workflow's `fromJSON` reads for some count of shards.

 @param shards - how many shards

 @param namespaceOf - whether the leg with this zero-based index takes a Namespace machine

 @param fieldsOf - extra fields the leg with this zero-based index carries

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 shardMatrixOf({ shards: 1 }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function shardMatrixOf({
  shards,
  namespaceOf,
  fieldsOf,
}: {
  readonly shards: number;
  readonly namespaceOf?: (index: number,) => boolean;
  readonly fieldsOf?: (index: number,) => Readonly<Record<string, unknown>>;
},): string {
  return JSON.stringify(Array.from(
    { length: shards, },
    function legAt(
      _value: unknown,
      index: number,
    ) {
      /**
       The extra fields this leg carries, when the caller gives it any.
       */
      const extra = fieldsOf?.(index,);
      return {
        shard: index + 1,
        shards,
        ...(namespaceOf?.(index,) === true ? { namespace: true, } : {}),
        ...(extra === undefined ? {} : extra),
      };
    },
  ),);
}

/**
 The matrix of a check that takes Namespace machines for everything the plan selected.

 Each leg says so in `namespace`, which the job's `runs-on` and its last step read, and carries its shard of the crates.

 @param machines - how many Namespace machines the check takes

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 namespaceMachineMatrix(); // '[{"shard":1,"shards":1,"namespace":true}]'
 ```
 */
export function namespaceMachineMatrix({
  machines = 1,
}: {
  readonly machines?: number;
} = {},): string {
  return JSON.stringify(Array.from(
    { length: machines, },
    function legAt(
      _value: unknown,
      index: number,
    ) {
      return {
        shard: index + 1,
        shards: machines,
        namespace: true,
      };
    },
  ),);
}

/**
 The matrix of a check whose job runs its packages one after another, which is one shard whatever the list holds.

 @returns the matrix

 @example
 ```ts
 oneShardMatrix();
 ```
 */
export function oneShardMatrix(): string {
  return shardMatrixOf({ shards: 1, },);
}

//endregion Sizing the shards

//region Assigning the packages

/**
 The packages one shard takes, dealt round-robin from the sorted selection.

 @param folders - every selected package folder, sorted

 @param shard - the shard to take

 @returns this shard's folders, in their original order

 @example
 ```ts
 shardFoldersOf({ folders: ['a', 'b', 'c'], shard: { index: 1, total: 2 } }); // ['a', 'c']
 ```
 */
export function shardFoldersOf({
  folders,
  shard,
}: {
  readonly folders: readonly string[];
  readonly shard: PackageShard;
},): readonly string[] {
  if (shard.total === 1) return folders;
  return folders.filter(function belongsToThisShard(
    _folder: string,
    at: number,
  ): boolean {
    return ((at % shard.total) + 1) === shard.index;
  },);
}

/**
 What names one package folder among a selection's folders.

 @param folder - the package folder

 @returns the same folder
 */
function keyOfFolder(folder: string,): string {
  return folder;
}

/**
 How two package folders of a result are ordered.

 @param left - one package folder

 @param right - the other package folder

 @returns the path order of the two
 */
function compareFolders({
  left,
  right,
}: {
  readonly left: string;
  readonly right: string;
},): number {
  return left.localeCompare(right,);
}

/**
 The packages one shard takes when each package has a measured time: longest first, each onto the shard with the least
 work so far, so one long package does not share its shard with many others.

 @param folders - every selected package folder, each once

 @param shard - the shard to take

 @param millisecondsOf - the measured time of one package

 @returns this shard's folders, sorted by path

 @example
 ```ts
 longestFirstShardFoldersOf({ folders: ['a', 'b'], shard: { index: 1, total: 2 }, millisecondsOf: () => 1 }); // ['a']
 ```
 */
export function longestFirstShardFoldersOf({
  folders,
  shard,
  millisecondsOf,
}: {
  readonly folders: readonly string[];
  readonly shard: PackageShard;
  readonly millisecondsOf: (folder: string,) => number;
},): readonly string[] {
  return longestFirstShardItemsOf({
    items: folders,
    shard,
    millisecondsOf,
    keyOf: keyOfFolder,
    compareOf: compareFolders,
  },);
}

/**
 Some items of one shard divided by estimated time: the items longest first, each onto the shard with the least work so
 far, ties going to the lower shard index and then to the key.

 @param items - every item, each once

 @param shard - the shard to take

 @param millisecondsOf - the estimated time of one item

 @param keyOf - what names one item when two have the same time

 @param compareOf - how two items of the result are ordered

 @returns this shard's items

 @example
 ```ts
 longestFirstShardItemsOf({ items: ['a', 'b'], shard: { index: 1, total: 2 }, millisecondsOf: () => 1, keyOf: (item) => item, compareOf: ({ left, right }) => left.localeCompare(right) }); // ['a']
 ```
 */
export function longestFirstShardItemsOf<Item>({
  items,
  shard,
  millisecondsOf,
  keyOf,
  compareOf,
}: {
  readonly items: readonly Item[];
  readonly shard: PackageShard;
  readonly millisecondsOf: (item: Item,) => number;
  readonly keyOf: (item: Item,) => string;
  readonly compareOf: (order: {
    readonly left: Item;
    readonly right: Item;
  }) => number;
},): readonly Item[] {
  if (shard.total < 1) return [];
  /**
   Each shard's items, filled as the assignment runs.
   */
  const parts: Item[][] = Array.from(
    { length: shard.total, },
    function emptyPart() {
      return [];
    },
  );
  /**
   Each shard's estimated milliseconds, filled as the assignment runs.
   */
  const totals: number[] = Array.from(
    { length: shard.total, },
    function emptyTotal() {
      return 0;
    },
  );
  /**
   The items longest first, so a long item lands before a short one fills the same shard.
   */
  const longestFirst = [...items,].toSorted(function byEstimateThenKey(
    left: Item,
    right: Item,
  ): number {
    /**
     The estimated difference between the two items.
     */
    const difference = millisecondsOf(right,) - millisecondsOf(left,);
    if (difference !== 0) return difference;
    return keyOf(left,)
      .localeCompare(keyOf(right,),);
  },);
  for (const item of longestFirst) {
    /**
     The index of the currently lightest shard, ties going to the lower index.
     */
    let lightest = 0;
    for (let at = 1; at < shard.total; at += 1) {
      if ((totals[at] ?? 0) < (totals[lightest] ?? 0)) lightest = at;
    }
    /**
     The chosen shard's item list, which the parts array always holds for a valid index.
     */
    const chosen = parts[lightest];
    if (chosen === undefined) throw new PackageShardError(`shard index ${String(lightest,)} is outside ${String(shard.total,)} parts`,);
    chosen.push(item,);
    totals[lightest] = (totals[lightest] ?? 0) + millisecondsOf(item,);
  }
  return [...(parts[shard.index - 1] ?? []),].toSorted(function inOrder(
    left: Item,
    right: Item,
  ): number {
    return compareOf({
      left,
      right,
    },);
  },);
}

//endregion Assigning the packages
