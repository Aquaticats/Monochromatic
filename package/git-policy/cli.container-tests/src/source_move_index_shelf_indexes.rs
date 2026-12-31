//! What:
//!  The index file of each shelf a move creates or adds a child to.
//! Why:
//!  A shelf index keeps every earlier child its `pub mod` lines declare and writes this move's children in the group file's order.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-top-docs-of-a-shelf.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { shelfTexts } from './native-source-folder-move-the-top-docs-of-a-shelf.ts';
//! ```

/// Import the file reader and narrow records.
use crate::source_move_index_files_and_paths::read_text_or_missing;
/// What:
///  `LIBRARY_SENTENCE_PREFIX` and `LIBRARY_SENTENCE_SUFFIX` are the words the crate root wraps a library folder's sentence in.
///  Its sibling `SourceMoveIndexError` is the refusal this reader returns.
/// Why:
///  the shelf index text is written with the same library sentence the crate root carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = LIBRARY_SENTENCE_PREFIX + name + LIBRARY_SENTENCE_SUFFIX;
/// ```
use crate::source_move_index_types::{
    LIBRARY_SENTENCE_PREFIX,
    LIBRARY_SENTENCE_SUFFIX,
    SourceMoveIndexError,
};
/// What:
///  `FilePlacement` is one placed file's source,
///  target folder,
///  module and shelf.
///  Its sibling `PlacementAnswer` holds every placement of one read.
/// Why:
///  the shelf index is written from the placements that land on that shelf.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placement: FilePlacement = answer.placements[0];
/// ```
use crate::source_placement::FilePlacement;
/// What:
///  `TheGroupOfEachTargetFolder` is the recorded group of every target folder a move writes to.
///  Its sibling `FilePlacement` carries one file's shelf rather than each folder's group.
/// Why:
///  each shelf index sentence is chosen from the group record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const group: TheGroupOfEachTargetFolder = { ... };
/// ```
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import the UTF-16 comparator.
use monochromatic_javascript_text::javascript_order as compare_utf16;
/// What:
///  `BTreeMap` is a sorted map from one shelf name to its index text.
///  Its sibling `HashMap` would give those shelves no stable order.
/// Why:
///  the shelf indexes are collected keyed by shelf name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = new Map<string, string>();
/// ```
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of child names a shelf index lists.
///  Its sibling `HashSet` would give those names no stable order.
/// Why:
///  each child is listed once in the shelf index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const children = new Set<string>();
/// ```
use std::collections::BTreeSet;
/// What:
///  `Path` is a borrowed filesystem path.
///  Its sibling `PathBuf` is owned and would outlive the call that built it.
/// Why:
///  the input holds the crate root as a borrowed path for the one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateRoot: string = '...';
/// ```
use std::path::Path;

/// The child declaration one shelf index line writes,
/// when the line is a plain `pub mod` declaration.
fn child_declaration(line: &str) -> Option<String> {
    let trimmed: &str = line.trim_start();
    let rest: &str = trimmed.strip_prefix("pub mod ")?;
    let name: &str = rest.strip_suffix(';')?;
    if name.is_empty() {
        return None;
    }
    for character in name.chars() {
        if !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_') {
            return None;
        }
    }
    return Some(name.to_string());
}

/// The child lines one shelf index carries,
/// in the group file's order and code unit order after it.
fn declared_lines(
    shelf: &str,
    folders: &BTreeSet<String>,
    group: &TheGroupOfEachTargetFolder,
    standing: &[String],
) -> Vec<String> {
    // The order the shelf's own row gives its children.
    let empty_order: Vec<String> = Vec::new();
    let order: &Vec<String> = match group.shelves.get(shelf) {
        Some(found) => &found.children,
        None => &empty_order,
    };
    // Every child folder the index declares,
    // once.
    let mut every: Vec<String> = Vec::new();
    for name in standing.iter().chain(folders.iter()) {
        if !every.contains(name) {
            every.push(name.clone());
        }
    }
    every.sort_by(|left, right| {
        let left_at: Option<usize> = order.iter().position(|one| return one == left);
        let right_at: Option<usize> = order.iter().position(|one| return one == right);
        return match (left_at, right_at) {
            (None, None) => {
                if compare_utf16(left, right) == std::cmp::Ordering::Less {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                }
            }
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (Some(_), None) => std::cmp::Ordering::Less,
            (Some(left_position), Some(right_position)) => left_position.cmp(&right_position),
        };
    });
    return every
        .iter()
        .map(|folder| return format!("pub mod {folder};"))
        .collect();
}

/// The text of a shelf index the move creates.
fn a_new_shelf_index_text(
    shelf: &str,
    folders: &BTreeSet<String>,
    group: &TheGroupOfEachTargetFolder,
) -> String {
    // The sentence the new index opens with.
    let purpose: String = match group.shelves.get(shelf) {
        Some(found) => found.purpose.clone(),
        None => format!("{LIBRARY_SENTENCE_PREFIX}{shelf}{LIBRARY_SENTENCE_SUFFIX}"),
    };
    // The file's lines.
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("//! {purpose}"));
    lines.push(String::new());
    lines.extend(declared_lines(shelf, folders, group, &[]));
    lines.push(String::new());
    return lines.join("\n");
}

/// One shelf index's text with this move's child lines where the first declaration stood.
fn shelf_index_text(
    before: &str,
    shelf: &str,
    folders: &BTreeSet<String>,
    group: &TheGroupOfEachTargetFolder,
) -> String {
    let before_lines: Vec<String> = before.split('\n').map(String::from).collect();
    // The child names the standing index already declares.
    let mut standing: Vec<String> = Vec::new();
    for line in &before_lines {
        if let Some(name) = child_declaration(line) {
            standing.push(name);
        }
    }
    let declarations: Vec<String> = declared_lines(shelf, folders, group, &standing);
    let first_at: Option<usize> = before_lines
        .iter()
        .position(|line| return child_declaration(line).is_some());
    let first_index: usize = match first_at {
        Some(found) => found,
        None => {
            let mut rebuilt: Vec<String> = before_lines;
            rebuilt.extend(declarations);
            return rebuilt.join("\n");
        }
    };
    // The rebuilt lines with the declarations in the first declaration's place.
    let mut rebuilt: Vec<String> = Vec::new();
    for (at, line) in before_lines.iter().enumerate() {
        if child_declaration(line).is_none() {
            rebuilt.push(line.clone());
            continue;
        }
        if at == first_index {
            rebuilt.extend(declarations.iter().cloned());
        }
    }
    return rebuilt.join("\n");
}

/// The index file of each shelf this move creates or adds a child to.
pub fn shelf_texts(
    crate_root: &Path,
    placements: &[FilePlacement],
    group: &TheGroupOfEachTargetFolder,
    texts: &BTreeMap<String, String>,
) -> Result<Vec<(String, String)>, SourceMoveIndexError> {
    // The child folders each shelf gains,
    // in first-seen shelf order.
    let mut children: Vec<(String, BTreeSet<String>)> = Vec::new();
    for placement in placements {
        let shelf: &str = match placement.shelf.as_deref() {
            Some(found) => found,
            None => continue,
        };
        let mut found: Option<usize> = None;
        for (at, entry) in children.iter().enumerate() {
            if entry.0 == shelf {
                found = Some(at);
                break;
            }
        }
        match found {
            Some(at) => {
                children[at].1.insert(placement.target_folder.clone());
            }
            None => {
                let mut folders: BTreeSet<String> = BTreeSet::new();
                folders.insert(placement.target_folder.clone());
                children.push((shelf.to_string(), folders));
            }
        }
    }
    // Each shelf's name,
    // index path and gained children.
    let mut shelves: Vec<(String, String, BTreeSet<String>)> = Vec::new();
    for (shelf, folders) in children {
        let placement: &FilePlacement = match placements
            .iter()
            .find(|one| return one.shelf.as_deref() == Some(shelf.as_str()))
        {
            Some(found) => found,
            None => continue,
        };
        let segments: Vec<&str> = placement.module_path.split("::").collect();
        let folder: String = if segments.is_empty() {
            String::new()
        } else {
            segments[..segments.len() - 1].join("/")
        };
        shelves.push((shelf, format!("src/{folder}/mod.rs"), folders));
    }
    // The index text each shelf stands with before the move.
    let mut standings: Vec<(String, Option<String>)> = Vec::new();
    for (_, path, _) in &shelves {
        if texts.contains_key(path) || standings.iter().any(|entry| return entry.0 == *path) {
            continue;
        }
        let standing: Option<String> = read_text_or_missing(&crate_root.join(path))?;
        standings.push((path.clone(), standing));
    }
    // Each written shelf index.
    let mut written: Vec<(String, String)> = Vec::new();
    for (shelf, path, folders) in &shelves {
        let standing: Option<String> = match texts.get(path) {
            Some(found) => Some(found.clone()),
            None => {
                let mut found: Option<String> = None;
                for entry in &standings {
                    if entry.0 == *path {
                        found = entry.1.clone();
                        break;
                    }
                }
                found
            }
        };
        let next: String = match &standing {
            Some(before) => shelf_index_text(before, shelf, folders, group),
            None => a_new_shelf_index_text(shelf, folders, group),
        };
        if standing.as_deref() != Some(next.as_str()) {
            let mut replaced: bool = false;
            for entry in written.iter_mut() {
                if entry.0 == *path {
                    entry.1 = next.clone();
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                written.push((path.clone(), next));
            }
        }
    }
    return Ok(written);
}
