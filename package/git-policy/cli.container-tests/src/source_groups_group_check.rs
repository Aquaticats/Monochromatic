//! What:
//!  Every way the group record disagrees with the placement data,
//!  the decided rows and the lifts file.
//! Why:
//!  The check judges the checkout's record and a fixture's record alike,
//!  and refuses every disagreement in the TypeScript order with one sentence per finding.
//!  Captured from `the-group-of-each-target-folder-checking-the-record.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { findingsOfTheGroup, checkTheGroupOfThePlacementData } from './the-group-of-each-target-folder.ts';
//! ```

/// Import the group record and its refusal.
use crate::source_groups_group_record::OrderedGroupRecord;
/// Import the placement lists.
use crate::source_groups_group_row_sources::PlacementLists;
/// Import the sentence rules.
use crate::source_groups_group_sentence_rules::{
    begins_as_placeholder,
    is_one_sentence,
    only_repeats_the_folder_name,
};
/// Import the shelf kind and shared refusal.
use crate::source_placement_group_record::ShelfKind;
/// Import the shared refusal type.
use crate::source_placement_reading_the_group_record::GroupRecordError;
/// Import maps for shelf and folder lookups.
use std::collections::BTreeMap;

/// The words Rust keeps for itself,
/// which are no module name even when they read like one.
const RUST_KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "if", "impl", "in",
    "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Whether a name is a lowercase Rust module name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isARustModuleName({ name: 'the_group_of_each_target_folder' });
/// ```
fn is_a_rust_module_name(name: &str) -> bool {
    // The name's first character.
    let mut characters = name.chars();
    let first: char = match characters.next() {
        Some(found) => found,
        None => return false,
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    for character in characters {
        let is_letter = character.is_ascii_lowercase();
        let is_digit = character.is_ascii_digit();
        if !is_letter && !is_digit && character != '_' {
            return false;
        }
    }
    return true;
}

/// Every disagreement between the record and the placement lists,
/// in the order the TypeScript checks meet it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// findingsOfTheGroup({ theGroup, placement })
/// ```
pub fn findings_of_the_group(
    the_group: &OrderedGroupRecord,
    placement: &PlacementLists,
) -> Vec<String> {
    // Every finding in the order the checks meet it.
    let mut findings: Vec<String> = Vec::new();
    // The shelf that names each folder; a later one replaces it for lookup.
    let mut shelf_of_folder: BTreeMap<String, String> = BTreeMap::new();
    for (name, shelf) in &the_group.shelves {
        for child in &shelf.children {
            if let Some(named) = shelf_of_folder.get(child) {
                findings.push(format!(
                    "the folder {child} stands under two shelves: {named} and {name}"
                ));
            }
            let _ = shelf_of_folder.insert(child.clone(), name.clone());
        }
    }
    // The folder each lifted library's own folders stand under.
    let mut lifted_folder_of: BTreeMap<String, String> = BTreeMap::new();
    for (crate_name, library) in &the_group.libraries {
        if library.stands == "lifted" {
            let _ = lifted_folder_of.insert(crate_name.clone(), library.spelled_as.clone());
        }
    }
    // The shelves and rows as lookups, keyed by their names.
    let shelf_names: BTreeMap<&str, &crate::source_placement_group_record::Shelf> = the_group
        .shelves
        .iter()
        .map(|(name, shelf)| return (name.as_str(), shelf))
        .collect();
    let row_lookup: BTreeMap<&str, &crate::source_placement_group_record::TargetRow> = the_group
        .rows
        .iter()
        .map(|(key, row)| return (key.as_str(), row))
        .collect();
    for (key, row) in &the_group.rows {
        if !placement.targets.contains(key) {
            findings.push(format!(
                "the row {key} names a target folder no row source holds"
            ));
        }
        match row.what_it_holds.as_deref() {
            None => findings.push(format!(
                "the row {key} holds no sentence saying what it holds"
            )),
            Some(sentence) if sentence.trim().is_empty() => {
                findings.push(format!(
                    "the row {key} holds no sentence saying what it holds"
                ));
            }
            Some(sentence) => {
                if !is_one_sentence(sentence) {
                    findings.push(format!(
                        "the row {key} says what it holds in more than one sentence"
                    ));
                } else if begins_as_placeholder(sentence) {
                    findings.push(format!(
                        "the row {key} says what it holds in a placeholder sentence beginning \"to be named\""
                    ));
                } else if only_repeats_the_folder_name(sentence, &row.folder) {
                    findings.push(format!(
                        "the row {key} says what it holds in words that only repeat the folder's name"
                    ));
                }
            }
        }
        if let Some(lifted) = lifted_folder_of.get(&row.crate_name) {
            if row.stands_under != *lifted {
                findings.push(format!(
                    "the row {key} stands under {} and the lifted library {} stands under {lifted}",
                    row.stands_under, row.crate_name
                ));
            }
            continue;
        }
        if !shelf_names.contains_key(row.stands_under.as_str()) {
            findings.push(format!(
                "the row {key} stands under {}, which is no shelf of this file",
                row.stands_under
            ));
            continue;
        }
        let named: Option<&String> = shelf_of_folder.get(&row.folder);
        if named.map(String::as_str) != Some(row.stands_under.as_str()) {
            let named_text: &str = named.map(String::as_str).unwrap_or("undefined");
            findings.push(format!(
                "the row {key} says {} and the shelf that names it says {named_text}",
                row.stands_under
            ));
        }
    }
    for one in &placement.targets {
        if !row_lookup.contains_key(one.as_str()) {
            findings.push(format!("the target folder {one} has no row"));
        }
        // The crate and folder of the target key.
        let mut parts = one.split('/');
        let crate_name: &str = parts.next().unwrap_or("");
        let folder: &str = parts.next().unwrap_or("");
        if lifted_folder_of.contains_key(crate_name) {
            continue;
        }
        if !shelf_of_folder.contains_key(folder) {
            findings.push(format!("the target folder {one} stands under no shelf"));
        }
    }
    for (name, shelf) in &the_group.shelves {
        let children: &Vec<String> = &shelf.children;
        if shelf.kind == ShelfKind::Group {
            if children.len() < 2 {
                findings.push(format!(
                    "the group {name} holds one folder only, and a group holds two or more"
                ));
            }
            if children.contains(name) {
                findings.push(format!(
                    "the group {name} holds a folder named for the group itself, which the mover and the split's reader place at different paths: give the folder that keeps the old contents a name of its own"
                ));
            }
        }
        if shelf.kind == ShelfKind::Entry && (children.len() != 1 || children.first() != Some(name))
        {
            findings.push(format!(
                "the entry {name} is no entry of one folder named for itself"
            ));
        }
        // The shelf's own name and each child's name.
        let mut spelled_names: Vec<&str> = vec![name.as_str()];
        for child in children {
            spelled_names.push(child.as_str());
        }
        for spelled in spelled_names {
            if !is_a_rust_module_name(spelled) || RUST_KEYWORDS.contains(&spelled) {
                findings.push(format!("{spelled} is no Rust module name"));
            }
        }
    }
    for (crate_name, library) in &the_group.libraries {
        let spelled_crate: String = crate_name.replace('-', "_");
        if library.spelled_as != spelled_crate {
            findings.push(format!(
                "the crate {crate_name} is spelled {}",
                library.spelled_as
            ));
        }
        let prefix: String = format!("{crate_name}/");
        let under: Vec<&String> = placement
            .targets
            .iter()
            .filter(|one| return one.starts_with(&prefix))
            .collect();
        if library.holds_target_folders != !under.is_empty() {
            let no_word: &str = if library.holds_target_folders {
                ""
            } else {
                "no "
            };
            findings.push(format!(
                "the library {crate_name} says it holds {no_word}target folders and the data holds {}",
                under.len()
            ));
        }
        if !library.holds_target_folders || library.stands != "lifted" {
            continue;
        }
        for one in under {
            let row = row_lookup.get(one.as_str());
            if let Some(found) = row
                && found.stands_under != library.spelled_as
            {
                findings.push(format!(
                    "the library folder {one} does not stand under {}",
                    library.spelled_as
                ));
            }
        }
    }
    // The folded set then the lifted order.
    let mut listed_crates: Vec<&String> = Vec::new();
    for crate_name in &placement.folded {
        listed_crates.push(crate_name);
    }
    for crate_name in &placement.lifted {
        listed_crates.push(crate_name);
    }
    let library_names: BTreeMap<&str, ()> = the_group
        .libraries
        .iter()
        .map(|(name, _)| return (name.as_str(), ()))
        .collect();
    for crate_name in listed_crates {
        if !library_names.contains_key(crate_name.as_str()) {
            findings.push(format!(
                "the crate {crate_name} has no library row in the record"
            ));
        }
    }
    return findings;
}

/// Check the record whole and refuse it with every finding when it disagrees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkTheGroupOfThePlacementData({ theGroup, placement })
/// ```
pub fn check_the_group_of_the_placement_data(
    the_group: &OrderedGroupRecord,
    placement: &PlacementLists,
) -> Result<(), GroupRecordError> {
    let findings: Vec<String> = findings_of_the_group(the_group, placement);
    if findings.is_empty() {
        return Ok(());
    }
    return Err(GroupRecordError::new(findings));
}
