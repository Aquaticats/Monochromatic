/**
 Reading the NUL-terminated listings Git writes: tracked paths and `git status --porcelain=v1 -z` entries.

 @module
 */

//region Constants

/**
 The separator `git ls-files -z` and `git status -z` put after each path.
 */
export const LISTING_SEPARATOR = '\0';

/**
 The number of leading characters one `git status --porcelain=v1 -z` entry holds before its path: two status letters and
 one blank.
 */
const STATUS_PREFIX_LENGTH = 3;

//endregion Constants

//region The entries Git status reports

/**
 One path whose state `git status --porcelain=v1 -z` reported.
 */
export type GitStatusEntry = {
  /**
   The two status letters, such as ` M`, ` D`, or `??`.
   */
  readonly status: string;
  /**
   The repository-relative path.
   */
  readonly path: string;
};

/**
 The paths one NUL-terminated Git listing holds, each once, in the order Git listed them.

 @param text - Git's standard output

 @returns each path, without repeats and without empty entries

 @example
 ```ts
 pathsOfNullSeparatedListing({ text: 'a\0b\0a\0' }); // ['a', 'b']
 ```
 */
export function pathsOfNullSeparatedListing({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The paths seen so far, in the order Git listed them.
   */
  const seen = new Set<string>();
  for (const path of text.split(LISTING_SEPARATOR,)) {
    if (path !== '') seen.add(path,);
  }
  return [...seen,];
}

/**
 The entries one `git status --porcelain=v1 -z` answer holds.

 @param text - Git's standard output

 @returns each entry's two status letters and repository-relative path

 @example
 ```ts
 statusEntriesOf({ text: ' M package/a/bundle/node/index.mjs\0' });
 ```
 */
export function statusEntriesOf({ text, }: { readonly text: string; },): readonly GitStatusEntry[] {
  /**
   The entries read so far, in Git's order.
   */
  const entries: GitStatusEntry[] = [];
  for (const record of text.split(LISTING_SEPARATOR,)) {
    if (record.length <= STATUS_PREFIX_LENGTH) continue;
    /**
     The path after the two status letters and the blank.
     */
    const path = record.slice(STATUS_PREFIX_LENGTH,);
    if (path === '') continue;
    entries.push({
      status: record.slice(
        0,
        STATUS_PREFIX_LENGTH - 1,
      ),
      path,
    },);
  }
  return entries;
}

//endregion The entries Git status reports
