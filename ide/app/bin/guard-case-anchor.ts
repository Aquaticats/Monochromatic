// Finding and replacing the source anchor one guard case removes, shared by every guard inspection and its check.
/**
 Where `before` occurs in a source file: the one occurrence a case without `occurrence` names, or the occurrence-th match it names.

 What:
  `found` is the offset for the replacement, definite so callers slice without another search.
 Why:
  A guard inspection, its check, and a report about a stale case must agree on whether an anchor is absent, ambiguous, or present.
*/
export type AnchorSearch = {
  readonly found: true;
  readonly start: number;
} | {
  readonly found: false;
  readonly reason: 'absent' | 'ambiguous';
};

/**
 Finds the source text a guard case names.

 When `occurrence` is absent the anchor must occur exactly once, so a missing line and a repeated line both fail.
 When `occurrence` is given the anchor must occur at least `occurrence + 1` times.

 @returns the anchor's start offset, or why the case names no single match

 @param text - source of the file the guard mutates

 @param before - anchor the guard protects

 @param occurrence - zero-based match to replace, for anchors that repeat

 @internal
 */
export function findGuardCaseAnchor({
  text,
  before,
  occurrence
}: {
  readonly text: string;
  readonly before: string;
  readonly occurrence?: number;
}): AnchorSearch {
  if (occurrence === undefined) {
    /**
     The single match's start offset, or -1 when the anchor is absent.
     */
    const start = text.indexOf(before);
    if (start === (-1)) return {
      found: false,
      reason: 'absent'
    };
    if (text.includes(
      before,
      start + before.length
    )) return {
      found: false,
      reason: 'ambiguous'
    };
    return {
      found: true,
      start
    };
  }
  /**
   The occurrence-th match's start offset, or -1 when the anchor occurs too few times.
   */
  const occurrenceStart = (function findOccurrence(): number {
    /**
     The offset value.
     */
    let offset = 0;
    /**
     The position value.
     */
    let position = -1;
    for (let index = 0; index <= occurrence; index++) {
      position = text.indexOf(
        before,
        offset
      );
      if (position < 0) return -1;
      offset = position + before.length;
    }
    return position;
  })();
  if (occurrenceStart === (-1)) return {
    found: false,
    reason: 'absent'
  };
  return {
    found: true,
    start: occurrenceStart
  };
}

/**
 Replaces the one match a guard case names with the edit that removes its guard.

 @returns `text` with the named match replaced by `after`

 @throws when the anchor is absent or, without `occurrence`, occurs more than once, since either way the guard may aim at the wrong code

 @param text - source of the file the guard mutates

 @param before - anchor the guard protects

 @param after - replacement that removes the guard

 @param occurrence - zero-based match to replace, for anchors that repeat

 @internal
 */
export function replaceGuardCaseAnchor({
  text,
  before,
  after,
  occurrence
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number;
}): string {
  /**
   The anchor search result.
   */
  const anchor = findGuardCaseAnchor({
    text,
    before,
    ...(occurrence === undefined ? {} : { occurrence })
  });
  if (!anchor.found) {
    /**
     The word naming the failed anchor search.
     */
    const problem = anchor.reason === 'absent' ? 'absent' : 'ambiguous';
    throw new Error(`Mutation source anchor is ${problem}: ${before}`);
  }
  return text.slice(
    0,
    anchor.start
  ) + after
    + text.slice(anchor.start + before.length);
}
