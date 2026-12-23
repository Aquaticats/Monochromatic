//! What:
//!  The small linear string matchers the source-move path rewrites use instead of regular expressions.
//! Why:
//!  The crate has no regular-expression dependency,
//!  and every pattern here is one literal between fixed-width boundary checks or one delimited token scan,
//!  so one byte pass preserves every untouched literal and attribute byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { escapeForRegExp } from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
//! ```

/// Import the name-character predicate the shared scanner defines.
use crate::crate_loop_source_characters::is_name_code;
/// Import UTF-16 length for JavaScript's string length comparisons.
use crate::module_index_text_units::utf16_len;

/// The byte of a reverse solidus,
/// which escapes a regular-expression symbol.
const REVERSE_SOLIDUS: u8 = b'\\';
/// The pattern-syntax characters the TypeScript escape helper escapes.
const REGEXP_SYNTAX: &[u8] = b"$()*+.?[\\]^{|}";

/// Escape every regular-expression syntax character as the TypeScript helper does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// escapeForRegExp({ text });
/// ```
pub fn escape_for_reg_exp(text: &str) -> String {
    // The escaped text built one character at a time.
    let mut escaped: String = String::new();
    for character in text.chars() {
        if character.is_ascii() && REGEXP_SYNTAX.contains(&(character as u8)) {
            escaped.push(REVERSE_SOLIDUS as char);
        }
        escaped.push(character);
    }
    return escaped;
}

/// Whether one byte may stand in a Rust name,
/// matching the ASCII class `[A-Za-z0-9_]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNameByte(byte: number): boolean
/// ```
fn is_name_byte(byte: u8) -> bool {
    return is_name_code(u32::from(byte));
}

/// The lookbehind character class one whole-path search applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeRule = 'name' | 'colon' | 'folderSpelling' | 'wholeRewrite';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BeforeRule {
    /// `(?<![A-Za-z0-9_])`
    Name,
    /// `(?<![A-Za-z0-9_:])`
    Colon,
    /// `(?<![A-Za-z0-9_/.-])`
    FolderSpelling,
    /// `(?<![A-Za-z0-9_-])`
    WholeRewrite,
}

/// The lookahead character class one whole-path search applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AfterRule = 'none' | 'name' | 'wholeRewrite';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AfterRule {
    /// No lookahead.
    None,
    /// `(?![A-Za-z0-9_])`
    Name,
    /// `(?![A-Za-z0-9_*-])`
    WholeRewrite,
}

/// What:
///  `blocked_before` says whether one previous byte blocks a match under the named rule,
///  such as a name byte or a colon.
/// Why:
///  a match inside a longer name or after a colon is not the path the move renames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /(?<![A-Za-z0-9_])/.test(before);
/// ```
fn blocked_before(
    bytes: &[u8],
    at: usize,
    rule: BeforeRule,
) -> bool {
    if at == 0 {
        return false;
    }
    let before: u8 = bytes[at - 1];
    return match rule {
        BeforeRule::Name => is_name_byte(before),
        BeforeRule::Colon => is_name_byte(before) || (before == b':'),
        BeforeRule::FolderSpelling => {
            is_name_byte(before) || (before == b'-') || (before == b'/') || (before == b'.')
        }
        BeforeRule::WholeRewrite => is_name_byte(before) || (before == b'-'),
    };
}

/// What:
///  `blocked_after` says whether one following byte blocks a match under the named rule,
///  such as a name byte or a star in a glob.
/// Why:
///  a match that continues into a longer name or glob is not the path the move renames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /(?![A-Za-z0-9_])/.test(after);
/// ```
fn blocked_after(
    bytes: &[u8],
    after: usize,
    rule: AfterRule,
) -> bool {
    let next: Option<&u8> = bytes.get(after);
    return match rule {
        AfterRule::None => false,
        AfterRule::Name => next.is_some_and(|byte| return is_name_byte(*byte)),
        AfterRule::WholeRewrite => next.is_some_and(|byte| {
            return is_name_byte(*byte) || (*byte == b'*') || (*byte == b'-');
        }),
    };
}

/// What:
///  `inside_a_quoted_literal` says whether one byte offset stands inside a double-quoted literal,
///  by counting the quotes before it.
/// Why:
///  the scan can skip a quoted path when the rule asks it to leave prose alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quotes = bytes.slice(0, at).filter((b) => b === 0x22).length; quotes % 2 === 1;
/// ```
fn inside_a_quoted_literal(
    bytes: &[u8],
    at: usize,
) -> bool {
    let mut quotes: usize = 0;
    for byte in &bytes[..at] {
        if *byte == b'"' {
            quotes += 1;
        }
    }
    return quotes % 2 == 1;
}

/// Replace every matched literal with `to`,
/// checking the named boundary classes and optionally skipping quoted matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(new RegExp(guard + escape(from) + tail, 'gu'), stand);
/// ```
pub(crate) fn replace_matches(
    text: &str,
    from: &str,
    to: &str,
    before: BeforeRule,
    after_rule: AfterRule,
    skip_quoted: bool,
) -> String {
    if from.is_empty() {
        return text.to_string();
    }
    let bytes: &[u8] = text.as_bytes();
    let needle: &[u8] = from.as_bytes();
    let mut out: String = String::new();
    let mut copy_from: usize = 0;
    let mut at: usize = 0;
    while at + needle.len() <= bytes.len() {
        if &bytes[at..at + needle.len()] != needle || blocked_before(bytes, at, before) {
            at += 1;
            continue;
        }
        let end: usize = at + needle.len();
        if blocked_after(bytes, end, after_rule) {
            at += 1;
            continue;
        }
        if skip_quoted && inside_a_quoted_literal(bytes, at) {
            at = end;
            continue;
        }
        out.push_str(&text[copy_from..at]);
        out.push_str(to);
        at = end;
        copy_from = end;
    }
    out.push_str(&text[copy_from..]);
    return out;
}

/// Whether one whole occurrence of `needle` stands in `text` under the named boundary rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new RegExp(guard + escape(needle) + tail, 'u').test(text);
/// ```
pub(crate) fn contains_whole_occurrence(
    text: &str,
    needle: &str,
    before: BeforeRule,
    after_rule: AfterRule,
) -> bool {
    if needle.is_empty() {
        return true;
    }
    let bytes: &[u8] = text.as_bytes();
    let wanted: &[u8] = needle.as_bytes();
    let mut at: usize = 0;
    while at + wanted.len() <= bytes.len() {
        if &bytes[at..at + wanted.len()] == wanted
            && !blocked_before(bytes, at, before)
            && !blocked_after(bytes, at + wanted.len(), after_rule)
        {
            return true;
        }
        at += 1;
    }
    return false;
}

/// Replace one literal text everywhere it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(from, to);
/// ```
pub(crate) fn replace_all_literal(
    text: &str,
    from: &str,
    to: &str,
) -> String {
    if from.is_empty() {
        return text.to_string();
    }
    return text.replace(from, to);
}

/// Whether `needle` begins at one byte offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.startsWith(needle, at);
/// ```
pub(crate) fn starts_with_at(
    text: &str,
    at: usize,
    needle: &str,
) -> bool {
    return text
        .as_bytes()
        .get(at..at + needle.len())
        .is_some_and(|slice| return slice == needle.as_bytes());
}

/// Whether one character is JavaScript's `\s` whitespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /\s/u.test(character);
/// ```
pub(crate) fn is_js_whitespace(character: char) -> bool {
    return character.is_whitespace() || (character == '\u{feff}');
}

/// The byte position just after the JavaScript `\s*` run at one offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterSpaces(text, at): number
/// ```
pub(crate) fn after_js_spaces(
    text: &str,
    at: usize,
) -> usize {
    let mut cursor: usize = at;
    for character in text[at..].chars() {
        if !is_js_whitespace(character) {
            break;
        }
        cursor += character.len_utf8();
    }
    return cursor;
}

/// Compare two paths' lengths in UTF-16 units,
/// as JavaScript `.length` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// left.length - right.length;
/// ```
pub(crate) fn compare_lengths_longest_first(
    left: &str,
    right: &str,
) -> std::cmp::Ordering {
    return utf16_len(right).cmp(&utf16_len(left));
}

/// Sort path rewrites by decreasing old-path length,
/// keeping input order on equal lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rewrites.toSorted((left, right) => right.from.length - left.from.length);
/// ```
pub(crate) fn sort_longest_first(rewrites: &mut [crate::source_move_path_types::PathRewrite]) {
    rewrites.sort_by(|left, right| {
        return compare_lengths_longest_first(&left.from, &right.from);
    });
}
