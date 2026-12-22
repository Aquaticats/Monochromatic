//! What:
//!  The path one carried `use` item names and the rewrite for absolute paths.
//! Why:
//!  A `use` item may spell the whole crate path,
//!  so the carried module is found by its path
//!  segments,
//!  and an absolute path naming the old folder is rewritten to the target folder.
//!  These helpers stand apart from the carrier so each file stays under the size limit.
//!  Captured from `native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const USE_PATH_IN_LINE = /\buse\s+(?<path>...)/u;
//! ```

/// Import the old-index use item and placement record.
use crate::source_placement_old_index_parts::{
    DeclaredModulePlacement,
    OldUseItem,
};
/// Import sorted maps for placements.
use std::collections::BTreeMap;

/// Whether one character is whitespace as the TypeScript regex `\s` treats it.
pub(crate) fn is_regex_space(character: char) -> bool {
    return character.is_whitespace();
}

/// The whole path one line's `use` names,
/// past the keyword and its spacing.
pub(crate) fn use_path_in_line(line: &str) -> Option<String> {
    // The trimmed line the scan walks.
    let text: &str = line.trim();
    let bytes: &[u8] = text.as_bytes();
    let mut index: usize = 0;
    while index < bytes.len() {
        // Whether a name byte precedes this place and breaks a word boundary.
        let previous_is_name: bool = index > 0 && is_name_byte(bytes[index - 1]);
        if !previous_is_name && text[index..].starts_with("use") {
            let after_keyword: usize = index + 3;
            let rest_found: Option<&str> = text.get(after_keyword..);
            if let Some(rest_text) = rest_found {
                let mut chars = rest_text.chars();
                match chars.next() {
                    Some(character) if is_regex_space(character) => {
                        // The position where the path begins after whitespace.
                        let mut path_start: usize = after_keyword;
                        while let Some(next) = text[path_start..].chars().next() {
                            if !is_regex_space(next) {
                                break;
                            }
                            path_start += next.len_utf8();
                        }
                        if let Some(path) = read_use_path(text, path_start) {
                            return Some(path);
                        }
                    }
                    _ => {}
                }
            }
        }
        index += 1;
    }
    return None;
}

/// Whether one byte may stand in a Rust identifier.
fn is_name_byte(byte: u8) -> bool {
    return byte == b'_'
        || byte.is_ascii_lowercase()
        || byte.is_ascii_uppercase()
        || byte.is_ascii_digit();
}

/// Whether one byte may start a Rust identifier.
fn is_start_byte(byte: u8) -> bool {
    return byte == b'_'
        || byte.is_ascii_lowercase()
        || byte.is_ascii_uppercase();
}

/// Read an identifier run and following `::` segments from one place.
fn read_use_path(
    text: &str,
    from: usize,
) -> Option<String> {
    let bytes: &[u8] = text.as_bytes();
    if from >= bytes.len() || !is_start_byte(bytes[from]) {
        return None;
    }
    let mut at: usize = from;
    loop {
        while at < bytes.len() && is_name_byte(bytes[at]) {
            at += 1;
        }
        if text[at..].starts_with("::")
            && at + 2 < bytes.len()
            && is_start_byte(bytes[at + 2])
        {
            at += 2;
            continue;
        }
        break;
    }
    return Some(text[from..at].to_string());
}

/// The text after one `use` item's opening visibility and keyword.
pub(crate) fn without_use_item_opening(text: &str) -> String {
    // The text with leading whitespace cut.
    let trimmed: &str = text.trim_start();
    // The position after an optional `pub` keyword and its whitespace.
    let mut at: usize = 0;
    if trimmed.starts_with("pub") {
        let mut after_pub: usize = 3;
        let mut saw_space: bool = false;
        while let Some(character) = trimmed[after_pub..].chars().next() {
            if !is_regex_space(character) {
                break;
            }
            saw_space = true;
            after_pub += character.len_utf8();
        }
        if saw_space && trimmed[after_pub..].starts_with("use") {
            at = after_pub;
        }
    }
    if at == 0 && !trimmed.starts_with("use") {
        return trimmed.to_string();
    }
    // The position after the `use` keyword and its whitespace.
    let mut after_use: usize = at + 3;
    let mut saw_space: bool = false;
    while let Some(character) = trimmed[after_use..].chars().next() {
        if !is_regex_space(character) {
            break;
        }
        saw_space = true;
        after_use += character.len_utf8();
    }
    if !saw_space {
        return trimmed.to_string();
    }
    return trimmed[after_use..].to_string();
}

/// The module one `use` item names that a placement holds,
/// past crate/self/super.
pub(crate) fn placed_module_of(
    item: &OldUseItem,
    placements: &BTreeMap<String, DeclaredModulePlacement>,
) -> Option<String> {
    for line in &item.lines {
        // The path this line's `use` names, when it opens one.
        let path_found: Option<String> = use_path_in_line(line.trim());
        if let Some(named_path) = path_found {
            for segment in named_path.split("::") {
                if segment == "crate" || segment == "self" || segment == "super" {
                    continue;
                }
                if placements.contains_key(segment) {
                    return Some(segment.to_string());
                }
            }
        }
    }
    return None;
}

/// One line whose crate path names the index's own folder,
/// rewritten to a target folder.
pub(crate) fn absolute_use_rewritten(
    line: &str,
    folder_path: &str,
    placements: &BTreeMap<String, DeclaredModulePlacement>,
) -> String {
    if folder_path.is_empty() {
        return line.to_string();
    }
    // The prefix a path naming the index's own folder writes.
    let prefix: String = format!("crate::{folder_path}::");
    // The position the prefix stands at, when present.
    let at_found: Option<usize> = line.find(&prefix);
    let at: usize = match at_found {
        Some(found) => found,
        None => return line.to_string(),
    };
    // Everything after the prefix: the module and the rest of the path.
    let rest: &str = &line[at + prefix.len()..];
    // The module the rest names first.
    let module: &str = rest.split("::").next().unwrap_or("");
    if module.is_empty() {
        return line.to_string();
    }
    // The placement of that module, when this move places it.
    let placement_found: &DeclaredModulePlacement = match placements.get(module) {
        Some(found) => found,
        None => return line.to_string(),
    };
    // The segments naming the module's target folder.
    let target: String = placement_found
        .module_path
        .clone()
        .unwrap_or_else(|| return placement_found.target_folder.clone());
    return format!("{}crate::{target}::{rest}", &line[..at]);
}
