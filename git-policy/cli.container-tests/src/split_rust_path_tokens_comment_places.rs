//! What:
//!  Which comment holds one place of a text,
//!  where that comment ends,
//!  and whether a `*` is a block comment line's margin.
//! Why:
//!  A brace list opened inside a comment ends with that comment,
//!  and a block comment's margin is no glob entry,
//!  so the list reader asks one shared comment-place reader.
//!  It uses the shared literal and comment walk of `source_placement_code_regions`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { blockCommentEndOf, commentHeldAt, isTheCommentsMargin } from './the-crate-split-rounds-left-comments-of-a-text.ts';
//! ```

/// Import the shared literal and comment piece walk and its piece types.
use crate::source_placement_code_regions::{
    NonCodeKind,
    NonCodePiece,
    non_code_pieces_in,
};
/// Import the comment markers and line ending.
use crate::split_rust_path_tokens_characters::{
    GLOB,
    LINE_END,
};
/// Import JavaScript trimming for the margin's own line check.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// The kind of comment one place of a text stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommentKind = 'none' | 'line' | 'block';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentKind {
    /// The code itself.
    None,
    /// A comment running to the end of its line and its continuing lines.
    Line,
    /// A block comment,
    /// which may hold another block comment.
    Block,
}

/// Which comment holds one place and where that comment ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommentHeld = { kind: CommentKind; end: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentHeld {
    /// The kind of comment holding the place.
    pub kind: CommentKind,
    /// Where the holding comment ends,
    /// in bytes.
    pub end: usize,
}

/// The answer for a place no comment holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noCommentHoldsIt(text: string) { return { kind: 'none', end: text.length }; }
/// ```
fn no_comment_holds_it(text: &str) -> CommentHeld {
    return CommentHeld {
        kind: CommentKind::None,
        end: text.len(),
    };
}

/// Where one block comment ends,
/// following the block comments it holds.
///
/// The shared code-region walk reads the block comment from its opening,
/// so no second nested-comment scanner stands here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// blockCommentEndOf({ text, open });
/// ```
pub fn block_comment_end_of(
    text: &str,
    open: usize,
) -> usize {
    if open >= text.len() {
        return text.len();
    }
    // The non-code pieces from the opening of the block comment.
    let pieces: Vec<NonCodePiece> = non_code_pieces_in(&text[open..]);
    return match pieces.first() {
        Some(piece) if piece.kind == NonCodeKind::Block => open + piece.end,
        _ => text.len(),
    };
}

/// Where a line comment holding one place ends,
/// with the comment lines that continue it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineCommentRunEnd({ text, pieces, index }): number {
///   let end = pieces[index]?.end ?? text.length;
///   let next = index + 1;
///   while (next < pieces.length && end < text.length) {
///     const piece = pieces[next];
///     if (piece === undefined || piece.kind !== 'line') break;
///     const gap = text.slice(end + 1, piece.start);
///     if (gap.includes('\n') || gap.trim() !== '') break;
///     end = piece.end;
///     next += 1;
///   }
///   return end;
/// }
/// ```
fn line_comment_run_end(
    text: &str,
    pieces: &[NonCodePiece],
    index: usize,
) -> usize {
    // The end of the line the standing comment occupies.
    let mut run_end: usize = match pieces.get(index) {
        Some(standing) => standing.end,
        None => text.len(),
    };
    // The index of the next piece after that line.
    let mut next: usize = index + 1;
    while next < pieces.len() && run_end < text.len() {
        // The first piece written after the line the run ends on.
        let piece: NonCodePiece = pieces[next];
        if piece.kind != NonCodeKind::Line {
            break;
        }
        // What stands between the line ending and that next piece.
        let gap: &str = text.get((run_end + 1)..piece.start).unwrap_or_default();
        if gap.contains(LINE_END) || !trim_javascript_whitespace(gap).is_empty() {
            break;
        }
        run_end = piece.end;
        next += 1;
    }
    return run_end;
}

/// The index of the piece written last before one byte place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pieceIndexBefore({ pieces, at }): number {
///   let low = 0;
///   let high = pieces.length;
///   while (low < high) {
///     const middle = Math.floor((low + high) / 2);
///     if (pieces[middle] !== undefined && pieces[middle].start < at) low = middle + 1;
///     else high = middle;
///   }
///   return low - 1;
/// }
/// ```
fn piece_index_before(
    pieces: &[NonCodePiece],
    at: usize,
) -> isize {
    // The low end of the binary search.
    let mut low: usize = 0;
    // The high end of the binary search.
    let mut high: usize = pieces.len();
    while low < high {
        // The place the search stands on.
        let middle: usize = (low + high) / 2;
        let earlier: bool = pieces
            .get(middle)
            .is_some_and(|standing| return standing.start < at);
        if earlier {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    return isize::try_from(low)
        .expect("piece index fits in isize")
        .saturating_sub(1);
}

/// Which comment holds one byte place of a text and where it ends.
///
/// `pieces` and `at` count bytes,
/// matching the shared `source_placement_code_regions` piece offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commentHeldAt({ text, at, pieces });
/// ```
pub fn comment_held_at(
    text: &str,
    at: usize,
    pieces: &[NonCodePiece],
) -> CommentHeld {
    // The index of the piece written last before the place.
    let index: isize = piece_index_before(pieces, at);
    if index < 0 {
        return no_comment_holds_it(text);
    }
    // That piece itself.
    let before: NonCodePiece = match pieces.get(usize::try_from(index).expect("index is positive"))
    {
        Some(found) => *found,
        None => return no_comment_holds_it(text),
    };
    if before.kind == NonCodeKind::Block {
        if at < before.end {
            return CommentHeld {
                kind: CommentKind::Block,
                end: before.end,
            };
        }
        return no_comment_holds_it(text);
    }
    if before.kind != NonCodeKind::Line || at >= before.end {
        return no_comment_holds_it(text);
    }
    return CommentHeld {
        kind: CommentKind::Line,
        end: line_comment_run_end(
            text,
            pieces,
            usize::try_from(index).expect("index is positive"),
        ),
    };
}

/// Whether the `*` at one byte place is a block comment line's margin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isTheCommentsMargin({ text, at });
/// ```
pub fn is_the_comments_margin(
    text: &str,
    at: usize,
) -> bool {
    let character: Option<char> = text.get(at..).and_then(|rest| return rest.chars().next());
    if character != Some(GLOB) {
        return false;
    }
    // Where the line the star stands on begins.
    let line_start: usize = match text[..at].rfind(LINE_END) {
        Some(found) => found + 1,
        None => 0,
    };
    // What the line holds before the star.
    let before: &str = text.get(line_start..at).unwrap_or_default();
    return trim_javascript_whitespace(before).is_empty();
}
