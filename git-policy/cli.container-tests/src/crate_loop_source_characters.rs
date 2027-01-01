//! What:
//!  The character readers the crate-loop scan steps over a Rust source text with:
//!  code points,
//!  name characters,
//!  blanks,
//!  comments,
//!  names,
//!  separators and path chains.
//! Why:
//!  Every other module of this crate-loop port compares against the same named
//!  constants and steps through text one character at a time,
//!  so one reader serves the whole walk and no regular expression can backtrack.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-source-characters.ts
//! ```

/// What:
///  `LINE_FEED` is the code point of the newline character (10).
/// Why:
///  `after_line_comment_chars` stops at it and `is_blank` treats it as a blank,
///  so a line comment ends where the line ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '\n'.charCodeAt(0);
/// ```
const LINE_FEED: u32 = 10;
/// What:
///  `CARRIAGE_RETURN` is the code point of `\r` (13),
///  which a file from another system ends a line with.
/// Why:
///  `is_blank` counts it as a blank too,
///  so a file with `\r\n` lines does not leave a stray character before a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '\r'.charCodeAt(0);
/// ```
const CARRIAGE_RETURN: u32 = 13;
/// What:
///  `SPACE` is the code point of the space character (32).
/// Why:
///  `is_blank` skips it between tokens of a path or a `mod` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ' '.charCodeAt(0);
/// ```
const SPACE: u32 = 32;
/// What:
///  `TAB` is the code point of the tab character (9).
/// Why:
///  `is_blank` skips it,
///  so indented lines and tab-separated tokens read alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '\t'.charCodeAt(0);
/// ```
const TAB: u32 = 9;
/// What:
///  `SOLIDUS` is the code point of `/` (47).
/// Why:
///  `after_blanks_chars` recognises a comment start as a solidus followed by a solidus or an asterisk,
///  and `after_block_comment_chars` counts `/*` and `*/` from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '/'.charCodeAt(0);
/// ```
const SOLIDUS: u32 = 47;
/// What:
///  `ASTERISK` is the code point of `*` (42).
/// Why:
///  `after_block_comment_chars` opens a nested block comment on a solidus before it
///  and closes one on it before a solidus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '*'.charCodeAt(0);
/// ```
const ASTERISK: u32 = 42;
/// What:
///  `DOUBLE_QUOTE` is the code point of `"` (34),
///  which opens a string literal.
/// Why:
///  the literal module re-exports it as `DOUBLE_QUOTE_CODE` so the scanner checks for a string literal start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '"'.charCodeAt(0);
/// ```
const DOUBLE_QUOTE: u32 = 34;
/// What:
///  `SINGLE_QUOTE` is the code point of `'` (39),
///  which opens a character literal or a lifetime.
/// Why:
///  the literal module re-exports it as `SINGLE_QUOTE_CODE` so one quote can stand for either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// "'".charCodeAt(0);
/// ```
const SINGLE_QUOTE: u32 = 39;
/// What:
///  `REVERSE_SOLIDUS` is the code point of `\` (92),
///  which escapes the next character.
/// Why:
///  the literal module re-exports it so its quote reader skips an escaped quote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '\\'.charCodeAt(0);
/// ```
const REVERSE_SOLIDUS: u32 = 92;
/// What:
///  `COLON` is the code point of `:` (58).
/// Why:
///  `starts_a_separator_chars` reads a path separator as two colons in a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ':'.charCodeAt(0);
/// ```
const COLON: u32 = 58;
/// What:
///  `LOWERCASE_R` is the code point of `r` (114),
///  which opens a raw string.
/// Why:
///  the literal module re-exports it so `after_literal_chars` recognises `r#"..."#`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'r'.charCodeAt(0);
/// ```
const LOWERCASE_R: u32 = 114;
/// What:
///  `LOWERCASE_B` is the code point of `b` (98),
///  which prefixes a byte string or byte character.
/// Why:
///  the literal module re-exports it so `after_literal_chars` recognises `b"..."` and `b'x'`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'b'.charCodeAt(0);
/// ```
const LOWERCASE_B: u32 = 98;
/// What:
///  `UNDERSCORE` is the code point of `_` (95),
///  which may stand in a Rust name.
/// Why:
///  `is_name_code` accepts it inside a name and `starts_a_name` accepts it as a name's first character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '_'.charCodeAt(0);
/// ```
const UNDERSCORE: u32 = 95;
/// What:
///  `FIRST_DIGIT` is the code point of `0` (48),
///  the first digit.
/// Why:
///  `is_name_code` accepts the range `FIRST_DIGIT..=LAST_DIGIT` inside a name but `starts_a_name` does not start one there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '0'.charCodeAt(0);
/// ```
const FIRST_DIGIT: u32 = 48;
/// What:
///  `LAST_DIGIT` is the code point of `9` (57),
///  the last digit.
/// Why:
///  it closes the digit range `is_name_code` accepts after a name's first character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '9'.charCodeAt(0);
/// ```
const LAST_DIGIT: u32 = 57;
/// What:
///  `FIRST_LOWERCASE` is the code point of `a` (97),
///  the first lowercase letter.
/// Why:
///  `is_name_code` and `starts_a_name` accept the lowercase range from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'a'.charCodeAt(0);
/// ```
const FIRST_LOWERCASE: u32 = 97;
/// What:
///  `LAST_LOWERCASE` is the code point of `z` (122),
///  the last lowercase letter.
/// Why:
///  it closes the lowercase letter range both name checks accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'z'.charCodeAt(0);
/// ```
const LAST_LOWERCASE: u32 = 122;
/// What:
///  `FIRST_UPPERCASE` is the code point of `A` (65),
///  the first uppercase letter.
/// Why:
///  `is_name_code` and `starts_a_name` accept the uppercase range from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'A'.charCodeAt(0);
/// ```
const FIRST_UPPERCASE: u32 = 65;
/// What:
///  `LAST_UPPERCASE` is the code point of `Z` (90),
///  the last uppercase letter.
/// Why:
///  it closes the uppercase letter range both name checks accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'Z'.charCodeAt(0);
/// ```
const LAST_UPPERCASE: u32 = 90;
/// What:
///  `PAST_THE_END` is the value `char_at` answers for an index at or past either end of the text.
/// Why:
///  it is not a character either,
///  so a step that reads one place too far sees no match rather than a panic;
///  no `if` on the length is needed at each read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.codePointAt(at) ?? 0;
/// ```
const PAST_THE_END: u32 = 0;

/// Characters of one text as indexed code points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const characters = Array.from(text);
/// ```
pub(crate) fn characters_of(text: &str) -> Vec<char> {
    return text.chars().collect();
}

/// Code point at one character index,
/// and zero past either end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeAt(text: string, at: number): number { return text.codePointAt(at) ?? 0; }
/// ```
pub(crate) fn char_at(
    chars: &[char],
    at: usize,
) -> u32 {
    return match chars.get(at) {
        Some(character) => *character as u32,
        None => PAST_THE_END,
    };
}

/// Code point at one character index of a text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// codeAt({ text, at });
/// ```
pub fn code_at(
    text: &str,
    at: usize,
) -> u32 {
    let chars: Vec<char> = characters_of(text);
    return char_at(&chars, at);
}

/// Whether a code point may stand in a Rust name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isNameCode(code);
/// ```
pub fn is_name_code(code: u32) -> bool {
    if (code == UNDERSCORE) || (FIRST_DIGIT..=LAST_DIGIT).contains(&code) {
        return true;
    }
    if (FIRST_LOWERCASE..=LAST_LOWERCASE).contains(&code) {
        return true;
    }
    return (FIRST_UPPERCASE..=LAST_UPPERCASE).contains(&code);
}

/// Whether a code point may begin a Rust name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startsAName(code);
/// ```
pub fn starts_a_name(code: u32) -> bool {
    return (FIRST_LOWERCASE..=LAST_LOWERCASE).contains(&code)
        || (FIRST_UPPERCASE..=LAST_UPPERCASE).contains(&code)
        || (code == UNDERSCORE);
}

/// Whether a code point is a space,
/// a tab or a line ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isBlank(code);
/// ```
pub fn is_blank(code: u32) -> bool {
    return (code == SPACE) || (code == TAB) || (code == LINE_FEED) || (code == CARRIAGE_RETURN);
}

/// What:
///  answer the index just past a line comment that begins at `at`,
///  which is the newline or the text's length.
/// Why:
///  `after_blanks_chars` skips what stands after `//` in one step,
///  so a path written inside a comment is not read as a use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.indexOf('\n', at);
/// ```
pub(crate) fn after_line_comment_chars(
    chars: &[char],
    at: usize,
) -> usize {
    let mut index: usize = at;
    while (index < chars.len()) && (char_at(chars, index) != LINE_FEED) {
        index += 1;
    }
    return index;
}

/// The place after one line comment,
/// or the text's length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterLineComment({ text, at });
/// ```
pub fn after_line_comment(
    text: &str,
    at: usize,
) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_line_comment_chars(&chars, at);
}

/// What:
///  answer the index just past a block comment that begins at `at`,
///  counting nested `/*` and `*/` pairs so an inner comment does not end the outer one,
///  or the text's length when the comment is unclosed.
/// Why:
///  Rust allows nested block comments,
///  and a path written inside one must not count as a use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let depth = 0; while (cursor < text.length) { if ('/*') depth++; else if ('*/' && --depth === 0) return cursor; cursor++; }
/// ```
pub(crate) fn after_block_comment_chars(
    chars: &[char],
    at: usize,
) -> usize {
    let mut depth: i32 = 0;
    let mut cursor: usize = at;
    while cursor < chars.len() {
        if (char_at(chars, cursor) == SOLIDUS) && (char_at(chars, cursor + 1) == ASTERISK) {
            depth += 1;
            cursor += 2;
            continue;
        }
        if (char_at(chars, cursor) == ASTERISK) && (char_at(chars, cursor + 1) == SOLIDUS) {
            depth -= 1;
            cursor += 2;
            if depth == 0 {
                return cursor;
            }
            continue;
        }
        cursor += 1;
    }
    return chars.len();
}

/// The place after one block comment,
/// or the text's length when unclosed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterBlockComment({ text, at });
/// ```
pub fn after_block_comment(
    text: &str,
    at: usize,
) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_block_comment_chars(&chars, at);
}

/// What:
///  answer the index of the next character that is neither a blank nor inside a comment,
///  or the text's length when none stands.
/// Why:
///  every reader in the scan steps over blanks and comments through this one skip,
///  so a comment between a keyword and a name does not hide the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (isBlank(code) || startsComment(code)) skip; return cursor;
/// ```
pub(crate) fn after_blanks_chars(
    chars: &[char],
    at: usize,
) -> usize {
    let mut cursor: usize = at;
    while cursor < chars.len() {
        let code: u32 = char_at(chars, cursor);
        if is_blank(code) {
            cursor += 1;
            continue;
        }
        if (code == SOLIDUS) && (char_at(chars, cursor + 1) == SOLIDUS) {
            cursor = after_line_comment_chars(chars, cursor);
            continue;
        }
        if (code == SOLIDUS) && (char_at(chars, cursor + 1) == ASTERISK) {
            cursor = after_block_comment_chars(chars, cursor);
            continue;
        }
        return cursor;
    }
    return chars.len();
}

/// The place of the next character that is neither blank nor inside a comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterBlanks({ text, at });
/// ```
pub fn after_blanks(
    text: &str,
    at: usize,
) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_blanks_chars(&chars, at);
}

/// What:
///  read the Rust name that begins at `at` and answer it with the index after it,
///  or `None` and `at` unchanged when no name begins there.
/// Why:
///  `name_at` and the scan read every keyword,
///  declared name and path segment through it,
///  and a digit may not start a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!startsAName(code)) return [undefined, at]; const m = /^[A-Za-z0-9_]+/.exec(text.slice(at)); return [m[0], at + m[0].length];
/// ```
pub(crate) fn name_at_chars(
    chars: &[char],
    at: usize,
) -> (Option<String>, usize) {
    if !starts_a_name(char_at(chars, at)) {
        return (None, at);
    }
    let mut cursor: usize = at + 1;
    while (cursor < chars.len()) && is_name_code(char_at(chars, cursor)) {
        cursor += 1;
    }
    let text: String = chars[at..cursor].iter().collect();
    return (Some(text), cursor);
}

/// The name that begins at one place,
/// and the place after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameAt({ text, at });
/// ```
pub fn name_at(
    text: &str,
    at: usize,
) -> NamedAt {
    let chars: Vec<char> = characters_of(text);
    let (name, after) = name_at_chars(&chars, at);
    return NamedAt {
        name,
        after,
    };
}

/// The answer of one name read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedAt = { name?: string; after: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct NamedAt {
    /// The name found at the place,
    /// absent when no name begins there and then left out of the JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The index after the name,
    /// or the starting index when no name began.
    pub after: usize,
}

/// What:
///  answer whether two colons stand at index `at`,
///  which is a path separator `::` there.
/// Why:
///  `chain_after_chars` reads another segment after each separator,
///  and a single colon ends the chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.slice(at, at + 2) === '::';
/// ```
pub(crate) fn starts_a_separator_chars(
    chars: &[char],
    at: usize,
) -> bool {
    return (char_at(chars, at) == COLON) && (char_at(chars, at + 1) == COLON);
}

/// Whether two colons stand at one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startsASeparator({ text, at });
/// ```
pub fn starts_a_separator(
    text: &str,
    at: usize,
) -> bool {
    let chars: Vec<char> = characters_of(text);
    return starts_a_separator_chars(&chars, at);
}

/// What:
///  read the segments of a path chain that keep going after the first,
///  one per `::` separator,
///  and answer those segments with the index after the path.
/// Why:
///  `scan_chars` reads a crate-rooted path's remaining segments through it to record the whole path a file writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rest = []; while (text.startsWith('::', cursor)) { const [name, after] = nameAt(text, cursor + 2); if (!name) break; rest.push(name); cursor = after; }
/// ```
pub(crate) fn chain_after_chars(
    chars: &[char],
    at: usize,
) -> ChainAfter {
    let mut rest: Vec<String> = Vec::new();
    let mut cursor: usize = after_blanks_chars(chars, at);
    while starts_a_separator_chars(chars, cursor) {
        let (segment, after) = name_at_chars(chars, after_blanks_chars(chars, cursor + 2));
        let name: String = match segment {
            Some(found) => found,
            None => break,
        };
        rest.push(name);
        cursor = after_blanks_chars(chars, after);
    }
    return ChainAfter {
        rest,
        after: cursor,
    };
}

/// A path's remaining segments and the place after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChainAfter = { rest: readonly string[]; after: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ChainAfter {
    /// The path's segments after the first,
    /// one per `::` separator in order.
    pub rest: Vec<String>,
    /// The index after the path,
    /// where the scanner continues.
    pub after: usize,
}

/// A path's segments from one place,
/// its first segment already read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chainAfter({ text, at });
/// ```
pub fn chain_after(
    text: &str,
    at: usize,
) -> ChainAfter {
    let chars: Vec<char> = characters_of(text);
    return chain_after_chars(&chars, at);
}

/// What:
///  `DOUBLE_QUOTE_CODE` is the code point of `"`,
///  re-exported for the literal reader.
/// Why:
///  the literal module declares its own `DOUBLE_QUOTE` from it,
///  so both modules compare one number and cannot drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DOUBLE_QUOTE_CODE = '"'.charCodeAt(0);
/// ```
pub(crate) const DOUBLE_QUOTE_CODE: u32 = DOUBLE_QUOTE;
/// What:
///  `SINGLE_QUOTE_CODE` is the code point of `'`,
///  re-exported for the literal reader.
/// Why:
///  the literal module declares its own `SINGLE_QUOTE` from it,
///  so a character literal and a lifetime are read from one number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SINGLE_QUOTE_CODE = "'".charCodeAt(0);
/// ```
pub(crate) const SINGLE_QUOTE_CODE: u32 = SINGLE_QUOTE;
/// What:
///  `REVERSE_SOLIDUS_CODE` is the code point of `\`,
///  re-exported for the literal reader.
/// Why:
///  the literal module needs it to skip an escaped quote inside a literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const REVERSE_SOLIDUS_CODE = '\\'.charCodeAt(0);
/// ```
pub(crate) const REVERSE_SOLIDUS_CODE: u32 = REVERSE_SOLIDUS;
/// What:
///  `LOWERCASE_R_CODE` is the code point of `r`,
///  re-exported for the literal reader.
/// Why:
///  the literal module needs it to recognise a raw string's opening `r`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LOWERCASE_R_CODE = 'r'.charCodeAt(0);
/// ```
pub(crate) const LOWERCASE_R_CODE: u32 = LOWERCASE_R;
/// What:
///  `LOWERCASE_B_CODE` is the code point of `b`,
///  re-exported for the literal reader.
/// Why:
///  the literal module needs it to recognise a byte string or byte character prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LOWERCASE_B_CODE = 'b'.charCodeAt(0);
/// ```
pub(crate) const LOWERCASE_B_CODE: u32 = LOWERCASE_B;
