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

// The code unit of a line feed, which ends a line comment.
const LINE_FEED: u32 = 10;
// The code unit of a carriage return, which a file from another system ends a line with.
const CARRIAGE_RETURN: u32 = 13;
// The code unit of a space.
const SPACE: u32 = 32;
// The code unit of a tab.
const TAB: u32 = 9;
// The code unit of a solidus, which opens a comment.
const SOLIDUS: u32 = 47;
// The code unit of an asterisk, which closes a block comment.
const ASTERISK: u32 = 42;
// The code unit of a double quote, which opens a string literal.
const DOUBLE_QUOTE: u32 = 34;
// The code unit of a single quote, which opens a character literal or lifetime.
const SINGLE_QUOTE: u32 = 39;
// The code unit of a reverse solidus, which escapes the next character.
const REVERSE_SOLIDUS: u32 = 92;
// The code unit of a colon, which a path separator pairs.
const COLON: u32 = 58;
// The code unit of a lowercase r, which opens a raw string.
const LOWERCASE_R: u32 = 114;
// The code unit of a lowercase b, which prefixes a byte string or byte character.
const LOWERCASE_B: u32 = 98;
// The code unit of an underscore, which may stand in a Rust name.
const UNDERSCORE: u32 = 95;
// The code unit of the first digit.
const FIRST_DIGIT: u32 = 48;
// The code unit of the last digit.
const LAST_DIGIT: u32 = 57;
// The code unit of the first lowercase letter.
const FIRST_LOWERCASE: u32 = 97;
// The code unit of the last lowercase letter.
const LAST_LOWERCASE: u32 = 122;
// The code unit of the first uppercase letter.
const FIRST_UPPERCASE: u32 = 65;
// The code unit of the last uppercase letter.
const LAST_UPPERCASE: u32 = 90;
// The answer a read past either end of a text gives.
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
pub(crate) fn char_at(chars: &[char], at: usize) -> u32 {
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
pub fn code_at(text: &str, at: usize) -> u32 {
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
    return (code == SPACE)
        || (code == TAB)
        || (code == LINE_FEED)
        || (code == CARRIAGE_RETURN);
}

// The position after a line comment, in a character slice.
pub(crate) fn after_line_comment_chars(chars: &[char], at: usize) -> usize {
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
pub fn after_line_comment(text: &str, at: usize) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_line_comment_chars(&chars, at);
}

// The position after a block comment whose own comments nest, in a character slice.
pub(crate) fn after_block_comment_chars(chars: &[char], at: usize) -> usize {
    let mut depth: i32 = 0;
    let mut cursor: usize = at;
    while cursor < chars.len() {
        if (char_at(chars, cursor) == SOLIDUS)
            && (char_at(chars, cursor + 1) == ASTERISK)
        {
            depth += 1;
            cursor += 2;
            continue;
        }
        if (char_at(chars, cursor) == ASTERISK)
            && (char_at(chars, cursor + 1) == SOLIDUS)
        {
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
pub fn after_block_comment(text: &str, at: usize) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_block_comment_chars(&chars, at);
}

// The position of the next character that is neither blank nor inside a comment.
pub(crate) fn after_blanks_chars(chars: &[char], at: usize) -> usize {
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
pub fn after_blanks(text: &str, at: usize) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_blanks_chars(&chars, at);
}

// The name that begins at one character index, and the place after it.
pub(crate) fn name_at_chars(chars: &[char], at: usize) -> (Option<String>, usize) {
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
pub fn name_at(text: &str, at: usize) -> NamedAt {
    let chars: Vec<char> = characters_of(text);
    let (name, after) = name_at_chars(&chars, at);
    return NamedAt { name, after };
}

/// The answer of one name read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedAt = { name?: string; after: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct NamedAt {
    // The name found here, absent when no name begins here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    // The place after the name, or the starting place when none began.
    pub after: usize,
}

// Whether two colons stand at one character index.
pub(crate) fn starts_a_separator_chars(chars: &[char], at: usize) -> bool {
    return (char_at(chars, at) == COLON) && (char_at(chars, at + 1) == COLON);
}

/// Whether two colons stand at one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startsASeparator({ text, at });
/// ```
pub fn starts_a_separator(text: &str, at: usize) -> bool {
    let chars: Vec<char> = characters_of(text);
    return starts_a_separator_chars(&chars, at);
}

// The rest of one path chain, and the place after the path.
pub(crate) fn chain_after_chars(chars: &[char], at: usize) -> ChainAfter {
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
    return ChainAfter { rest, after: cursor };
}

/// A path's remaining segments and the place after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChainAfter = { rest: readonly string[]; after: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ChainAfter {
    // The segments after the first one.
    pub rest: Vec<String>,
    // The place after the path.
    pub after: usize,
}

/// A path's segments from one place,
/// its first segment already read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chainAfter({ text, at });
/// ```
pub fn chain_after(text: &str, at: usize) -> ChainAfter {
    let chars: Vec<char> = characters_of(text);
    return chain_after_chars(&chars, at);
}

// Re-export the literal code points the sibling scanner compares against.
pub(crate) const DOUBLE_QUOTE_CODE: u32 = DOUBLE_QUOTE;
pub(crate) const SINGLE_QUOTE_CODE: u32 = SINGLE_QUOTE;
pub(crate) const REVERSE_SOLIDUS_CODE: u32 = REVERSE_SOLIDUS;
pub(crate) const LOWERCASE_R_CODE: u32 = LOWERCASE_R;
pub(crate) const LOWERCASE_B_CODE: u32 = LOWERCASE_B;
