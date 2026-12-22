//! What:
//!  Every name one `use` item re-exports,
//!  with the alias an item renames a name to,
//!  and every re-exporting item of one old index.
//! Why:
//!  A caller rewrites paths through an old index's re-exports,
//!  so the split must record exactly which names each carried item makes available.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-reading-the-reexports.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { reexportedNamesOf } from './native-one-index-per-target-folder-reading-the-reexports.ts';
//! ```

/// Import the identifier and space scanners for one use path.
use crate::module_index_line_text::{
    identifier_at,
    skip_spaces,
};
/// Import the old index parser for listing all re-exporting items.
use crate::module_index_old_index_reading::parse_old_index;
/// Import the old item variant and parsed-index record.
use crate::module_index_parts::{
    OldItem,
    ParsedOldIndex,
};
/// Import the re-exported item record.
use crate::module_index_reading_parts::ReexportedItem;
/// Import UTF-16 position helpers.
use crate::module_index_text_units::{
    index_of_units,
    js_slice,
    last_index_of_units,
    slice_from_unit,
    starts_with_at,
};

/// The keyword a `use` item re-exports with.
const USE_KEYWORD: &str = "use";
/// The two characters a path's segments are separated by.
const PATH_SEPARATOR: &str = "::";
/// The alias keyword one `use` item renames a name with.
const ALIAS_KEYWORD: &str = " as ";
/// The name a `use` item writes in place of the module it names.
const SELF_KEYWORD: &str = "self";
/// The one character that opens a brace group.
const OPENING_BRACE: &str = "{";
/// The one character that closes a brace group.
const CLOSING_BRACE: &str = "}";
/// The one character that separates the leaves of a brace group.
const LEAF_SEPARATOR: char = ',';
/// The one character that ends a `use` item's statement.
const STATEMENT_END: char = ';';
/// The position no character stands at,
/// which every scan that found nothing answers.
const NOT_FOUND: isize = -1;

/// Whether one UTF-16 code unit may stand inside an identifier.
fn is_identifier_character_unit(unit: u16) -> bool {
    let lowercase: bool = (b'a' as u16..=b'z' as u16).contains(&unit);
    let uppercase: bool = (b'A' as u16..=b'Z' as u16).contains(&unit);
    let digit: bool = (b'0' as u16..=b'9' as u16).contains(&unit);
    return lowercase || uppercase || digit || unit == b'_' as u16;
}

/// The last identifier of one text,
/// scanning backwards in UTF-16 code units.
fn last_identifier_in(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let length: isize = isize::try_from(units.len()).expect("text length fits in isize");
    let mut at: isize = length - 1;
    while at >= 0 {
        let index: usize = usize::try_from(at).expect("backward index is non-negative");
        if !is_identifier_character_unit(units[index]) {
            return js_slice(text, at + 1, isize::MAX);
        }
        at -= 1;
    }
    return String::from(text);
}

/// The name one piece of a leaf binds,
/// which is its last identifier.
fn bound_name(
    text: &str,
    module: &str,
) -> String {
    let written: String = last_identifier_in(text);
    if written == SELF_KEYWORD {
        return String::from(module);
    }
    return written;
}

/// The one name a leaf of a `use` item's brace group makes available.
fn leaf_name(
    leaf: &str,
    module: &str,
) -> String {
    let trimmed: String = leaf.trim().to_string();
    if trimmed.is_empty() {
        return String::new();
    }
    let alias_at: isize = last_index_of_units(&trimmed, ALIAS_KEYWORD);
    if alias_at == NOT_FOUND {
        return bound_name(&trimmed, module);
    }
    let alias_start: isize = alias_at
        + isize::try_from(ALIAS_KEYWORD.len()).expect("alias keyword length fits in isize");
    let bound: String = js_slice(&trimmed, alias_start, isize::MAX)
        .trim()
        .to_string();
    return bound_name(&bound, module);
}

/// Every name one `use` item re-exports,
/// an alias where the item renames the name.
pub fn reexported_names_of(
    lines: &[String],
    module: &str,
) -> Vec<String> {
    let joined: String = lines.join(" ");
    let text: String = joined.trim().to_string();
    let keyword_at: isize = index_of_units(&text, USE_KEYWORD, 0);
    let keyword_end: isize =
        keyword_at + isize::try_from(USE_KEYWORD.len()).expect("use keyword length fits in isize");
    let keyword_end_unit: usize =
        usize::try_from(keyword_end).expect("keyword offset plus three is non-negative");
    let after_keyword: usize = skip_spaces(&text, keyword_end_unit);
    let named = identifier_at(&text, after_keyword);
    let after_module: usize = skip_spaces(&text, named.end);
    let path_start: usize = if starts_with_at(&text, PATH_SEPARATOR, after_module) {
        after_module + PATH_SEPARATOR.len()
    } else {
        after_module
    };
    let written: String = slice_from_unit(&text, path_start).trim().to_string();
    let path: String = if written.ends_with(STATEMENT_END) {
        js_slice(&written, 0, -1)
    } else {
        written
    };
    let brace_at: isize = index_of_units(&path, OPENING_BRACE, 0);
    let closing_at: isize = last_index_of_units(&path, CLOSING_BRACE);
    let inner: String = js_slice(&path, brace_at + 1, closing_at);
    let listed: String = if brace_at == NOT_FOUND { path } else { inner };
    let mut names: Vec<String> = Vec::new();
    for leaf in listed.split(LEAF_SEPARATOR) {
        let name: String = leaf_name(leaf, module);
        if !name.is_empty() {
            names.push(name);
        }
    }
    return names;
}

/// Every name an old index's `pub use` items re-export,
/// each with the module its item names first.
pub fn reexported_items_of(text: &str) -> Vec<ReexportedItem> {
    let parsed: ParsedOldIndex = parse_old_index(text);
    let mut items: Vec<ReexportedItem> = Vec::new();
    for item in parsed.items {
        match item {
            OldItem::Mod {
                ..
            } => {}
            OldItem::Use {
                lines,
                module,
                ..
            } => {
                let names: Vec<String> = reexported_names_of(&lines, &module);
                if names.is_empty() {
                    continue;
                }
                items.push(ReexportedItem {
                    module,
                    names,
                });
            }
        }
    }
    return items;
}
