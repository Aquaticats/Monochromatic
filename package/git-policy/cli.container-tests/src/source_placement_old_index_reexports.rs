//! What:
//!  Every name one `use` item re-exports,
//!  with an alias where the item renames one.
//! Why:
//!  A caller rewrites paths by the names a folder's index makes available,
//!  and `self` names the module itself.
//!  The reading scans the item's own text without a regular expression.
//!  Captured from `native-one-index-per-target-folder-reading-the-reexports.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { reexportedNamesOf } from './native-one-index-per-target-folder-reading-the-reexports.ts';
//! ```

/// Import the identifier reader.
use crate::source_placement_old_index_lines::{
    identifier_at,
    skip_spaces,
};

/// The keyword a `use` item re-exports with.
const USE_KEYWORD: &str = "use";
/// The separator between path segments.
const PATH_SEPARATOR: &str = "::";
/// The alias keyword one leaf renames a name with.
const ALIAS_KEYWORD: &str = " as ";
/// The name that re-exports the module itself.
const SELF_KEYWORD: &str = "self";

/// Whether one character may stand inside an identifier.
fn is_identifier_character(character: char) -> bool {
    return character.is_ascii_lowercase()
        || character.is_ascii_uppercase()
        || character.is_ascii_digit()
        || character == '_';
}

/// The last identifier of one text,
/// or empty when the text ends with something else.
fn last_identifier_in(text: &str) -> String {
    // The position walked backwards.
    let mut at: usize = text.len();
    while at > 0 {
        // The character ending at this byte position.
        let character_found: Option<char> = text[..at].chars().next_back();
        let character: char = match character_found {
            Some(found) => found,
            None => break,
        };
        if !is_identifier_character(character) {
            return text[at..].to_string();
        }
        at -= character.len_utf8();
    }
    return text.to_string();
}

/// The name one piece of a leaf binds,
/// which is its last identifier.
fn bound_name(
    text: &str,
    module: &str,
) -> String {
    // The identifier the piece ends with.
    let written: String = last_identifier_in(text);
    if written == SELF_KEYWORD {
        return module.to_string();
    }
    return written;
}

/// The one name a leaf of a `use` brace group makes available.
fn leaf_name(
    leaf: &str,
    module: &str,
) -> String {
    // The leaf's own text without outer spaces.
    let trimmed: &str = leaf.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    // The position of the alias keyword, when the leaf renames a name.
    let alias_at: Option<usize> = trimmed.rfind(ALIAS_KEYWORD);
    match alias_at {
        None => return bound_name(trimmed, module),
        Some(at) => {
            // The text the leaf binds, which is what its alias renames.
            let bound: &str = trimmed[at + ALIAS_KEYWORD.len()..].trim();
            return bound_name(bound, module);
        }
    }
}

/// Every name one `use` item re-exports,
/// an alias where it renames a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reexportedNamesOf({ lines, module }: { lines: string[]; module: string }): string[]
/// ```
pub fn reexported_names_of(
    lines: &[String],
    module: &str,
) -> Vec<String> {
    // The item's whole text over one line.
    let text: String = lines.join(" ").trim().to_string();
    // The position of the `use` keyword.
    let keyword_found: Option<usize> = text.find(USE_KEYWORD);
    let keyword_at: usize = keyword_found
        .unwrap_or(0)
        .saturating_sub(USE_KEYWORD.len());
    // The identifier the item names first.
    let named = identifier_at(&text, skip_spaces(&text, keyword_at + USE_KEYWORD.len()));
    // The position after the module name.
    let after_module: usize = skip_spaces(&text, named.end);
    // The position after the separator between module and names.
    let path_start: usize = if text[after_module..].starts_with(PATH_SEPARATOR) {
        after_module + PATH_SEPARATOR.len()
    } else {
        after_module
    };
    // The item's path without outer spaces.
    let written: &str = text[path_start..].trim();
    // The path without the statement mark closing the item.
    let path: &str = written.strip_suffix(';').unwrap_or(written);
    // The position of the item's first brace group, when it writes one.
    let brace_at: Option<usize> = path.find('{');
    // The text the item's names are read from.
    let listed: &str = match brace_at {
        None => path,
        Some(at) => {
            let inner_start: usize = at + 1;
            let inner_end: usize = path.rfind('}').unwrap_or(at);
            if inner_end > inner_start {
                &path[inner_start..inner_end]
            } else {
                ""
            }
        }
    };
    // The names the leaves make available.
    let mut names: Vec<String> = Vec::new();
    for leaf in listed.split(',') {
        let name: String = leaf_name(leaf, module);
        if !name.is_empty() {
            names.push(name);
        }
    }
    return names;
}
