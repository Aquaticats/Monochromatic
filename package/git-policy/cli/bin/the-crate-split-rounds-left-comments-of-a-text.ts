/**
 The comments one text of the crate writes: which kind of comment one place stands in, where that comment ends, and the
 `*` a block comment's continuing line may carry before its text.

 A `use` list may be written inside a comment, and such a list is read inside that comment and no further, so a reading of
 one asks this file where the comment holding it ends: a line comment ends with the comment lines that continue it, and a
 block comment ends at the characters that close it. Rust lets a block comment hold another, so a block comment ends where
 its own nesting says rather than at the first characters that close one.

 A comment marker a literal writes opens no comment of either kind, so the walk here takes turns with the reader of
 literals in `the-crate-split-loops-source-literals.ts`: at each place it asks which of the two begins there, a literal or a
 comment, and the one it finds is passed over whole, so a quote inside a comment opens no literal and a marker inside a
 literal opens no comment.

 The characters a comment is written with stand in `the-crate-split-rounds-left-path-characters.ts`, and the reading that
 asks this file stands in `the-crate-split-rounds-left-entries-in-a-brace-list.ts`.
 */
import { afterLiteral, } from './the-crate-split-loops-source-literals.ts';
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
 What one piece of a text that is not code is: a literal, a line comment, or a block comment.
 */
export type NonCodeKind = 'literal' | 'line' | 'block';

/**
 One piece of a text that is not code: where it stands, where its own text ends, and where the text goes on after it.

 `end` is where the piece's own text ends: a block comment's closing characters begin there, a line comment's line ends
 there, and a literal's closing quote stands there. `after` is where the reading goes on, which is past a block comment's
 closing characters and the same place as `end` for the other two. A piece the text never closes ends at the text's own end.
 */
export type NonCodePiece = {
  readonly kind: NonCodeKind;
  readonly start: number;
  readonly end: number;
  readonly after: number;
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
 Every piece of one text that is not code, in the order the text writes them: its literals, its line comments and its block
 comments.

 The walk takes one pass over the text and asks each place which of the two readers begins there. A piece is then passed over
 whole, so the two readers take turns as Rust's own tokens do: a quote inside a comment opens no literal, a comment marker
 inside a literal opens no comment, and a block comment inside another is the outer one's own text.

 @param text - the text to read

 @returns one piece for each literal and each comment, in the order the text writes them

 @example
 ```ts
 const pieces = nonCodePiecesIn({ text: 'let s = "/*"; /* one *\/ // two' });
 ```
 */
export function nonCodePiecesIn({
  text,
}: {
  readonly text: string;
},): readonly NonCodePiece[] {
  /**
   The pieces found so far.
   */
  const pieces: NonCodePiece[] = [];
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
      /**
       Where that line ends, and the text's own end when no line break follows it.
       */
      const lineEnd = end === (-1) ? text.length : end;
      pieces.push({
        kind: 'line',
        start: walk.at,
        end: lineEnd,
        after: lineEnd,
      },);
      walk.at = lineEnd;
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
      /**
       Where the walk goes on, which is past the characters that close the comment, and the text's own end for one it never
       closes.
       */
      const after = end === text.length ? text.length : end + BLOCK_COMMENT_END.length;
      pieces.push({
        kind: 'block',
        start: walk.at,
        end,
        after,
      },);
      walk.at = after;
      continue;
    }
    /**
     The place after the literal that begins here, and nothing when no literal begins here.
     */
    const literal = afterLiteral({
      text,
      at: walk.at,
    },);
    if (literal.after !== undefined) {
      pieces.push({
        kind: 'literal',
        start: walk.at,
        end: literal.after,
        after: literal.after,
      },);
      walk.at = literal.after;
      continue;
    }
    walk.at += 1;
  }
  return pieces;
}

/**
 Where a line comment that holds one place ends, with the comment lines that continue it.

 A line continues the run when the first thing the line holds is a line comment of its own: a `//` a literal writes is no
 comment, so it continues nothing.

 @param text - the text to read

 @param pieces - every piece of the text that is not code, in the order the text writes them

 @param index - the index of the line comment the place stands in

 @returns where the run of comment lines ends

 @example
 ```ts
 const end = lineCommentRunEnd({ text: '// a {list,\n//   and its close};', pieces, index: 0 });
 ```
 */
function lineCommentRunEnd({
  text,
  pieces,
  index,
}: {
  readonly text: string;
  readonly pieces: readonly NonCodePiece[];
  readonly index: number;
},): number {
  /**
   The line comment the place stands in.
   */
  const standing = pieces.at(index,);
  /**
   Where the run has reached: the end of that comment's line, and the piece the text writes after it.
   */
  const run = {
    end: standing === undefined ? text.length : standing.end,
    next: index + 1,
  };
  while ((run.next < pieces.length) && (run.end < text.length)) {
    /**
     The first piece the text writes after the line the run ends on.
     */
    const piece = pieces.at(run.next,);
    if (piece === undefined)
      break;
    /**
     What stands between the line's own start and that piece, which is space when the line begins with the comment.
     */
    const gap = text.slice(
      run.end + 1,
      piece.start,
    );
    if (piece.kind !== 'line')
      break;
    if (gap.includes(LINE_END,))
      break;
    if (gap.trim() !== '')
      break;
    run.end = piece.end;
    run.next += 1;
  }
  return run.end;
}

/**
 The answer for a place no comment holds: no comment of either kind, and the text's own end as the place the reading of a
 list goes no further than.

 A place inside a literal is such a place, because a comment marker a literal writes opens no comment.

 @param text - the text to read

 @returns no kind of comment, and the text's end

 @example
 ```ts
 const none = noCommentHoldsIt({ text: 'use crate::a::B;' });
 ```
 */
function noCommentHoldsIt({ text, }: {
  readonly text: string;
},): {
  readonly kind: CommentKind;
  readonly end: number
} {
  return {
    kind: 'none',
    end: text.length,
  };
}

/**
 The index of the piece written last before one place, which is the only piece that can hold it.

 @param pieces - every piece of the text that is not code, in the order the text writes them

 @param at - the place to ask about

 @returns that piece's index, and -1 when no piece stands before the place
 */
function pieceIndexBefore({
  pieces,
  at,
}: {
  readonly pieces: readonly NonCodePiece[];
  readonly at: number;
},): number {
  /**
   The bounds the search for the place has closed to, from the first piece to one place past the last of them.
   */
  const search = {
    low: 0,
    high: pieces.length,
  };
  while (search.low < search.high) {
    /**
     The place the search stands on, which is between the two bounds it holds.
     */
    const middle = Math.floor((search.low + search.high) / 2,);
    /**
     The piece written at that place.
     */
    const standing = pieces.at(middle,);
    if ((standing !== undefined) && (standing.start < at))
      search.low = middle + 1;
    else
      search.high = middle;
  }
  return search.low - 1;
}

/**
 Which comment one place of a text stands in, and where that comment ends.

 A block comment is asked first, because a line comment's own characters inside one open nothing, and a place that no block
 comment holds is asked of the line it stands on: a `//` a literal writes opens no comment, so only a line comment the walk
 found counts.

 @param text - the text to read

 @param at - the place to ask about

 @param pieces - every piece of the text that is not code, in the order the text writes them

 @returns which kind of comment holds that place, and where that comment ends

 @example
 ```ts
 const held = commentHeldAt({ text: '/* a {list, *\/ use crate::a::B;', at: 6, pieces });
 ```
 */
export function commentHeldAt({
  text,
  at,
  pieces,
}: {
  readonly text: string;
  readonly at: number;
  readonly pieces: readonly NonCodePiece[];
},): {
  readonly kind: CommentKind;
  readonly end: number
} {
  /**
   The index of the piece written last before the place, which is the only one that can hold it.
   */
  const index = pieceIndexBefore({
    pieces,
    at,
  },);
  /**
   That piece itself.
   */
  const before = index < 0 ? undefined : pieces.at(index,);
  if (before === undefined)
    return noCommentHoldsIt({ text, },);
  if (before.kind === 'block')
    return at < before.end ? {
      kind: 'block',
      end: before.end,
    } : noCommentHoldsIt({ text, },);
  if ((before.kind !== 'line') || (at >= before.end))
    return noCommentHoldsIt({ text, },);
  return {
    kind: 'line',
    end: lineCommentRunEnd({
      text,
      pieces,
      index,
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
