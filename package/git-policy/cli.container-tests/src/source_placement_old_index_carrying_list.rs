//! What:
//!  Carrying each old-index file-list entry to the target folder of its module.
//! Why:
//!  An entry names a file whose module the index's own `mod` lines declare,
//!  and a `#[path]` line mounts a file whose module keeps the declared name.
//!  Entries naming folders and unplaced modules are handled apart.
//!  Captured from `native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { carriedEntriesOf, moduleOfFileOf } from './native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts';
//! ```

/// Import the old-index records and finding shape.
use crate::source_placement_old_index_parts::{
    CarriedEntry,
    DeclaredModulePlacement,
    LineFinding,
    OldItem,
    ParsedOldIndex,
    UnsplitReason,
};
/// Import path block reading and the entry renaming helper.
///
/// `path_of_block` reads the `#[path]` value from the block above a declaration,
/// and `entry_renamed` swaps the file an index list entry names for its new one.
use crate::source_placement_old_index_carrying_body::path_of_block;
/// Import the helper that renames the file inside one list entry's line.
///
/// What:
///     `entry_renamed` replaces the backticked file name in a list entry
///     with the backticked name the entry takes in its new folder;
///     its sibling a whole-line replace would also hit a mention in a description.
/// Why:
///     a carried entry must name the file its module is now declared by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entryRenamed } from './native-one-index-per-target-folder-renaming.ts';
/// ```
use crate::source_placement_old_index_renaming::entry_renamed;
/// Import sorted maps for placements and module-file names.
use std::collections::BTreeMap;

/// The extension every Rust file's name ends with.
const RUST_EXTENSION: &str = ".rs";

/// The module each file of one old index is declared by,
/// as its list spells the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleOfFileOf({ parsed }: { parsed: ParsedOldIndex }): Map<string, string>
/// ```
pub fn module_of_file_of(parsed: &ParsedOldIndex) -> BTreeMap<String, String> {
    // The declared module name of each file.
    let mut module_of_file: BTreeMap<String, String> = BTreeMap::new();
    for item in &parsed.items {
        if let OldItem::Mod(module_item) = item {
            // The `#[path]` value above the declaration, when present.
            let path: String = path_of_block(&module_item.block);
            if path.is_empty() {
                module_of_file.insert(
                    format!("{}{RUST_EXTENSION}", module_item.name),
                    module_item.name.clone(),
                );
            } else {
                module_of_file.insert(path, module_item.name.clone());
            }
        }
    }
    return module_of_file;
}

/// The file's name without its last three characters,
/// as JavaScript's `slice(0, -3)` does.
fn without_last_three(file: &str) -> String {
    if file.len() < RUST_EXTENSION.len() {
        return String::new();
    }
    return file[..file.len() - RUST_EXTENSION.len()].to_string();
}

/// The carried list entries and findings of one old index.
pub struct CarriedEntries {
    /// The carried entries in old list order.
    pub carried: Vec<CarriedEntry>,
    /// The entries this reading refuses.
    pub findings: Vec<LineFinding>,
}

/// Carry every list entry of an old index to the target folder of its file's module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function carriedEntriesOf({ parsed, placements, moduleOfFile }: ...): CarriedEntries
/// ```
pub fn carried_entries_of(
    parsed: &ParsedOldIndex,
    placements: &BTreeMap<String, DeclaredModulePlacement>,
    module_of_file: &BTreeMap<String, String>,
) -> CarriedEntries {
    // The carried list entries.
    let mut carried: Vec<CarriedEntry> = Vec::new();
    // The entries this reading refuses.
    let mut findings: Vec<LineFinding> = Vec::new();
    for (at, entry) in parsed.entries.iter().enumerate() {
        // The entry's whole text over its lines.
        let entry_text: String = entry.lines.join("\n");
        let file: String = match &entry.file {
            Some(found) => found.clone(),
            None => {
                findings.push(LineFinding {
                    line: entry.line,
                    text: entry_text,
                    block: Vec::new(),
                    reason: UnsplitReason::CannotBeRead,
                });
                continue;
            }
        };
        if file.ends_with('/') {
            continue;
        }
        // The module the file is declared by in this index.
        let declared: String = module_of_file.get(&file).cloned().unwrap_or_default();
        // The module name the file carries itself.
        let own: String = without_last_three(&file);
        // The placement of the module the file belongs to.
        let placement_candidates = if declared.is_empty() {
            None
        } else {
            placements.get(&declared)
        };
        let placement: &DeclaredModulePlacement = match placement_candidates {
            Some(found) => found,
            None => match placements.get(&own) {
                Some(found) => found,
                None => {
                    findings.push(LineFinding {
                        line: entry.line,
                        text: entry_text,
                        block: Vec::new(),
                        reason: UnsplitReason::NamesNoPlacedModule,
                    });
                    continue;
                }
            },
        };
        // The entry's line with the file it names renamed.
        let first_line: &str = entry.lines.first().map(String::as_str).unwrap_or("");
        let head: String = entry_renamed(first_line, &file, &placement.target_module);
        // The entry's continuation lines, unchanged.
        let mut lines: Vec<String> = vec![head];
        for tail in entry.lines.iter().skip(1) {
            lines.push(tail.clone());
        }
        carried.push(CarriedEntry {
            target_folder: placement.target_folder.clone(),
            order: at,
            lines,
        });
    }
    return CarriedEntries {
        carried,
        findings,
    };
}
