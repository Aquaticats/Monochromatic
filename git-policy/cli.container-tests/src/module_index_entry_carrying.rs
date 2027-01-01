//! What:
//!  One old index's file list,
//!  each entry carried to the target folder of the file it names,
//!  and the module each file of the index is declared by.
//! Why:
//!  A list entry names a file whose module the index's own `mod` lines declare,
//!  through a `#[path]` attribute or its `.rs` name,
//!  and the entry must be renamed with that module.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { carriedEntriesOf, moduleOfFileOf } from './native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts';
//! ```

/// Import the block path reader and the placement and parsed-index records.
use crate::module_index_item_carrying::path_of_block;
/// Import the placement,
/// finding,
/// item and parsed-index records.
use crate::module_index_parts::{
    DeclaredModulePlacement,
    LineFinding,
    OldEntry,
    OldItem,
    ParsedOldIndex,
    UnsplitReason,
};
/// Import the carried entry records and their answer.
use crate::module_index_reading_parts::{
    CarriedEntriesAnswer,
    CarriedEntry,
};
/// Import the list entry renamer.
use crate::module_index_renaming::entry_renamed;
/// Import UTF-16 slicing that matches JavaScript string positions.
use crate::module_index_text_units::{
    js_slice,
    utf16_len,
};
/// Import ordered maps for the declared module of each file.
use std::collections::BTreeMap;

/// The extension every Rust file's name ends with.
const RUST_EXTENSION: &str = ".rs";

/// The module each file of one old index is declared by,
/// as its list would spell the file.
pub fn module_of_file_of(parsed: &ParsedOldIndex) -> BTreeMap<String, String> {
    let mut module_of_file: BTreeMap<String, String> = BTreeMap::new();
    for item in &parsed.items {
        match item {
            OldItem::Use {
                ..
            } => {}
            OldItem::Mod {
                block,
                name,
                ..
            } => {
                let path: String = path_of_block(block);
                let key: String = if path.is_empty() {
                    format!("{name}{RUST_EXTENSION}")
                } else {
                    path
                };
                module_of_file.insert(key, name.clone());
            }
        }
    }
    return module_of_file;
}

/// The file name one list entry writes with the Rust extension cut off,
/// following the captured JavaScript `slice(0, file.length - 3)`.
fn own_module_name(file: &str) -> String {
    let length: isize = isize::try_from(utf16_len(file)).expect("file name length fits in isize");
    let cut: isize =
        length - isize::try_from(RUST_EXTENSION.len()).expect("extension length fits in isize");
    return js_slice(file, 0, cut);
}

/// One old index's list entries,
/// each carried to the target folder of the file it names.
pub fn carried_entries_of(
    parsed: &ParsedOldIndex,
    placements: &BTreeMap<String, DeclaredModulePlacement>,
    module_of_file: &BTreeMap<String, String>,
) -> CarriedEntriesAnswer {
    let mut carried: Vec<CarriedEntry> = Vec::new();
    let mut findings: Vec<LineFinding> = Vec::new();
    for (at, entry) in parsed.entries.iter().enumerate() {
        let entry_: &OldEntry = entry;
        let file: Option<&String> = entry_.file.as_ref();
        let entry_text: String = entry_.lines.join("\n");
        let file_name: &String = match file {
            Some(found) => found,
            None => {
                findings.push(LineFinding {
                    line: entry_.line,
                    text: entry_text,
                    block: Vec::new(),
                    reason: UnsplitReason::CannotBeRead,
                });
                continue;
            }
        };
        if file_name.ends_with('/') {
            continue;
        }
        let declared: String = match module_of_file.get(file_name) {
            Some(found) => found.clone(),
            None => String::new(),
        };
        let own: String = own_module_name(file_name);
        let declared_placement: Option<&DeclaredModulePlacement> = if declared.is_empty() {
            None
        } else {
            placements.get(&declared)
        };
        let placement: &DeclaredModulePlacement = match declared_placement {
            Some(found) => found,
            None => match placements.get(&own) {
                Some(found) => found,
                None => {
                    findings.push(LineFinding {
                        line: entry_.line,
                        text: entry_text,
                        block: Vec::new(),
                        reason: UnsplitReason::NamesNoPlacedModule,
                    });
                    continue;
                }
            },
        };
        let first_line: String = entry_.lines.first().cloned().unwrap_or_default();
        let head: String = entry_renamed(&first_line, file_name, &placement.target_module);
        let mut lines: Vec<String> = vec![head];
        lines.extend(entry_.lines.iter().skip(1).cloned());
        carried.push(CarriedEntry {
            target_folder: placement.target_folder.clone(),
            order: at,
            lines,
        });
    }
    return CarriedEntriesAnswer {
        carried,
        findings,
    };
}
