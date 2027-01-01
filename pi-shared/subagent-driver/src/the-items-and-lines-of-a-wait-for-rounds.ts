/**
 The items a wait on rounds reads and the lines those items print, re-exported by `rounds-that-merged.ts`.

 @module
 */

/**
 A wait that names no branch for a round.
 */
export class RoundBranchError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'RoundBranchError';
}

/**
 What one item of a wait is waiting for.
 */
export type WaitedItem = {
  /**
   The item as the caller wrote it, without the kind it names.
   */
  readonly text: string;

  /**
   The kind the item begins with.
   */
  readonly kind: string;
};

/**
 The kinds of item a wait reads.
 */
export const WAITED_KINDS: readonly string[] = [
  'merged',
  'ended',
  'ended-count',
  'end-reason',
  'merged-after',
];

/**
 Reads the items a wait was given, each with its kind.

 An item is `<kind>:<the rest>`, and an item whose kind this package does not read is refused rather than read as `merged`, which
 is how the session's own script read every unknown kind.

 @param items - the items as the caller wrote them

 @returns each item with its kind

 @throws RoundBranchError when an item names no kind this package reads

 @example
 ```ts
 const read = itemsOf({ items: ['merged:a-round',] },);
 ```
 */
export function itemsOf({ items, }: { readonly items: readonly string[] },): readonly WaitedItem[] {
  return items.map(function asItem(item,) {
    /**
     Where the item's kind ends.
     */
    const separator = item.indexOf(':',);
    /**
     The kind the item begins with.
     */
    const kind = (separator === (-1)) ? '' : item.slice(
      0,
      separator,
    );
    if (!WAITED_KINDS.includes(kind,)) {
      throw new RoundBranchError(
        `a waited item names no kind this command reads: it reads ${WAITED_KINDS.join(', ')}, and one was given as "${item}".`,
      );
    }
    return {
      text: item.slice(separator + 1,),
      kind,
    };
  },);
}

/**
 Reads the key one item's line is kept under, which is its kind and the text it names without its own count or merge.

 @param item - the item

 @returns the key

 @example
 ```ts
 const key = keyOfItem({ kind: 'ended-count', text: '2:a-round' },);
 ```
 */
export function keyOfItem(item: WaitedItem,): string {
  if ((item.kind === 'ended-count') || (item.kind === 'merged-after')) {
    /**
     Where the kind's own part ends and the round's name begins.
     */
    const separator = item.text
      .indexOf(':',);
    return `${item.kind}:${item.text
      .slice(separator + 1,)}`;
  }
  return `${item.kind}:${item.text}`;
}

/**
 Reads the line a wait prints for a round whose branch has merged.

 @param name - the round's name

 @param merge - the merge commit's hash, and when it was committed

 @returns the line

 @example
 ```ts
 const line = mergedLineOf({ name: 'a-round', merge: 'abc1234 2026-12-02T07:00:00-05:00' },);
 ```
 */
export function mergedLineOf({
  name,
  merge,
}: {
  readonly name: string;
  readonly merge: string;
},): string {
  return `MERGED: ${name} as ${merge}`;
}

/**
 Reads the line a wait prints for a round whose branch has merged again after the merge it named.

 @param name - the round's name

 @param merge - the merge commit's hash, and when it was committed

 @returns the line

 @example
 ```ts
 const line = mergedAgainLineOf({ name: 'a-round', merge: 'abc1234 2026-12-02T07:00:00-05:00' },);
 ```
 */
export function mergedAgainLineOf({
  name,
  merge,
}: {
  readonly name: string;
  readonly merge: string;
},): string {
  return `MERGED AGAIN: ${name} as ${merge}`;
}

/**
 Reads the line a wait prints for a round that has ended, naming how many of its run folders hold a summary.

 @param name - the round's name

 @param summaries - how many run folders of the round hold a summary

 @param again - whether the wait named a count of runs, which is the wait on a round resumed after its first run ended

 @returns the line

 @example
 ```ts
 const line = endedLineOf({ name: 'a-round', summaries: 1, again: false },);
 ```
 */
export function endedLineOf({
  name,
  summaries,
  again,
}: {
  readonly name: string;
  readonly summaries: number;
  readonly again: boolean;
},): string {
  return `${again ? 'ENDED AGAIN' : 'ENDED'}: ${name} (${String(summaries,)} run(s) with a summary)`;
}

/**
 Reads the line a wait prints when none of its items came true before its bound.

 @param items - how many items the wait named

 @param boundSeconds - the wait's bound

 @returns the line

 @example
 ```ts
 const line = nothingCameTrueLineOf({ items: 2, boundSeconds: 600 },);
 ```
 */
export function nothingCameTrueLineOf({
  items,
  boundSeconds,
}: {
  readonly items: number;
  readonly boundSeconds: number;
},): string {
  return `none of ${String(items,)} items came true before the bound of ${String(Math.trunc(boundSeconds,),)} seconds`;
}
