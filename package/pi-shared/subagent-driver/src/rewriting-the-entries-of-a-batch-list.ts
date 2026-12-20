/**
 Reads the entries of one batch list with the old field `cpu` renamed to `cpuPercent`, keeping every other field and the order of
 fields as they were.

 The rewrite of 2026-12-20 moves lists written before the rename to the field name `cpuPercent` without touching a list that is
 not a JSON array of objects or that names both fields.

 @module
 */

import { isRecord, } from './read-pi-fields.ts';

/**
 The old field name that is rewritten to `cpuPercent`.
 */
export const OLD_CPU_FIELD = 'cpu';

/**
 The new field name that takes the old field's value.
 */
export const NEW_CPU_FIELD = 'cpuPercent';

/**
 What one entry of a batch list came to after its old field was looked at.
 */
type ScannedEntry =
  | {
    readonly reason: string;
  }
    | {
      readonly entry: unknown;
      readonly moved: boolean;
    };

/**
 The entries one batch list holds after the rewrite, or why it is left alone.
 */
export type ListedEntries =
  | {
    readonly entries: readonly unknown[];
    readonly moved: number;
  }
    | {
      readonly reason: string;
    };

/**
 Reads the JSON value a batch list holds.

 @param shown - the list as it was written

 @returns the value, or why it is not JSON

 @example
 ```ts
 const read = jsonValueIn({ shown: '[]', });
 ```
 */
function jsonValueIn({ shown, }: { readonly shown: string },): {
  readonly listed?: unknown;
  readonly reason?: string;
} {
  try {
    return { listed: JSON.parse(shown,), };
  }
  catch (error) {
    return { reason: `it is not JSON (${String(error,)})`, };
  }
}

/**
 Moves the old `cpu` field of one entry to `cpuPercent`, in its place.

 @param entry - the entry, which is a JSON object

 @returns the renamed entry, or why it is left alone

 @example
 ```ts
 const moved = renamedEntryOf({ entry: { name: 'a', cpu: 200 }, });
 ```
 */
function renamedEntryOf({ entry, }: { readonly entry: Readonly<Record<string, unknown>> },): {
  readonly entry?: Readonly<Record<string, unknown>>;
  readonly moved: boolean;
  readonly reason?: string;
} {
  if (!(OLD_CPU_FIELD in entry)) {
    return {
      entry,
      moved: false,
    };
  }
  if (NEW_CPU_FIELD in entry) {
    return {
      moved: false,
      reason: `names both ${OLD_CPU_FIELD} and ${NEW_CPU_FIELD}`,
    };
  }
  return {
    entry: Object.fromEntries(Object.entries(entry,)
      .map(function renamed([key, value,],) {
        return (key === OLD_CPU_FIELD)
          ? [
            NEW_CPU_FIELD,
            value,
          ]
          : [
            key,
            value,
          ];
      },),),
    moved: true,
  };
}

/**
 Scans one entry of a batch list for its old `cpu` field.

 @param entry - the entry as JSON holds it

 @param index - its place in the list, counted from zero

 @returns the entry with its field moved, or why the list is left alone

 @example
 ```ts
 const scanned = scannedEntryOf({ entry: { name: 'a' }, index: 0 });
 ```
 */
function scannedEntryOf({
  entry,
  index,
}: {
  readonly entry: unknown;
  readonly index: number;
},): ScannedEntry {
  if (!isRecord(entry,)) {
    return { reason: `entry ${String(index + 1,)} is not a JSON object`, };
  }
  /**
   The entry with its old field moved, or why it is left alone.
   */
  const renamed = renamedEntryOf({ entry, },);
  if (renamed.reason !== undefined) {
    return { reason: `entry ${String(index + 1,)} ${renamed.reason}`, };
  }
  return {
    entry: renamed.entry,
    moved: renamed.moved,
  };
}

/**
 Reads the entries of a batch list with the old `cpu` field renamed to `cpuPercent`.

 @param shown - the list as it was written

 @returns the rewritten entries and how many fields moved, or the reason the list is left unchanged

 @example
 ```ts
 const read = rewrittenEntriesOf({ shown: '[{"name":"a","cpu":200}]', });
 ```
 */
export function rewrittenEntriesOf({ shown, }: { readonly shown: string },): ListedEntries {
  /**
   The value the list holds, or why it is not JSON.
   */
  const read = jsonValueIn({ shown, },);
  if (read.reason !== undefined) {
    return { reason: read.reason, };
  }
  if (!Array.isArray(read.listed,)) {
    return { reason: 'it holds no JSON array of entries', };
  }
  /**
   What each entry of the list came to, in its order.
   */
  const scanned = read.listed
    .map(function scanEntry(
      entry: unknown,
      index: number,
    ): ScannedEntry {
      return scannedEntryOf({
        entry,
        index,
      },);
    },);
  /**
   The first entry that leaves the whole list alone, when one did.
   */
  const refused = scanned.find(function isRefused(one: ScannedEntry,): one is { readonly reason: string } {
    return 'reason' in one;
  },);
  if (refused !== undefined) {
    return { reason: refused.reason, };
  }
  /**
   The entries with their old fields moved, or left as they were.
   */
  const entries = scanned.flatMap(function asEntries(one: ScannedEntry,) {
    return ('entry' in one) ? [one.entry,] : [];
  },);
  /**
   How many entries had a `cpu` field.
   */
  const moved = scanned
    .filter(function movedField(one: ScannedEntry,) {
      return ('moved' in one) && one.moved;
    },)
    .length;
  return (moved === 0)
    ? { reason: `it names no ${OLD_CPU_FIELD} field`, }
    : {
      entries,
      moved,
    };
}
