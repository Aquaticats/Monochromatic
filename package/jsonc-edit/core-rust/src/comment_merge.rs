//! What:
//!  JsoncComment attachment and safe canonical emission.
//! Why:
//!  Comments are data on keys and values rather than discarded parser trivia.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function attach(existing: JsoncComment | undefined, additions: JsoncComment[]): JsoncComment | undefined;
//! ```

/// What:
///  Import the comment value and its discriminated source kind.
/// Why:
///  This module combines and emits only those parser-owned values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncComment, JsoncCommentKind } from './value';
/// ```
use crate::value::{
    JsoncComment,
    JsoncCommentKind,
};

/// What:
///  Merge one existing comment with incoming comments in source order.
/// Why:
///  The model admits one queryable comment per key or value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attach(existing: JsoncComment | undefined, additions: JsoncComment[]): JsoncComment | undefined;
/// ```
#[inline]
pub fn attach(
    existing: Option<JsoncComment>,
    additions: Vec<JsoncComment>,
) -> Option<JsoncComment> {
    // Most keys and values have no comment at all,
    // and this is asked several times for each of them.
    if additions.is_empty() {
        return existing;
    }
    return merge(existing, additions);
}

/// What:
/// Joins comments to the one that is there already,
/// in their order.
/// Why:
/// It stands apart from the question whether there is any comment,
/// so that this question costs next to nothing where it is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function merge(existing: JsoncComment | undefined, additions: JsoncComment[]): JsoncComment | undefined;
/// ```
fn merge(
    existing: Option<JsoncComment>,
    additions: Vec<JsoncComment>,
) -> Option<JsoncComment> {
    // What: `Option` is a present/absent wrapper; a mutable local receives each merge.
    // Why: We keep input order without requiring a recursive fold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current: JsoncComment | undefined = existing;
    // ```
    let mut current = existing;
    for next in additions {
        // What: `if let Some` extracts a present comment; `None` stays absent.
        // Why: The first attached comment retains its original source kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // current = current ? merge(current, next) : next;
        // ```
        current = if let Some(previous) = current {
            let kind = if previous.kind == next.kind {
                previous.kind
            } else {
                JsoncCommentKind::Mixed
            };
            // What: `push_str` adds to the end of the text that is there already.
            // Why: A long explanation is hundreds of comments below each other,
            //      and a new text for each of them would copy all earlier lines every time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lines.push(next.text); // joined once at the end
            // ```
            let mut text = previous.text;
            text.push('\n');
            text.push_str(&next.text);
            // `Some` wraps a newly merged value so following iterations can attach again.
            Some(JsoncComment {
                kind,
                text,
            })
        } else {
            Some(next)
        };
    }
    // What: An explicit return hands the caller the optional attachment.
    // Why: Keep ownership and control flow clear at the module seam.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return current;
    // ```
    return current;
}

/// What:
///  Check whether a comment body fits after a value on one line.
/// Why:
///  A multi-line comment must be moved before the value during emission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function singleLine(comment: JsoncComment): boolean { return !comment.text.includes('\n'); }
/// ```
pub fn single_line(comment: &JsoncComment) -> bool {
    // What: Test for every line terminator, not just LF.
    // Why: A `//` comment ends at CR, LF or CRLF, so a body carrying a bare CR cannot be emitted
    //      in trailing form: the comment would end early and the rest of the body would be parsed
    //      as code. Fuzzing found exactly that as an emission the parser then rejected.
    return !comment.text.contains('\n') && !comment.text.contains('\r');
}

/// What:
/// Writes a comment on its own lines in front of a node.
/// `pad` is the indentation of these lines,
/// and `out` is the document written so far,
/// lent so that this can add to it.
/// Why:
/// The text goes straight into the document,
/// because a text of its own for every comment would be copied once more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leading(comment: JsoncComment, pad: string, out: string[]): void;
/// ```
pub fn leading(
    comment: &JsoncComment,
    pad: &str,
    out: &mut String,
) {
    // A block comment may hold every kind of line end as it is,
    // while a `//` line ends at each of them.
    // A body that only has LF keeps one `//` line for each of its lines.
    let has_carriage_return = comment.text.contains('\r');
    let wants_block = comment.kind == JsoncCommentKind::Block || has_carriage_return;
    if wants_block && !comment.text.contains("*/") {
        out.push_str(pad);
        out.push_str("/*");
        out.push_str(&comment.text);
        out.push_str("*/\n");
        return;
    }
    // What: `normalized` is declared here and gets its value only in the branch that needs it;
    //       `&normalized` lends that text, and `&comment.text` lends the original.
    // Why: CRLF has to count as one line end,
    //      or it would leave an empty comment line between two lines.
    //      Most comments have no CR, and they are not copied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = hasCarriageReturn ? comment.text.replaceAll('\r\n', '\n') : comment.text;
    // ```
    let normalized: String;
    let text: &str = if has_carriage_return {
        normalized = comment.text.replace("\r\n", "\n");
        &normalized
    } else {
        &comment.text
    };
    // Splitting at a lone CR loses that character,
    // but a `//` line with a CR in it would end early and break the document.
    for line in text.split(['\n', '\r']) {
        out.push_str(pad);
        out.push_str("//");
        out.push_str(line);
        out.push('\n');
    }
}

/// What:
/// Writes a comment of one line behind a value.
/// Why:
/// `//` needs no closing mark,
/// so the text may hold `*/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trailing(comment: JsoncComment, out: string[]): void { out.push('//', comment.text); }
/// ```
pub fn trailing(
    comment: &JsoncComment,
    out: &mut String,
) {
    out.push_str("//");
    out.push_str(&comment.text);
}
