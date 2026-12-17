// The crate list a `--licenses` section prints, read with a prefix comparison and a one-pass split.
// What: the label that starts a section's crate list, and the `name version` words that list holds.
// Why: what the executable prints is the specification, so both reads answer exactly what the pattern they replaced
// answered, while the item split keeps the span between whitespace runs instead of producing empty words.
// Tested in crate-license-listing.test.ts.
import { isWhitespace } from './scan-characters.ts';

/**
 The label that starts a section's crate list; every continuation line holds spaces of the same length instead.
 */
const USED_BY_PREFIX = 'Used by: ';

/**
 The crate list of one license section without the label it starts with.

 What: a prefix comparison, the answer an anchored `Used by: ` pattern gives at the start of the block.

 Why: only the first line carries the label; the continuations carry spaces, so a block that starts with anything else
 is returned unchanged rather than dropped.

 
 @returns the list without its label
 
 @param usedBy - one section's crate list, its lines joined
 
 @internal
 */
export function withoutUsedByPrefix(usedBy: string): string {
  return usedBy.startsWith(USED_BY_PREFIX) ? usedBy.slice(USED_BY_PREFIX.length) : usedBy;
}

/**
 The words of `text`, in order, split on runs of whitespace.

 What: one linear pass that keeps the span between whitespace runs, the answer `split(/\s+/).filter(Boolean)` gave, so
 empty words at either end and between two runs are absent. The set of whitespace is the one `scan-characters.ts`
 spells.

 Why: the printed crate list separates its `name version` items with commas and spaces and continues on lines indented
 by spaces, so a run of any length is one separator and no item is empty.

 
 @returns its words, in order
 
 @param text - a printed crate list with its commas already read as spaces
 
 @internal
 */
export function whitespaceSeparatedTokens(text: string): string[] {
  /**
   The tokens value.
   */
  const tokens: string[] = [];
  /**
   The start value.
   */
  let start = -1;
  for (let index = 0; index < text.length; index += 1) {
    if (isWhitespace(text[index] ?? '')) {
      if (start >= 0) {
        tokens.push(text.slice(
          start,
          index
        ));
        start = -1;
      }
      continue;
    }
    if (start < 0) start = index;
  }
  if (start >= 0) tokens.push(text.slice(start));
  return tokens;
}
