/**
 Bounded lists of changed paths and entries for the plan's reason lines.

 A reason line is one line of a run's log, so it names a few items by path and counts the rest, and a range of many
 changed files still gives a line a person can read.

 @module
 */

//region Constants

/**
 How many items one reason line names before it counts the rest.
 */
export const REASON_ITEM_LIMIT = 3;

//endregion Constants

//region Naming one list

/**
 What one list names in a reason line: each item once, ordered by path, at most {@link REASON_ITEM_LIMIT} written out
 and the rest counted.

 @param items - each item's text, as a path or a row of a lock file

 @returns the items in words, or an empty string when none is given

 @example
 ```ts
 namedListOf(['b.ts', 'a.ts', 'c.ts', 'd.ts']); // 'a.ts, b.ts, c.ts and 1 more'
 ```
 */
export function namedListOf(items: Iterable<string>,): string {
  /**
   Each distinct item, ordered by its text.
   */
  const ordered = [...new Set(items,),].toSorted(function byText(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  if (ordered.length === 0) return '';
  /**
   How many items the line does not name.
   */
  const rest = ordered.length - REASON_ITEM_LIMIT;
  /**
   The items the line writes out.
   */
  const shown = ordered.slice(
    0,
    REASON_ITEM_LIMIT,
  )
    .join(', ',);
  return rest > 0 ? `${shown} and ${String(rest,)} more` : shown;
}

/**
 The opening words a reason line gives the shared inputs that changed.

 @param paths - the changed paths that matched the check's shared inputs

 @returns `shared input <path> changed` or `shared inputs <list> changed`

 @example
 ```ts
 sharedInputsChangedOf(['pants.toml']); // 'shared input pants.toml changed'
 ```
 */
export function sharedInputsChangedOf(paths: readonly string[],): string {
  /**
   Each distinct changed path, ordered by path.
   */
  const distinct = [...new Set(paths,),];
  return `${distinct.length === 1 ? 'shared input' : 'shared inputs'} ${namedListOf(distinct,)} changed`;
}

//endregion Naming one list
