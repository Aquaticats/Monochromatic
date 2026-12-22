//! What:
//!  What one top-doc line and one identifier say:
//!  doc words,
//!  list predicates,
//!  backticked names and UTF-16 positions.
//! Why:
//!  The index reader and renamer need the same ASCII scans over one line without regular expressions or backtracking.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-reading-the-lines.ts`
//!  and `...-reading-the-lines-identifiers-and-spaces.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { isBlankDocLine, identifierAt, skipSpaces, visibilityEnd } from './native-one-index-per-target-folder-reading-the-lines.ts';
//! ```

/// Import the fence openings and their plain and typographic spellings.
use crate::module_index_parts::{
    FENCE_OPENING,
    FENCE_OPENING_TYPOGRAPHIC,
};
/// Import UTF-16 position helpers that match the captured JavaScript slicing.
use crate::module_index_text_units::{
    index_of_units,
    js_slice,
    slice_units,
    starts_with_at,
};
/// Import serialization traits for fixture reference records.
use serde::{
    Deserialize,
    Serialize,
};

/// The two characters every top-doc line opens with.
pub const DOC_PREFIX: &str = "//!";
/// The one character a line's words are separated by.
pub const SPACE: char = ' ';
/// The one whitespace character a line's words are separated by besides a space.
pub const TAB: char = '\t';
/// The keyword that widens a declaration's visibility.
const PUBLIC_KEYWORD: &str = "pub";
/// The one character a list entry wraps a file name in.
const BACKTICK: &str = "`";
/// The position no character stands at,
/// which every scan that found nothing answers.
const NOT_FOUND: isize = -1;

/// One identifier found in a line,
/// and the position after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Identifier = { name: string; end: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identifier {
    /// The identifier's characters,
    /// empty when no identifier starts at the position asked about.
    pub name: String,
    /// The position after the identifier's last character.
    pub end: usize,
}

/// What one line says about being a `use` item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UseLine = { isUse: boolean; isPublic: boolean; module: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UseLine {
    /// Whether the line opens a `use` item.
    pub is_use: bool,
    /// Whether the item's own visibility is one an index may hold.
    pub is_public: bool,
    /// The module the item names first,
    /// empty when the item names none on the lines read.
    pub module: String,
}

/// One whole `use` item:
/// its lines and the position after them,
/// or the word that says it never closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UseItem = { kind: 'closed'; lines: readonly string[]; end: number } | { kind: 'unclosed'; lines: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum UseItem {
    /// The item closed its braces and ended its statement.
    Closed {
        /// Every line of the item,
        /// its first included.
        lines: Vec<String>,
        /// The position after the item's last line.
        end: usize,
    },
    /// The item never reached a closed brace group ending with a semicolon.
    Unclosed {
        /// Every line the reading took for the item,
        /// its first included.
        lines: Vec<String>,
    },
}

/// Whether one UTF-16 code unit may start an identifier.
fn is_identifier_start_unit(unit: u16) -> bool {
    let lowercase: bool = (b'a' as u16..=b'z' as u16).contains(&unit);
    let uppercase: bool = (b'A' as u16..=b'Z' as u16).contains(&unit);
    return lowercase || uppercase || unit == b'_' as u16;
}

/// Whether one UTF-16 code unit may stand inside an identifier.
fn is_identifier_part_unit(unit: u16) -> bool {
    let digit: bool = (b'0' as u16..=b'9' as u16).contains(&unit);
    return is_identifier_start_unit(unit) || digit;
}

/// Whether one line is a blank `//!` doc line,
/// which ends a paragraph.
pub fn is_blank_doc_line(line: &str) -> bool {
    return line.trim_end() == DOC_PREFIX;
}

/// Whether one line opens a `//!` top-doc line.
pub fn is_doc_line(line: &str) -> bool {
    return line.starts_with(DOC_PREFIX);
}

/// The words of one doc line,
/// without its `//!` and with its outer spaces cut.
pub fn doc_words(line: &str) -> String {
    let without_prefix: String = js_slice(
        line,
        isize::try_from(DOC_PREFIX.len()).expect("prefix length fits in isize"),
        isize::MAX,
    );
    return without_prefix.trim().to_string();
}

/// The words of one paragraph,
/// joined with single spaces as the linter joins them.
pub fn paragraph_words(lines: &[String]) -> String {
    let mut words: Vec<String> = Vec::new();
    for line in lines {
        words.push(doc_words(line));
    }
    return words.join(" ");
}

/// Whether one line opens the pseudocode fence an index's top doc ends with.
pub fn is_fence_opening(line: &str) -> bool {
    let words: String = doc_words(line);
    return words == FENCE_OPENING || words == FENCE_OPENING_TYPOGRAPHIC;
}

/// Whether one line starts a list entry.
pub fn is_entry_line(line: &str) -> bool {
    return line.starts_with("//! - ");
}

/// Whether one line continues the list entry above it.
pub fn is_continuation_line(line: &str) -> bool {
    return line.starts_with("//!  ") && line.trim() != DOC_PREFIX;
}

/// The file name one list entry writes between its first pair of backticks,
/// or an empty string when it writes none.
pub fn backticked_name(text: &str) -> String {
    let opening: isize = index_of_units(text, BACKTICK, 0);
    if opening == NOT_FOUND {
        return String::new();
    }
    let next_unit: usize = usize::try_from(opening + 1).expect("opening backtick is non-negative");
    let closing: isize = index_of_units(text, BACKTICK, next_unit);
    if closing == NOT_FOUND {
        return String::new();
    }
    let opening_index: usize = usize::try_from(opening + 1).expect("opening position fits");
    let closing_index: usize = usize::try_from(closing).expect("closing position fits");
    return slice_units(text, opening_index, closing_index);
}

/// The identifier that starts at one UTF-16 position of a line.
pub fn identifier_at(
    text: &str,
    from: usize,
) -> Identifier {
    let units: Vec<u16> = text.encode_utf16().collect();
    let first: u16 = match units.get(from) {
        Some(found) => *found,
        None => {
            return Identifier {
                name: String::new(),
                end: from,
            };
        }
    };
    if !is_identifier_start_unit(first) {
        return Identifier {
            name: String::new(),
            end: from,
        };
    }
    let mut at: usize = from + 1;
    while at < units.len() && is_identifier_part_unit(units[at]) {
        at += 1;
    }
    let name: String = String::from_utf16_lossy(&units[from..at]);
    return Identifier {
        name,
        end: at,
    };
}

/// The position after a run of spaces and tabs from one UTF-16 position.
pub fn skip_spaces(
    text: &str,
    from: usize,
) -> usize {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut at: usize = from;
    while at < units.len() {
        let unit: u16 = units[at];
        if unit != SPACE as u16 && unit != TAB as u16 {
            return at;
        }
        at += 1;
    }
    return units.len();
}

/// The position after one parenthesized word a visibility carries,
/// or -1 when no bracket opens there.
fn parenthesized_end(
    text: &str,
    from: usize,
) -> isize {
    let units: Vec<u16> = text.encode_utf16().collect();
    let opening: u16 = match units.get(from) {
        Some(found) => *found,
        None => return NOT_FOUND,
    };
    if opening != b'(' as u16 {
        return NOT_FOUND;
    }
    let mut at: usize = from + 1;
    while at < units.len() {
        if units[at] == b')' as u16 {
            return isize::try_from(at + 1).expect("unit position fits in isize");
        }
        at += 1;
    }
    return NOT_FOUND;
}

/// The position after one declaration's visibility,
/// as in `pub`,
/// `pub(crate)` or `pub(super)`.
pub fn visibility_end(
    text: &str,
    from: usize,
) -> usize {
    if !starts_with_at(text, PUBLIC_KEYWORD, from) {
        return from;
    }
    let keyword_unit: usize = from + PUBLIC_KEYWORD.len();
    let after_keyword: usize = skip_spaces(text, keyword_unit);
    let parenthesized: isize = parenthesized_end(text, after_keyword);
    if parenthesized == NOT_FOUND {
        return after_keyword;
    }
    let after_parenthesis: usize =
        usize::try_from(parenthesized).expect("closing bracket position is non-negative");
    return skip_spaces(text, after_parenthesis);
}
