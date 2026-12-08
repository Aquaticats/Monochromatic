/**
 The comments one text of the crate writes: which kind of comment one place stands in, where that comment ends, and the
 `*` a block comment's continuing line may carry before its text.

 A `use` list may be written inside a comment, and such a list is read inside that comment and no further, so a reading of
 one asks this file where the comment holding it ends: a line comment ends with the comment lines that continue it, and a
 block comment ends at the characters that close it. Rust lets a block comment hold another, so a block comment ends where
 its own nesting says rather than at the first characters that close one.

 The characters a comment is written with stand in `the-crate-split-rounds-left-path-characters.ts`, and the reading that
 asks this file stands in `the-crate-split-rounds-left-entries-in-a-brace-list.ts`.
 */
import {
  BLOCK_COMMENT,
  BLOCK_COMMENT_END,
  GLOB,
  LINE_COMMENT,
  LINE_END,
} from './the-crate-split-rounds-left-path-characters.ts';

//region Which comment one place stands in

/**
 The kind of comment one place of a text stands in, whose end a reading of a list must keep to.

 `none` is the code itself. `line` is a comment that runs to the end of its line and the lines that continue it. `block` is
 a comment that ends at the characters that close it, and that may hold another block comment inside it.
 */
export type CommentKind = 'none' | 'line' | 'block';

/**
 One block comment of a text: where the characters that open it stand, and where the characters that close it stand.

 `end` is the place the closing characters begin, which is where the comment's own text ends, and it is the text's own end
 for a comment the text never closes.
 */
export type BlockCommentSpan = {
  readonly start: number;
  readonly end: number;
};

/**
 Where a block comment ends, following the block comments it holds.

 Rust lets a block comment hold another, so the first characters that close one end the innermost comment still open rather
 than the outermost one: `/* a /* b *\/ c *\/` ends at the second pair, not the first.

 @param text - the text to read

 @param open - the place the block comment's opening characters stand at

 @returns the place its closing characters stand at, and the text's end when it writes none

 @example
 ```ts
 const end = blockCommentEndOf({ text: '/* a /* b *\/ c *\/', open: 0 });
 ```
 */
export function blockCommentEndOf({
  text,
  open,
}: {
  readonly text: string;
  readonly open: number;
},): number {
  /**
   Where the reading of the comment's body has reached, and how many block comments it has opened and not closed.
   */
  const walk = {
    at: open + BLOCK_COMMENT.length,
    held: 0,
  };
  while (walk.at < text.length) {
    if (text.startsWith(
      BLOCK_COMMENT,
      walk.at,
    )) {
      walk.held += 1;
      walk.at += BLOCK_COMMENT.length;
      continue;
    }
    if (text.startsWith(
      BLOCK_COMMENT_END,
      walk.at,
    )) {
      if (walk.held === 0)
        return walk.at;
      walk.held -= 1;
      walk.at += BLOCK_COMMENT_END.length;
      continue;
    }
    walk.at += 1;
  }
  return text.length;
}

/**
 Every block comment one text writes, in the order it writes them, each ending where its own nesting says.

 The walk takes one pass over the text: a line comment is passed over whole, because a block comment's characters inside one
 open nothing, and a block comment is passed over whole, so a block comment inside another is read as that one's own text.

 @param text - the text to read

 @returns one span for each block comment, in the order the text writes them

 @example
 ```ts
 const spans = blockCommentsIn({ text: '/* one *\/ let a = 1; /* two *\/' });
 ```
 */
export function blockCommentsIn({
  text,
}: {
  readonly text: string;
},): readonly BlockCommentSpan[] {
  /**
   The spans found so far.
   */
  const spans: BlockCommentSpan[] = [];
  /**
   Where the walk has reached.
   */
  const walk = { at: 0, };
  while (walk.at < text.length) {
    if (text.startsWith(
      LINE_COMMENT,
      walk.at,
    )) {
      /**
       Where the line the comment stands on ends.
       */
      const end = text.indexOf(
        LINE_END,
        walk.at,
      );
      walk.at = end === (-1) ? text.length : end;
      continue;
    }
    if (text.startsWith(
      BLOCK_COMMENT,
      walk.at,
    )) {
      /**
       Where the block comment that opens here ends.
       */
      const end = blockCommentEndOf({
        text,
        open: walk.at,
      },);
      spans.push({
        start: walk.at,
        end,
      },);
      /**
       Where the walk goes on, which is past the characters that close the comment, and the text's own end for one it never
       closes.
       */
      walk.at = end === text.length ? text.length : end + BLOCK_COMMENT_END.length;
      continue;
    }
    walk.at += 1;
  }
  return spans;
}

/**
 Where a line comment that holds one place ends, with the comment lines that continue it.

 The caller asks this only once it has read that a line comment holds the place, so this answers where the run of comment
 lines ends and nothing about which kind of comment holds it.

 @param text - the text to read

 @param at - the place the line comment holds

 @returns where the run of comment lines ends

 @example
 ```ts
 const end = lineCommentRunEnd({ text: '// a {list,\n//   and its close};', at: 7 });
 ```
 */
function lineCommentRunEnd({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   Where the line that holds the place ends.
   */
  const firstEnd = text.indexOf(
    LINE_END,
    at,
  );
  /**
   The run's own end, from the line the place stands on.
   */
  const run = { end: firstEnd === (-1) ? text.length : firstEnd, };
  while (run.end < text.length) {
    /**
     Where the line after the run begins.
     */
    const nextStart = run.end + 1;
    /**
     Where that line ends.
     */
    const nextEnd = text.indexOf(
      LINE_END,
      nextStart,
    );
    if (!text.slice(
      nextStart,
      nextEnd === (-1) ? text.length : nextEnd,
    )
      .trimStart()
      .startsWith(LINE_COMMENT,))
      break;
    if (nextEnd === (-1)) {
      run.end = text.length;
      break;
    }
    run.end = nextEnd;
  }
  return run.end;
}

/**
 Which comment one place of a text stands in, and where that comment ends.

 A block comment is asked first, because a line comment's own characters inside one open nothing, and a place that no block
 comment holds is asked of the line it stands on.

 @param text - the text to read

 @param at - the place to ask about

 @param spans - every block comment of the text, in the order the text writes them

 @returns which kind of comment holds that place, and where that comment ends

 @example
 ```ts
 const held = commentHeldAt({ text: '/* a {list, *\/ use crate::a::B;', at: 6, spans });
 ```
 */
export function commentHeldAt({
  text,
  at,
  spans,
}: {
  readonly text: string;
  readonly at: number;
  readonly spans: readonly BlockCommentSpan[];
},): {
  readonly kind: CommentKind;
  readonly end: number
} {
  /**
   The bounds the search for the place has closed to, from the first span to one place past the last of them.
   */
  const search = {
    low: 0,
    high: spans.length,
  };
  while (search.low < search.high) {
    /**
     The place the search stands on, which is between the two bounds it holds.
     */
    const middle = Math.floor((search.low + search.high) / 2,);
    /**
     The span written at that place.
     */
    const standing = spans.at(middle,);
    if ((standing !== undefined) && (standing.start < at))
      search.low = middle + 1;
    else
      search.high = middle;
  }
  /**
   The span written last before the place, which is the only one that can hold it, and nothing when the search found no
   span before the place at all.
   */
  const before = search.low < 1 ? undefined : spans.at(search.low - 1,);
  if ((before !== undefined) && (at < before.end))
    return {
      kind: 'block',
      end: before.end,
    };
  /**
   Where the line the place stands on begins.
   */
  const lineStart = text.lastIndexOf(
    LINE_END,
    at - 1,
  ) + 1;
  if (!text.slice(
    lineStart,
    at,
  )
    .includes(LINE_COMMENT,))
    return {
      kind: 'none',
      end: text.length,
    };
  return {
    kind: 'line',
    end: lineCommentRunEnd({
      text,
      at,
    },),
  };
}

/**
 Whether the `*` at one place is the margin of a line a block comment continues, which is no entry of a list.

 A block comment's continuing lines may each begin with a `*` before the comment's own text, and only the `*` that is the
 first thing its line holds is that margin: a `*` a name or another `*` precedes stands in the comment's text.

 @param text - the text to read

 @param at - the place a `*` stands at

 @returns true when the place holds a `*` and only space stands before it on its line

 @example
 ```ts
 const margin = isTheCommentsMargin({ text: ' * ONE,', at: 1 });
 ```
 */
export function isTheCommentsMargin({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): boolean {
  if (text.charAt(at,) !== GLOB)
    return false;
  /**
   Where the line the place stands on begins.
   */
  const lineStart = text.lastIndexOf(
    LINE_END,
    at - 1,
  ) + 1;
  /**
   What the line holds before the place.
   */
  const before = text.slice(
    lineStart,
    at,
  );
  return before.trim() === '';
}

//endregion Which comment one place stands in
