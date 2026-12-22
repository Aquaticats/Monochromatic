//! What:
//!  The readers of one old-index line:
//!  doc words,
//!  entry names,
//!  `mod` and `use` declarations.
//! Why:
//!  Every reading is a scan over one line or one item,
//!  with no regular expression and no backtracking.
//!  The linter's index rules are expressed through these small predicates.
//!  Captured from `native-one-index-per-target-folder-reading-the-lines.ts` and its identifier sibling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readUseItem, modDeclarationOf, useLineOf } from './native-one-index-per-target-folder-reading-the-lines.ts';
//! ```

/// Import the two fence openings the reader recognizes.
use crate::source_placement_old_index_parts::{
    FENCE_OPENING,
    FENCE_OPENING_TYPOGRAPHIC,
};

/// The doc prefix every top-doc line opens with.
pub const DOC_PREFIX: &str = "//!";
/// The opening of the pseudo-code fence in a doc line.
const ENTRY_PREFIX: &str = "//! - ";
/// The attribute path marker a line may carry.
pub const PATH_ATTRIBUTE: &str = "#[path";
/// The character wrapping a file name in a list entry.
const BACKTICK: char = '`';

/// One identifier found in a line and the position after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Identifier = { name: string; end: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identifier {
    /// The identifier's characters,
    /// empty when none starts here.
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseLine {
    /// Whether the line opens a `use` item.
    pub is_use: bool,
    /// Whether the item's visibility is one an index may hold.
    pub is_public: bool,
    /// The module the item names first.
    pub module: String,
}

/// One whole `use` item:
/// lines taken and the line after them,
/// or unclosed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UseItem = { kind: 'closed'; lines: string[]; end: number } | { kind: 'unclosed'; lines: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UseItem {
    /// The item closed its braces and ended with a statement mark.
    Closed {
        /// Every line of the item,
        /// its first included.
        lines: Vec<String>,
        /// The line position after the item.
        end: usize,
    },
    /// The item ran to the file's end without closing.
    Unclosed {
        /// Every line taken for the item.
        lines: Vec<String>,
    },
}

/// Whether one character may start a Rust identifier.
fn is_identifier_start(character: char) -> bool {
    return character.is_ascii_lowercase()
        || character.is_ascii_uppercase()
        || character == '_';
}

/// Whether one character may stand inside a Rust identifier.
fn is_identifier_part(character: char) -> bool {
    return is_identifier_start(character) || character.is_ascii_digit();
}

/// The character at one byte place,
/// or None past the text's end.
fn char_at(
    text: &str,
    at: usize,
) -> Option<char> {
    return text.get(at..).and_then(|rest| return rest.chars().next());
}

/// The identifier that starts at one position of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identifierAt({ text, from }: { text: string; from: number }): Identifier
/// ```
pub fn identifier_at(
    text: &str,
    from: usize,
) -> Identifier {
    // The character the identifier would start with.
    let first: Option<char> = char_at(text, from);
    if !first.map(is_identifier_start).unwrap_or(false) {
        return Identifier {
            name: String::new(),
            end: from,
        };
    }
    // The position after the identifier's last character.
    let mut at: usize = from;
    for (offset, character) in text[from..].char_indices() {
        let absolute: usize = from + offset;
        if !is_identifier_part(character) {
            return Identifier {
                name: text[from..absolute].to_string(),
                end: absolute,
            };
        }
        at = absolute + character.len_utf8();
    }
    return Identifier {
        name: text[from..].to_string(),
        end: at,
    };
}

/// The position after a run of spaces and tabs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipSpaces({ text, from }: { text: string; from: number }): number
/// ```
pub fn skip_spaces(
    text: &str,
    from: usize,
) -> usize {
    // The first position not holding a space or tab.
    let mut at: usize = from;
    while let Some(character) = char_at(text, at) {
        if character != ' ' && character != '\t' {
            return at;
        }
        at += 1;
    }
    return text.len();
}

/// The position after one parenthesized visibility word,
/// or None when no bracket opens.
fn parenthesized_end(
    text: &str,
    from: usize,
) -> Option<usize> {
    if char_at(text, from) != Some('(') {
        return None;
    }
    return text[from + 1..]
        .find(')')
        .map(|offset| return from + 1 + offset + 1);
}

/// The position after one declaration's visibility,
/// as in `pub(crate)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visibilityEnd({ text, from }: { text: string; from: number }): number
/// ```
pub fn visibility_end(
    text: &str,
    from: usize,
) -> usize {
    if !text[from..].starts_with("pub") {
        return from;
    }
    // The position after the keyword and the spaces that follow it.
    let after_keyword: usize = skip_spaces(text, from + 3);
    match parenthesized_end(text, after_keyword) {
        Some(parenthesized) => return skip_spaces(text, parenthesized),
        None => return after_keyword,
    }
}

/// Whether one line is a blank `//!` doc line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBlankDocLine({ line }: { line: string }): boolean { return line.trimEnd() === '//!'; }
/// ```
pub fn is_blank_doc_line(line: &str) -> bool {
    return line.trim_end() == DOC_PREFIX;
}

/// The words of one doc line without its `//!`,
/// trimmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function docWords({ line }: { line: string }): string { return line.slice(3).trim(); }
/// ```
pub fn doc_words(line: &str) -> String {
    return line
        .strip_prefix(DOC_PREFIX)
        .unwrap_or(line)
        .trim()
        .to_string();
}

/// The words of one paragraph joined with single spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paragraphWords({ lines }: { lines: string[] }): string { return lines.map(docWords).join(' '); }
/// ```
pub fn paragraph_words(lines: &[String]) -> String {
    // The doc words of each line in order.
    let words: Vec<String> = lines
        .iter()
        .map(|line| return doc_words(line))
        .collect();
    return words.join(" ");
}

/// Whether one line opens the pseudocode fence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFenceOpening({ line }: { line: string }): boolean { const words = docWords(line); return words === FENCE_OPENING || words === FENCE_OPENING_TYPOGRAPHIC; }
/// ```
pub fn is_fence_opening(line: &str) -> bool {
    let words: String = doc_words(line);
    return words == FENCE_OPENING || words == FENCE_OPENING_TYPOGRAPHIC;
}

/// Whether one line starts a list entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isEntryLine({ line }: { line: string }): boolean { return line.startsWith('//! - '); }
/// ```
pub fn is_entry_line(line: &str) -> bool {
    return line.starts_with(ENTRY_PREFIX);
}

/// Whether one line continues the list entry above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isContinuationLine({ line }: { line: string }): boolean { return line.startsWith('//!  ') && line.trim() !== '//!'; }
/// ```
pub fn is_continuation_line(line: &str) -> bool {
    return line.starts_with("//!  ") && line.trim() != DOC_PREFIX;
}

/// The file name one list entry writes between its first backticks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function backtickedName({ text }: { text: string }): string
/// ```
pub fn backticked_name(text: &str) -> String {
    // The position of the backtick opening the name.
    let opening_found: Option<usize> = text.find(BACKTICK);
    let opening: usize = match opening_found {
        Some(found) => found,
        None => return String::new(),
    };
    // The position of the backtick closing it.
    let closing: Option<usize> = text[opening + 1..].find(BACKTICK);
    match closing {
        Some(offset) => {
            return text[opening + 1..opening + 1 + offset].to_string();
        }
        None => return String::new(),
    }
}

/// The module one `mod` line declares,
/// or empty when the line declares none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modDeclarationOf({ line }: { line: string }): string
/// ```
pub fn mod_declaration_of(line: &str) -> String {
    // The line's own text without outer spaces.
    let text: &str = line.trim();
    // The position after the visibility the declaration may carry.
    let after_visibility: usize = visibility_end(text, 0);
    if !text[after_visibility..].starts_with("mod") {
        return String::new();
    }
    // The position right after the `mod` keyword.
    let keyword_end: usize = after_visibility + 3;
    // The position the module name would start at.
    let name_at: usize = skip_spaces(text, keyword_end);
    if name_at == keyword_end {
        return String::new();
    }
    // The module name the declaration gives.
    let identifier: Identifier = identifier_at(text, name_at);
    if identifier.name.is_empty() {
        return String::new();
    }
    // The position after the name, where the statement must end.
    let after_name: usize = skip_spaces(text, identifier.end);
    if char_at(text, after_name) != Some(';') {
        return String::new();
    }
    // What stands after the statement's end.
    let rest: &str = text[after_name + 1..].trim();
    if rest.is_empty() || rest.starts_with("//") {
        return identifier.name;
    }
    return String::new();
}

/// What one body line says about being a `use` item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useLineOf({ line }: { line: string }): UseLine
/// ```
pub fn use_line_of(line: &str) -> UseLine {
    // The line's own text without outer spaces.
    let text: &str = line.trim();
    // The position after the visibility the item may carry.
    let after_visibility: usize = visibility_end(text, 0);
    if !text[after_visibility..].starts_with("use") {
        return UseLine {
            is_use: false,
            is_public: false,
            module: String::new(),
        };
    }
    // The position right after the keyword.
    let after_keyword: usize = after_visibility + 3;
    // The character following the keyword.
    let following: Option<char> = char_at(text, after_keyword);
    match following {
        None | Some(' ') | Some('\t') => {}
        _ => {
            return UseLine {
                is_use: false,
                is_public: false,
                module: String::new(),
            };
        }
    }
    // The module the item names first.
    let named: Identifier = identifier_at(text, skip_spaces(text, after_keyword));
    return UseLine {
        is_use: true,
        is_public: after_visibility > 0,
        module: named.name,
    };
}

/// How many brace groups one line opens,
/// negative where it closes one.
fn brace_change(line: &str) -> i64 {
    // The count so far.
    let mut count: i64 = 0;
    for character in line.chars() {
        if character == '{' {
            count += 1;
        } else if character == '}' {
            count -= 1;
        }
    }
    return count;
}

/// One whole `use` item from its opening line to its closing line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readUseItem({ lines, from }: { lines: string[]; from: number }): UseItem
/// ```
pub fn read_use_item(
    lines: &[String],
    from: usize,
) -> UseItem {
    // The item's lines read so far.
    let mut read: Vec<String> = Vec::new();
    // How many brace groups stand open.
    let mut open: i64 = 0;
    let mut position: usize = from;
    while position < lines.len() {
        // The line this position holds.
        let line: &str = lines[position].as_str();
        read.push(line.to_string());
        open += brace_change(line);
        let closed: bool = open == 0;
        let ends_statement: bool = line.trim_end().ends_with(';');
        if closed && ends_statement {
            return UseItem::Closed {
                lines: read,
                end: position + 1,
            };
        }
        position += 1;
    }
    return UseItem::Unclosed {
        lines: read,
    };
}

/// The module one `use` item names first over all its lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useModuleOf({ lines }: { lines: string[] }): string { return useLineOf({ line: lines.join(' ') }).module; }
/// ```
pub fn use_module_of(lines: &[String]) -> String {
    let joined: String = lines.join(" ");
    return use_line_of(&joined).module;
}

/// The value one line's `#[path]` attribute names,
/// or empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathValueIn({ line }: { line: string }): string
/// ```
pub fn path_value_in(line: &str) -> String {
    // The position the attribute starts at.
    let attribute_found: Option<usize> = line.find(PATH_ATTRIBUTE);
    let attribute_at: usize = match attribute_found {
        Some(found) => found,
        None => return String::new(),
    };
    // The position of the quote opening the value.
    let opening_found: Option<usize> = line[attribute_at..].find('"');
    let opening: usize = match opening_found {
        Some(offset) => attribute_at + offset,
        None => return String::new(),
    };
    // The position of the quote closing it.
    let closing: Option<usize> = line[opening + 1..].find('"');
    match closing {
        Some(offset) => {
            return line[opening + 1..opening + 1 + offset].to_string();
        }
        None => return String::new(),
    }
}
