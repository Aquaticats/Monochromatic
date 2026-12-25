/**
 Build-time helpers over the flat `program.comments` list and source: compute
 an entry's physical line end, and extract attached / trailing comment text.
 
 Comments in `toml-eslint-parser` are unattached (a sorted `program.comments`
 array); attribution is positional. A contiguous block of comments
 immediately above a node with no blank line between is "attached"; a comment
 on the same line after the node's value is the "trailing" comment. Extracted
 text is the comment value (the bytes after `#`), used for reads and synthetic
 rendering; clean nodes still emit the real bytes verbatim.
 
 @module
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import type { TomlComment, } from './types.ts';

/**
 Offset just past the line terminator at or after `from` (EOF when none).
 
 A same-line trailing comment sits before that newline, so this span end
 absorbs it and the newline for free.
 
 @returns Computed offset.
 
 @example
 ```ts
 lineEndAfter({ source: 'a = 1\n', from: 5, },); // 6
 ```
 */
export function lineEndAfter(
  {
    source,
    from,
  }: {
    readonly source: string;
    readonly from: number;
  },
): number {
  /**
   First newline at or after `from`; `-1` means the line runs to EOF.
   */
  const nl = source.indexOf(
    '\n',
    from,
  );
  return nl === (-1) ? source.length : nl + 1;
}

/**
 Whether the text from `start` up to `end` is blank with exactly one line break,
 the shape that keeps a comment ending at `start` attached to a node at `end`.

 Read backwards in place and stopped at the first character that decides it, so
 a comment far above a node costs no more than one next to it.

 @param source - Text both offsets point into.

 @param start - Offset just past the comment.

 @param end - Offset of the node below it.

 @returns Whether the comment attaches.

 @example
 ```ts
 isAttachedBetween({ source: '# a\nb = 1', start: 3, end: 4, },); // true
 ```
 */
function isAttachedBetween(
  {
    source,
    start,
    end,
  }: {
    readonly source: string;
    readonly start: number;
    readonly end: number;
  },
): boolean {
  /**
   Line breaks passed so far.
   */
  const passed = { lineBreaks: 0, };
  for (let index = end - 1; index >= start; index -= 1) {
    /**
     Character the walk stands on.
     */
    const character = source[index];
    if (character === '\n') {
      passed.lineBreaks += 1;
      // A second line break is a blank line, which breaks attachment.
      if (passed.lineBreaks > 1)
        return false;
      continue;
    }
    // Any other text between the comment and the node breaks attachment.
    if ((character !== ' ') && (character !== '\t'))
      return false;
  }
  return passed.lineBreaks === 1;
}

/**
 Whitespace-only gap containing exactly one newline (single line break, no
 blank line), the shape that keeps a preceding comment "attached".

 @param gap - Source slice between a comment's end and the following node;
   a lone newline (and nothing else non-blank) keeps the comment attached.

 @returns Whether the gap attaches.

 @example
 ```ts
 isAttachedGap('\n',);   // true
 isAttachedGap('\n\n',); // false
 ```
 */
export function isAttachedGap(gap: string,): boolean {
  return isAttachedBetween({
    source: gap,
    start: 0,
    end: gap.length,
  },);
}

/**
 How many comments start before `offset`, found by halving the sorted list, so
 that looking up a node's comments does not walk all of them.

 @param comments - Comments in source order.

 @param offset - Source offset to divide them at.

 @returns Index of the first comment at or after `offset`.

 @example
 ```ts
 commentsStartingBefore({ comments, offset: 0, },); // 0
 ```
 */
function commentsStartingBefore(
  {
    comments,
    offset,
  }: {
    readonly comments: readonly TomlComment[];
    readonly offset: number;
  },
): number {
  /**
   Lowest and highest index that may still be the answer.
   */
  const span = {
    low: 0,
    high: comments.length,
  };
  while (span.low < span.high) {
    /**
     Comment halfway between them.
     */
    const middle = Math.floor((span.low + span.high) / 2,);
    if (nonNullishOrThrow(comments[middle],)
      .range[0]
      < offset)
      span.low = middle + 1;
    else
      span.high = middle;
  }
  return span.low;
}

/**
 Comment values (bytes after `#`) attached immediately above `at`, in source
 order.
 
 @returns Computed comment-value strings.
 
 @example
 ```ts
 attachedCommentValues({ comments, source, at: kv.range[0], },); // [' header']
 ```
 */
export function attachedCommentValues(
  {
    comments,
    source,
    at,
  }: {
    readonly comments: readonly TomlComment[];
    readonly source: string;
    readonly at: number;
  },
): readonly string[] {
  /**
   Cursor retreating to each attached comment's start as the block grows.
   */
  let cursorPos = at;
  /**
   Collected nearest-first; reversed to source order on return.
   */
  const collected: string[] = [];
  // The block ends at `at`, so the walk starts at the last comment before it.
  for (let index = commentsStartingBefore({
    comments,
    offset: at,
  },) - 1; index >= 0; index -= 1) {
    /**
     Candidate comment so the gap check can decide whether it stays attached.
     */
    const comment = nonNullishOrThrow(comments[index],);
    if (!isAttachedBetween({
      source,
      start: comment.range[1],
      end: cursorPos,
    },))
      break;
    /**
     Start offset of this attached comment; the cursor retreats to it next.
     */
    const [commentStart,] = comment.range;
    collected.push(comment.value,);
    cursorPos = commentStart;
  }
  /**
   Nearest-first collection reversed to source order; returned as the binding
   so this build-via-mutation helper satisfies the no-function-root-let shape.
   */
  const ordered = collected.toReversed();
  return ordered;
}

/**
 Trailing same-line comment value after `from`, if any.
 
 @returns Object whose `value` field is the trailing comment value, or absent
          when there is no same-line comment.
 
 @example
 ```ts
 trailingCommentValue({ comments, source, from: kv.value.range[1], },); // { value: ' note' }
 ```
 */
export function trailingCommentValue(
  {
    comments,
    source,
    from,
  }: {
    readonly comments: readonly TomlComment[];
    readonly source: string;
    readonly from: number;
  },
): { readonly value?: string; } {
  /**
   End of the current line; the trailing comment must start before it.
   */
  const newlineAfter = source.indexOf(
    '\n',
    from,
  );
  /**
   Upper bound for a same-line match (EOF when the line runs to end).
   */
  const limit = newlineAfter === (-1) ? source.length : newlineAfter;
  /**
   First comment starting at or after `from`, on this line or a later one.
   */
  const next = comments[commentsStartingBefore({
    comments,
    offset: from,
  },)];
  return (next === undefined) || (next.range[0]
    >= limit)
    ? {}
    : { value: next.value, };
}
