//! What:
//!  The regex-free scanners the visibility readers share.
//! Why:
//!  The TypeScript modules build regular expressions around identifiers and
//!  visibilities,
//!  while the Rust port walks bytes and characters in one pass.
//!  Captured from the scanners in `native-source-folder-move-widening-the-visibility.ts`
//!  and `native-source-folder-move-a-user-in-another-folder.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const narrow = /^pub\(\s*(?:super|crate|in\s+[^)]*)\)\s+/u;
//! ```

/// Import the Rust name character test from the placement scanners.
use crate::source_placement_text_lines::is_name_character;

/// The keywords a narrow visibility may name.
const NARROW_KEYWORDS: [&str; 3] = ["super", "crate", "in"];

/// The declaration keywords whose names a visibility prefix may carry.
const DECLARATION_KEYWORDS: [&str; 9] = [
    "fn", "const", "static", "type", "struct", "enum", "trait", "union", "mod",
];

/// Whether a byte may begin a Rust identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isIdentifierStart(code: number): boolean { return code === 95 || /[A-Za-z]/.test(String.fromCharCode(code)); }
/// ```
pub fn is_identifier_start(byte: u8) -> bool {
    if byte == b'_' {
        return true;
    }
    return byte.is_ascii_alphabetic();
}

/// The end of an ASCII Rust identifier at one place,
/// or None when no identifier begins there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identifierEnd(text: string, at: number): number | undefined
/// ```
pub fn identifier_end(
    text: &str,
    at: usize,
) -> Option<usize> {
    // The text's bytes, whose ASCII identifier rules the scanner reads.
    let bytes: &[u8] = text.as_bytes();
    // The first byte, which must begin a name.
    let first: u8 = bytes.get(at).copied()?;
    if !is_identifier_start(first) {
        return None;
    }
    // Where the identifier being read stands.
    let mut cursor: usize = at + 1;
    while cursor < bytes.len() && is_name_character(bytes[cursor]) {
        cursor += 1;
    }
    return Some(cursor);
}

/// The end of one or more whitespace characters at one place,
/// or None when none stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whitespaceEnd(text: string, at: number): number | undefined
/// ```
pub fn whitespace_end(
    text: &str,
    at: usize,
) -> Option<usize> {
    // Where the whitespace run ends.
    let mut cursor: usize = at;
    // Whether at least one whitespace character was read.
    let mut saw_whitespace: bool = false;
    for character in text[at..].chars() {
        if !character.is_whitespace() {
            break;
        }
        saw_whitespace = true;
        cursor += character.len_utf8();
    }
    if !saw_whitespace {
        return None;
    }
    return Some(cursor);
}

/// Whether a byte may stand beside an identifier boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWordByte(code: number): boolean { return code === 95 || /[A-Za-z0-9]/.test(String.fromCharCode(code)); }
/// ```
pub fn is_word_byte(byte: u8) -> bool {
    return is_name_character(byte);
}

/// Whether no word byte touches the position before a match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordBoundaryBefore(text: string, at: number): boolean { return at === 0 || !/[A-Za-z0-9_]/.test(text[at - 1]); }
/// ```
pub fn word_boundary_before(
    bytes: &[u8],
    at: usize,
) -> bool {
    if at == 0 {
        return true;
    }
    return !is_word_byte(bytes[at - 1]);
}

/// Whether no word byte touches the position after a match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordBoundaryAfter(text: string, at: number): boolean { return at >= text.length || !/[A-Za-z0-9_]/.test(text[at]); }
/// ```
pub fn word_boundary_after(
    bytes: &[u8],
    at: usize,
) -> bool {
    if at >= bytes.len() {
        return true;
    }
    return !is_word_byte(bytes[at]);
}

/// Whether one text holds an identifier as a whole word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsWord(text: string, word: string): boolean { return new RegExp(`(?<![A-Za-z0-9_])${word}(?![A-Za-z0-9_])`, 'u').test(text); }
/// ```
pub fn contains_whole_word(
    text: &str,
    word: &str,
) -> bool {
    // Every place the word's own text occurs.
    for (at, _) in text.match_indices(word) {
        // The bytes around the match, which the boundaries read.
        let bytes: &[u8] = text.as_bytes();
        // Where the word's own text ends.
        let end: usize = at + word.len();
        if word_boundary_before(bytes, at) && word_boundary_after(bytes, end) {
            return true;
        }
    }
    return false;
}

/// The end of one narrow visibility `pub(...)` at one place,
/// or None when none begins there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function narrowVisibilityEnd(text: string, at: number): number | undefined
/// ```
pub fn narrow_visibility_end(
    text: &str,
    at: usize,
) -> Option<usize> {
    if !text[at..].starts_with("pub(") {
        return None;
    }
    // Where the visibility's inner text begins.
    let inside: usize = at + 4;
    // Where the inner text begins after whitespace.
    let mut cursor: usize = inside;
    if let Some(after_space) = whitespace_end(text, cursor) {
        cursor = after_space;
    }
    // Whether a narrow keyword matched and where its part ends.
    let mut matched_end: Option<usize> = None;
    for keyword in NARROW_KEYWORDS {
        if !text[cursor..].starts_with(keyword) {
            continue;
        }
        // Where the keyword's own text ends.
        let after_keyword: usize = cursor + keyword.len();
        if keyword == "in" {
            // The `in` form requires whitespace before its path.
            let Some(after_space) = whitespace_end(text, after_keyword) else {
                continue;
            };
            // Where the path stops at the closing parenthesis.
            let Some(offset) = text[after_space..].find(')') else {
                continue;
            };
            matched_end = Some(after_space + offset + 1);
            break;
        }
        if text[after_keyword..].starts_with(')') {
            matched_end = Some(after_keyword + 1);
            break;
        }
    }
    return matched_end;
}

/// The declaration text after a narrow visibility prefix and its whitespace,
/// or None when the line carries no narrow visibility.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutNarrowVisibility(line: string): string | undefined
/// ```
pub fn strip_narrow_visibility_prefix(line: &str) -> Option<&str> {
    // Where the visibility's closing parenthesis stands.
    let end: usize = narrow_visibility_end(line, 0)?;
    // Where the declaration begins after one or more whitespace characters.
    let after_space: usize = whitespace_end(line, end)?;
    return Some(&line[after_space..]);
}

/// The line with its first narrow visibility replaced by `pub(crate)`,
/// or None when the line carries none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceNarrowVisibility(line: string): string | undefined
/// ```
pub fn replace_narrow_visibility(line: &str) -> Option<String> {
    // Where the next `pub(` search begins.
    let mut search: usize = 0;
    loop {
        // Where `pub(` occurs next, when it occurs.
        let found: Option<usize> = line[search..].find("pub(");
        let at: usize = search + found?;
        if let Some(end) = narrow_visibility_end(line, at) {
            return Some(format!(
                "{}pub(crate){}",
                &line[..at],
                &line[end..]
            ));
        }
        search = at + 1;
    }
}

/// The end of one declaration modifier at one place,
/// or None when no modifier begins there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modifierEnd(text: string, at: number): number | undefined
/// ```
fn modifier_end(
    text: &str,
    at: usize,
) -> Option<usize> {
    // The simple modifier keywords.
    let simple: [&str; 3] = ["async", "unsafe", "const"];
    for keyword in simple {
        if !text[at..].starts_with(keyword) {
            continue;
        }
        // The text just after the modifier keyword.
        let after_keyword: usize = at + keyword.len();
        let after_space: usize = whitespace_end(text, after_keyword)?;
        return Some(after_space);
    }
    if !text[at..].starts_with("extern") {
        return None;
    }
    // The text just after `extern`.
    let after_keyword: usize = at + 6;
    // Where whitespace after `extern` ends.
    let after_space: usize = whitespace_end(text, after_keyword)?;
    if !text[after_space..].starts_with('"') {
        return Some(after_space);
    }
    // Where the ABI string's closing quote stands.
    let closing: Option<usize> = text[after_space + 1..].find('"');
    let quote_end: usize = after_space + 1 + closing? + 1;
    return whitespace_end(text, quote_end);
}

/// The item name a declaration text writes after its modifiers,
/// or None when no declaration keyword stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaredName(rest: string): string | undefined
/// ```
fn declared_name(rest: &str) -> Option<String> {
    // Each place reachable after zero or more modifiers.
    let mut positions: Vec<usize> = vec![0];
    // The last position a modifier walk reached.
    let mut current: usize = 0;
    while let Some(next) = modifier_end(rest, current) {
        positions.push(next);
        current = next;
    }
    // Try the greediest modifier count first, as the regular expression does.
    for position in positions.into_iter().rev() {
        for keyword in DECLARATION_KEYWORDS {
            if !rest[position..].starts_with(keyword) {
                continue;
            }
            // Where the keyword's own text ends.
            let after_keyword: usize = position + keyword.len();
            // Where the keyword's separating whitespace ends.
            let Some(after_space) = whitespace_end(rest, after_keyword) else {
                continue;
            };
            if let Some(end) = identifier_end(rest, after_space) {
                return Some(rest[after_space..end].to_string());
            }
        }
    }
    return None;
}

/// The macro name a `macro_rules!` declaration writes,
/// or None when the text declares no macro.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function macroName(rest: string): string | undefined { return /^macro_rules!\s+(?<name>[A-Za-z_][A-Za-z0-9_]*)/u.exec(rest)?.groups?.name; }
/// ```
fn macro_declared_name(rest: &str) -> Option<String> {
    if !rest.starts_with("macro_rules!") {
        return None;
    }
    // Where whitespace after the macro marker ends.
    let after_space: usize = whitespace_end(rest, "macro_rules!".len())?;
    // Where the name ends.
    let end: usize = identifier_end(rest, after_space)?;
    return Some(rest[after_space..end].to_string());
}

/// The item name one declaration text writes after its visibility,
/// or None when the text declares no named item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameOfDeclaration(rest: string): string | undefined { return between.exec(rest)?.groups?.name ?? macro.exec(rest)?.groups?.name; }
/// ```
pub fn declaration_name(rest: &str) -> Option<String> {
    if let Some(name) = declared_name(rest) {
        return Some(name);
    }
    return macro_declared_name(rest);
}
