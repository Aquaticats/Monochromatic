//! Single-atom operand wrapping for the dialect porter.
//!
//! The dialect's `|` and `&` take single-atom operands,
//!  so multi-atom branches are wrapped in `(?:...)` at every nesting level.
//!  Split out of the `dialectport` bin to satisfy the max-lines budget.

/// Imports the character-class span,
///  group-span,
///  whole-character,
///  group-prefix,
///  and top-level-split helpers shared with the porter.
use crate::port::{
    class_end,
    group_inner_start,
    matching_close,
    next_char,
    split_top_level,
};

/// Returns the index just past one atom and its optional single quantifier.
///
/// What:
///  consumes an escape,
///  class,
///  group,
///  complement,
///  or literal,
///  then an optional `?` or `{...}`.
///  Why:
///  `is_single_atom` needs the extent of the first postfix unit to decide
/// whether a whole fragment is exactly one atom.
fn unit_end(
    b: &[u8],
    start: usize,
) -> usize {
    let mut i = start;
    match b.get(i) {
        Some(b'\\') => i += if i + 1 < b.len() { 2 } else { 1 },
        Some(b'[') => i = class_end(b, i),
        // What:    an unmatched group extends to the end of the string.
        // Why:     matching_close now reports no closing bracket instead of a bogus last index.
        Some(b'(') => {
            i = match matching_close(b, i) {
                Some(close) => close + 1,
                None => b.len(),
            };
        }
        Some(b'~') if b.get(i + 1) == Some(&b'(') => {
            i = match matching_close(b, i + 1) {
                Some(close) => close + 1,
                None => b.len(),
            };
        }
        Some(_) => i += 1,
        None => return i,
    }
    match b.get(i) {
        Some(b'?') => i += 1,
        Some(b'{') => {
            if let Some(rel) = b[i..].iter().position(|&x| return x == b'}') {
                i += rel + 1;
            }
        }
        _ => {}
    }
    return i;
}

/// Reports whether `s` is exactly one atom (with optional quantifier).
///
/// What:
///  true when the first postfix unit spans the whole string.
///  Why:
///  an operand of `|` or `&` must be a single atom;
///  a fragment that already is one needs no `(?:...)` wrapper,
/// keeping the ported rule readable.
fn is_single_atom(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let b = s.as_bytes();
    return unit_end(b, 0) == b.len();
}

/// Re-emits a concatenation,
///  wrapping the alternations inside its groups and complements.
///
/// What:
///  copies escapes and classes verbatim and recurses into each `(?:...)` group and
/// `~(...)` complement with `wrap_alternation`.
///  Why:
///  branch wrapping must reach every nesting level,
///  not just the top.
fn process_seq(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'\\' {
            // What:    copy the backslash and the whole character it escapes.
            // Why:     a byte pushed as a char turned a non-ASCII escape into a Latin-1 mis-decode.
            out.push('\\');
            if i + 1 < b.len() {
                let (escaped, next) = next_char(s, i + 1);
                out.push(escaped);
                i = next;
            } else {
                i += 1;
            }
        } else if c == b'[' {
            let end = class_end(b, i);
            out.push_str(&s[i..end]);
            i = end;
        } else if c == b'~' && b.get(i + 1) == Some(&b'(') {
            // What:    copy an unmatched complement open literally instead of slicing to a bogus close.
            // Why:     matching_close returned the last byte's index when the group never closed.
            let Some(close) = matching_close(b, i + 1) else {
                out.push('~');
                i += 1;
                continue;
            };
            out.push_str("~(");
            out.push_str(&wrap_alternation(&s[i + 2..close]));
            out.push(')');
            i = close + 1;
        } else if c == b'(' {
            // What:    copy an unmatched group open literally instead of slicing to a bogus close.
            // Why:     matching_close returned the last byte's index when the group never closed.
            let Some(close) = matching_close(b, i) else {
                out.push('(');
                i += 1;
                continue;
            };
            let inner = group_inner_start(b, i);
            out.push_str(&s[i..inner]);
            out.push_str(&wrap_alternation(&s[inner..close]));
            out.push(')');
            i = close + 1;
        } else {
            // What:    copy one whole character at a time.
            // Why:     pushing one byte as a char corrupted every non-ASCII character.
            let (ch, next) = next_char(s, i);
            out.push(ch);
            i = next;
        }
    }
    return out;
}

/// Wraps each multi-atom `|` branch of a fragment in a non-capturing group.
///
/// What:
///  splits on top-level `|`;
///  a lone branch is re-emitted,
///  otherwise each branch that is not already a single atom is wrapped in `(?:...)`.
///  Why:
///  the dialect's `|` takes single-atom operands,
///  and wrapping only where required keeps the output minimal.
pub(crate) fn wrap_alternation(s: &str) -> String {
    let branches = split_top_level(s, b'|');
    if branches.len() == 1 {
        return process_seq(&branches[0]);
    }
    let wrapped: Vec<String> = branches
        .iter()
        .map(|branch| {
            let seq = process_seq(branch);
            if is_single_atom(&seq) {
                return seq;
            }
            return format!("(?:{seq})");
        })
        .collect();
    return wrapped.join("|");
}

/// Wraps one `&` operand so it is a single atom.
///
/// What:
///  a complement is already an atom;
///  anything else is wrapped in `(?:...)` unless it already is a single atom.
///  Why:
///  the dialect's `&` requires single-atom operands.
pub(crate) fn wrap_operand(body: &str) -> String {
    let expr = wrap_alternation(body);
    if body.trim_start().starts_with('~') {
        return expr;
    }
    if is_single_atom(&expr) {
        return expr;
    }
    return format!("(?:{expr})");
}
