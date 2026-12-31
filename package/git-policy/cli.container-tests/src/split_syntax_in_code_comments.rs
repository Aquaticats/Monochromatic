//! What:
//!  Which kind of comment holds one place of a text,
//!  where that comment ends,
//!  and whether a `*` is a block comment's line margin.
//! Why:
//!  The split's path readers ask where a line comment run ends,
//!  which block comment holds a brace list and which `*` is only a comment margin.
//!  The captured TypeScript positions count UTF-16 code units,
//!  so this module reads text as code units and delegates piece finding to its sibling.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-comments-of-a-text.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { commentHeldAt, isTheCommentsMargin, type CommentKind } from './the-crate-split-rounds-left-comments-of-a-text.ts';
//! ```

/// Import the shared UTF-16 length helper.
/// What:
///     `utf16_len` counts UTF-16 code units,
/// the positions JavaScript strings use.
///     Its sibling `str::len` counts UTF-8 bytes,
/// which differs after any non-ASCII character.
/// Why:
///     every offset this module returns is a UTF-16 code-unit position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.length;
/// ```
use crate::module_index_text_units::utf16_len;
/// Import the piece record,
/// kind and line-feed code unit from the pieces module.
/// What:
///     `NonCodePiece` and `NonCodeKind` are the shared literal and comment record,
///     and `LINE_FEED` is the one code unit a line comment stops before.
///     A local record would force callers to convert between two shapes.
/// Why:
///     Comment-hunting walks the same pieces that `nonCodePiecesIn` returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type NonCodeKind, type NonCodePiece } from './the-crate-split-rounds-left-comments-of-a-text.ts';
/// ```
use crate::split_syntax_in_code_pieces::LINE_FEED;
/// Re-export the shared piece record and piece readers for callers of this module.
/// What:
///     these names come from the sibling pieces module that implements the same captured TypeScript file.
///     A sibling module without this re-export would make consumers know the internal split.
/// Why:
///     one public path exposes every function the captured module exports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { blockCommentEndOf, nonCodePiecesIn, type NonCodeKind, type NonCodePiece };
/// ```
pub use crate::split_syntax_in_code_pieces::{
    NonCodeKind,
    NonCodePiece,
    block_comment_end_of,
    non_code_pieces_in,
};
/// Import the shared ECMAScript trimming rule.
/// What:
///     `trim_javascript_whitespace` recognizes the ECMAScript whitespace set,
///     including U+FEFF and excluding U+0085.
///     The sibling `str::trim` uses Rust's set and would disagree on those two code points.
/// Why:
///     the captured line-comment continuation check and comment margin test call JavaScript `trim`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gap.trim() === '';
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// Code unit of an asterisk,
/// the glob entry's character and a block comment's margin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GLOB = '*';
/// ```
const GLOB: u16 = 42;

/// Which kind of comment holds one place of a text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommentKind = 'none' | 'line' | 'block';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentKind {
    /// The place is code,
    /// or inside a literal,
    /// not a comment.
    None,
    /// A line comment and the comment lines continuing it.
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
    /// The kind of comment holding the place,
    /// or `None` for code and literals.
    pub kind: CommentKind,
    /// The UTF-16 code-unit position where the holding comment ends.
    pub end: usize,
}

/// The index of the piece written last before one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pieceIndexBefore({ pieces, at }): number
/// ```
fn piece_index_before(
    pieces: &[NonCodePiece],
    at: usize,
) -> Option<usize> {
    // The closed search bounds over the pieces ordered by start.
    let mut low: usize = 0;
    let mut high: usize = pieces.len();
    while low < high {
        let middle: usize = (low + high) / 2;
        let standing: &NonCodePiece = &pieces[middle];
        if standing.start < at {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    if low == 0 {
        return None;
    }
    return Some(low - 1);
}

/// Where a line comment that holds one place ends,
/// with the comment lines continuing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineCommentRunEnd({ text, pieces, index }): number
/// ```
fn line_comment_run_end(
    text: &str,
    pieces: &[NonCodePiece],
    index: usize,
) -> usize {
    // What: `units` is the text's UTF-16 code units for the gap between two pieces.
    // Why:  the continuation gap and the comment end are both code-unit positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.length;
    // ```
    let units: Vec<u16> = text.encode_utf16().collect();
    // Where the run has reached: the comment's line end, and the next piece index.
    let mut run_end: usize = match pieces.get(index) {
        Some(standing) => standing.end,
        None => units.len(),
    };
    let mut next: usize = index + 1;
    while next < pieces.len() && run_end < units.len() {
        let piece: &NonCodePiece = &pieces[next];
        if piece.kind != NonCodeKind::Line {
            break;
        }
        // Where the gap after the line feed ends.
        let gap_start: usize = std::cmp::min(run_end + 1, units.len());
        let gap_end: usize = std::cmp::min(piece.start, units.len());
        // What: `gap` borrows the code units between the previous line and the next comment.
        // Why:  a blank or indented gap lets the line comment run continue, while code or a newline ends it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gap = text.slice(run.end + 1, piece.start);
        // ```
        let gap: &[u16] = if gap_start < gap_end {
            &units[gap_start..gap_end]
        } else {
            &[]
        };
        if gap.contains(&LINE_FEED) {
            break;
        }
        // What: `gap_text` decodes the gap for the ECMAScript trim check.
        // Why:  only whitespace between the comment lines continues the run.
        let gap_text: String = String::from_utf16_lossy(gap);
        if !trim_javascript_whitespace(&gap_text).is_empty() {
            break;
        }
        run_end = piece.end;
        next += 1;
    }
    return run_end;
}

/// Which comment holds one place of a text,
/// and where that comment ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commentHeldAt({ text, at, pieces }): { kind: CommentKind; end: number }
/// ```
pub fn comment_held_at(
    text: &str,
    at: usize,
    pieces: &[NonCodePiece],
) -> CommentHeld {
    // What: `index` is the piece index that may hold the place, or nothing before it.
    // Why:  the binary search over piece starts finds the only candidate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = pieceIndexBefore({ pieces, at });
    // ```
    let index: Option<usize> = piece_index_before(pieces, at);
    // What: `before` is that candidate piece when it exists.
    // Why:  no preceding piece means the place is code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = index < 0 ? undefined : pieces.at(index);
    // ```
    let before: Option<&NonCodePiece> = match index {
        Some(found) => pieces.get(found),
        None => None,
    };
    // What: `holding` is the candidate piece once its presence is checked.
    // Why:  every branch below reads the holding piece's kind and end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (before === undefined) return { kind: 'none', end: text.length };
    // ```
    let holding: &NonCodePiece = match before {
        Some(piece) => piece,
        None => {
            return CommentHeld {
                kind: CommentKind::None,
                end: utf16_len(text),
            };
        }
    };
    if holding.kind == NonCodeKind::Block {
        if at < holding.end {
            return CommentHeld {
                kind: CommentKind::Block,
                end: holding.end,
            };
        }
        return CommentHeld {
            kind: CommentKind::None,
            end: utf16_len(text),
        };
    }
    if holding.kind != NonCodeKind::Line || at >= holding.end {
        return CommentHeld {
            kind: CommentKind::None,
            end: utf16_len(text),
        };
    }
    // What: `found_index` is the line comment's piece index.
    // Why:  the run walk starts from that piece and reads the pieces after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lineCommentRunEnd({ text, pieces, index });
    // ```
    let found_index: usize = index.unwrap_or_default();
    return CommentHeld {
        kind: CommentKind::Line,
        end: line_comment_run_end(text, pieces, found_index),
    };
}

/// Whether the `*` at one place is the margin of a block comment's continuing line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTheCommentsMargin({ text, at }): boolean
/// ```
pub fn is_the_comments_margin(
    text: &str,
    at: usize,
) -> bool {
    // What: `units` is the text's UTF-16 code units, so the character check reads one code unit.
    // Why:  the captured check compares `charAt(at)` with the ASCII glob character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.charAt(at);
    // ```
    let units: Vec<u16> = text.encode_utf16().collect();
    if at >= units.len() || units[at] != GLOB {
        return false;
    }
    // Where the line the star stands on begins.
    let mut line_start: usize = 0;
    let mut found: Option<usize> = None;
    for position in (0..at).rev() {
        if units[position] == LINE_FEED {
            found = Some(position);
            break;
        }
    }
    if let Some(position) = found {
        line_start = position + 1;
    }
    // What: `before` is the code units before the star on its line.
    // Why:  the star is a margin only when everything before it is ECMAScript whitespace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = text.slice(lineStart, at);
    // return before.trim() === '';
    // ```
    let before: String = String::from_utf16_lossy(&units[line_start..at]);
    return trim_javascript_whitespace(&before).is_empty();
}
