//! What:
//!  One old index's body,
//!  each `mod` line and `use` item carried to the target folder the placement gives it.
//! Why:
//!  A carried line keeps its block of docs and attributes,
//!  is renamed for its target folder,
//!  and answers the names it re-exports;
//!  an unplaceable line becomes a finding instead of being dropped.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { carriedItemsOf, pathOfBlock } from './native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts';
//! ```

/// Import line readers for path values and use paths.
use crate::module_index_line_declarations::path_value_in;
/// Import the placement record.
use crate::module_index_parts::DeclaredModulePlacement;
/// Import UTF-16 helpers for the use-path scanner.
use crate::module_index_text_units::{
    char_at,
    slice_units,
};
/// Import ordered maps for placements.
use std::collections::BTreeMap;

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

/// Whether one UTF-16 code unit is a JavaScript regex word character.
fn is_word_unit(unit: u16) -> bool {
    return is_identifier_part_unit(unit);
}

/// Whether one unit position starts JavaScript regex whitespace.
fn is_space_at(
    text: &str,
    unit: usize,
) -> bool {
    let character: Option<char> = char_at(text, unit);
    return match character {
        Some(found) => found.is_whitespace(),
        None => false,
    };
}

/// The first whole `use` path in one line,
/// matching the captured TypeScript regular expression.
fn use_path_in_line(line: &str) -> Option<String> {
    let trimmed: &str = line.trim();
    let units: Vec<u16> = trimmed.encode_utf16().collect();
    let length: usize = units.len();
    let use_letters: [u16; 3] = [b'u' as u16, b's' as u16, b'e' as u16];
    let mut at: usize = 0;
    while at + 3 < length {
        let has_boundary: bool = at == 0 || !is_word_unit(units[at - 1]);
        let matches_use: bool = units[at..at + 3] == use_letters;
        if has_boundary && matches_use && is_space_at(trimmed, at + 3) {
            let mut path_start: usize = at + 3;
            while path_start < length && is_space_at(trimmed, path_start) {
                path_start += 1;
            }
            if path_start < length && is_identifier_start_unit(units[path_start]) {
                let mut end: usize = path_start + 1;
                while end < length && is_identifier_part_unit(units[end]) {
                    end += 1;
                }
                loop {
                    let has_separator: bool = end + 2 < length
                        && units[end] == b':' as u16
                        && units[end + 1] == b':' as u16;
                    let starts_segment: bool =
                        has_separator && is_identifier_start_unit(units[end + 2]);
                    if !starts_segment {
                        break;
                    }
                    end += 3;
                    while end < length && is_identifier_part_unit(units[end]) {
                        end += 1;
                    }
                }
                return Some(slice_units(trimmed, path_start, end));
            }
        }
        at += 1;
    }
    return None;
}

/// The module one `use` item's path names,
/// when its first identifier is no module of the crate's path.
pub(crate) fn placed_module_of(
    item_lines: &[String],
    placements: &BTreeMap<String, DeclaredModulePlacement>,
) -> Option<String> {
    for line in item_lines {
        let path: String = match use_path_in_line(line) {
            Some(found) => found,
            None => continue,
        };
        for segment in path.split("::") {
            if segment == "crate" || segment == "self" || segment == "super" {
                continue;
            }
            if placements.contains_key(segment) {
                return Some(segment.to_string());
            }
        }
    }
    return None;
}

/// The `#[path]` value one declaration's block carries,
/// or an empty string when it carries none.
pub fn path_of_block(block: &[String]) -> String {
    for line in block {
        let value: String = path_value_in(line);
        if !value.is_empty() {
            return value;
        }
    }
    return String::new();
}

/// One line whose `crate::` path names the index's own folder,
/// rewritten to the target folder its first placed module lands in.
pub(crate) fn absolute_use_rewritten(
    line: &str,
    folder_path: &str,
    placements: &BTreeMap<String, DeclaredModulePlacement>,
) -> String {
    if folder_path.is_empty() {
        return String::from(line);
    }
    let prefix: String = format!("crate::{folder_path}::");
    let at: usize = match line.find(&prefix) {
        Some(found) => found,
        None => return String::from(line),
    };
    let rest: &str = &line[at + prefix.len()..];
    let mut parts = rest.split("::");
    let module: &str = match parts.next() {
        Some(found) => found,
        None => return String::from(line),
    };
    let placement: &DeclaredModulePlacement = match placements.get(module) {
        Some(found) => found,
        None => return String::from(line),
    };
    let target: &str = match placement.module_path.as_deref() {
        Some(found) => found,
        None => placement.target_folder.as_str(),
    };
    let mut joined: Vec<&str> = vec![module];
    joined.extend(parts);
    return format!("{}crate::{target}::{}", &line[..at], joined.join("::"));
}

/// The text one `use` item writes after its optional `pub` visibility,
/// `use` keyword and whitespace.
pub(crate) fn after_use_item_opening(text: &str) -> String {
    let trimmed: &str = text.trim_start();
    let mut at: usize = 0;
    if trimmed.starts_with("pub") {
        let after_pub: usize = 3;
        let mut after_space: usize = after_pub;
        while after_space < trimmed.len()
            && trimmed[after_space..]
                .chars()
                .next()
                .is_some_and(char::is_whitespace)
        {
            let width: usize = trimmed[after_space..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(0);
            after_space += width;
        }
        if after_space == after_pub || !trimmed[after_space..].starts_with("use") {
            return String::from(trimmed);
        }
        at = after_space;
    } else if !trimmed.starts_with("use") {
        return String::from(trimmed);
    }
    let after_use: usize = at + 3;
    let mut after_space: usize = after_use;
    while after_space < trimmed.len()
        && trimmed[after_space..]
            .chars()
            .next()
            .is_some_and(char::is_whitespace)
    {
        let width: usize = trimmed[after_space..]
            .chars()
            .next()
            .map(char::len_utf8)
            .unwrap_or(0);
        after_space += width;
    }
    if after_space == after_use {
        return String::from(trimmed);
    }
    return String::from(&trimmed[after_space..]);
}
