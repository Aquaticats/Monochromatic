//! What:
//!  What one body line of an old index says:
//!  its `mod` declaration,
//!  its `use` item,
//!  its brace count and its `#[path]` value.
//! Why:
//!  The body reader carries only valid public `mod` and `use` items,
//!  and every reader uses plain character scans without regular expressions.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-reading-the-lines.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { modDeclarationOf, useLineOf, readUseItem, useModuleOf, pathValueIn } from './native-one-index-per-target-folder-reading-the-lines.ts';
//! ```

/// Import the identifier and visibility scanners from the line text module.
use crate::module_index_line_text::{
    Identifier,
    UseItem,
    UseLine,
    identifier_at,
    skip_spaces,
    visibility_end,
};
/// Import UTF-16 helpers for line positions.
use crate::module_index_text_units::{
    char_at,
    slice_from_unit,
    starts_with_at,
};

/// The keyword a `mod` line declares with.
const MOD_KEYWORD: &str = "mod";
/// The keyword a `use` item re-exports with.
const USE_KEYWORD: &str = "use";
/// The mark that starts a comment after a `mod` declaration's semicolon.
const COMMENT_MARK: &str = "//";
/// The attribute prefix that names a `#[path]` value.
const PATH_ATTRIBUTE: &str = "#[path";
/// The one character that opens a brace group.
const OPENING_BRACE: char = '{';
/// The one character that closes a brace group.
const CLOSING_BRACE: char = '}';
/// The one character that ends a `use` item's statement.
const STATEMENT_END: char = ';';
/// The one character a `#[path]` value stands in.
const QUOTE: char = '"';

/// Add one ASCII keyword length to a UTF-16 unit position.
fn keyword_end(
    from: usize,
    keyword: &str,
) -> usize {
    return from + keyword.len();
}

/// The module one `mod` line declares,
/// or an empty string when the line declares none.
pub fn mod_declaration_of(line: &str) -> String {
    let text: &str = line.trim();
    let after_visibility: usize = visibility_end(text, 0);
    if !starts_with_at(text, MOD_KEYWORD, after_visibility) {
        return String::new();
    }
    let after_keyword: usize = keyword_end(after_visibility, MOD_KEYWORD);
    let name_at: usize = skip_spaces(text, after_keyword);
    if name_at == after_keyword {
        return String::new();
    }
    let identifier: Identifier = identifier_at(text, name_at);
    if identifier.name.is_empty() {
        return String::new();
    }
    let after_name: usize = skip_spaces(text, identifier.end);
    if char_at(text, after_name) != Some(STATEMENT_END) {
        return String::new();
    }
    let rest_start: usize = after_name + 1;
    let rest: String = slice_from_unit(text, rest_start).trim().to_string();
    let is_bare: bool = rest.is_empty();
    let is_comment: bool = rest.starts_with(COMMENT_MARK);
    if !is_bare && !is_comment {
        return String::new();
    }
    return identifier.name;
}

/// What one body line says about being a `use` item.
pub fn use_line_of(line: &str) -> UseLine {
    let text: &str = line.trim();
    let after_visibility: usize = visibility_end(text, 0);
    if !starts_with_at(text, USE_KEYWORD, after_visibility) {
        return UseLine {
            is_use: false,
            is_public: false,
            module: String::new(),
        };
    }
    let after_keyword: usize = keyword_end(after_visibility, USE_KEYWORD);
    let following: Option<char> = char_at(text, after_keyword);
    let following_allowed: bool = match following {
        None => true,
        Some(character) => character == ' ' || character == '\t',
    };
    if !following_allowed {
        return UseLine {
            is_use: false,
            is_public: false,
            module: String::new(),
        };
    }
    let after_spaces: usize = skip_spaces(text, after_keyword);
    let named: Identifier = identifier_at(text, after_spaces);
    return UseLine {
        is_use: true,
        is_public: after_visibility > 0,
        module: named.name,
    };
}

/// How many brace groups one line opens,
/// negative where it closes one.
fn brace_change(line: &str) -> i32 {
    let mut change: i32 = 0;
    for character in line.chars() {
        if character == OPENING_BRACE {
            change += 1;
        } else if character == CLOSING_BRACE {
            change -= 1;
        }
    }
    return change;
}

/// One whole `use` item from the line that opens it to the line that closes its braces and ends it with `;`.
pub fn read_use_item(
    lines: &[String],
    from: usize,
) -> UseItem {
    let mut read: Vec<String> = Vec::new();
    let mut open: i32 = 0;
    let mut position: usize = from;
    while position < lines.len() {
        let line: &String = &lines[position];
        read.push(line.clone());
        open += brace_change(line);
        let closed: bool = open == 0;
        let ends_statement: bool = line.trim_end().ends_with(STATEMENT_END);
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

/// The module one `use` item names first,
/// over as many lines as the item takes.
pub fn use_module_of(lines: &[String]) -> String {
    let joined: String = lines.join(" ");
    let line: UseLine = use_line_of(&joined);
    return line.module;
}

/// The value one line's `#[path]` attribute names,
/// or an empty string when the line carries none.
pub fn path_value_in(line: &str) -> String {
    let attribute_at: usize = match line.find(PATH_ATTRIBUTE) {
        Some(found) => found,
        None => return String::new(),
    };
    let opening_relative: usize = match line[attribute_at..].find(QUOTE) {
        Some(found) => found,
        None => return String::new(),
    };
    let opening: usize = attribute_at + opening_relative;
    let closing_relative: usize = match line[opening + 1..].find(QUOTE) {
        Some(found) => found,
        None => return String::new(),
    };
    let closing: usize = opening + 1 + closing_relative;
    return line[opening + 1..closing].to_string();
}
