//! What:
//!  The `crate/folder` targets the files an index holds land in.
//! Why:
//!  An index holds files beside it and files below a folder its own `mod` lines declare,
//!  never a file of a nested folder no line declares.
//!  Planning rows are read before decided rows,
//!  each once in code unit order.
//!  Captured from `native-source-folder-placement-the-rows-an-index-reads.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { decidedTargetsOf, declaredNamesOf, rowTargetsOf } from './native-source-folder-placement-the-rows-an-index-reads.ts';
//! ```

/// Import placement records and the level helpers.
use crate::source_placement::{
    PlacementData,
    PlacementRow,
    SourceFile,
};
/// Import the old-index parser for declared names.
use crate::source_placement_old_index_parse::parse_old_index;
/// Import the shape of one item of an old index's body.
///
/// What:
///     `OldItem` is one body item of an old index,
///     either a `mod` line or a `use` item;
///     its sibling a bare line text would also match a `use` item's module path as a mode name.
/// Why:
///     only the `mod` lines of the index name folders it declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OldItem } from './native-one-index-per-target-folder-parts.ts';
/// ```
use crate::source_placement_old_index_parts::OldItem;
/// Import the directory helper and level key spelling.
use crate::source_placement_data_path_level::{
    key_of_standing_path,
    level_of_data_paths,
};
/// Import the directory part of a forward-slash path.
///
/// What:
///     `dirname_of` returns the folder part of a path,
///     `.` when the path has no separator;
///     its sibling in the standard library returns a `Path` instead of the forward-slash text.
/// Why:
///     whether an index holds a file depends on the folder that file's path names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname } from 'node:path';
/// ```
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import sorted maps and sets.
use std::collections::BTreeMap;
/// Import the sorted set of declared folder names.
///
/// What:
///     `BTreeSet<String>` is a sorted set of owned strings in one balanced tree;
///     its siblings `HashSet` keep no order and `Vec` keeps duplicates.
/// Why:
///     a file is held when the folder it stands in was declared by one of the index's `mod` lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const declaredFolders = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// Whether an index of a folder holds one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFolderHoldsTheFile({ path, folder, declaredFolders }: ...): boolean
/// ```
pub fn the_folder_holds_the_file(
    path: &str,
    folder: &str,
    declared_folders: &BTreeSet<String>,
) -> bool {
    // The folder the file's path names, or `.` at the source root level.
    let named: String = dirname_of(path);
    // The folder the file stands in.
    let standing: String = if named == "." {
        folder.to_string()
    } else {
        named
    };
    if standing == folder {
        return true;
    }
    // The start every path below the index folder carries.
    let prefix: String = if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    };
    if !standing.starts_with(&prefix) {
        return false;
    }
    // The file's folder below the index folder.
    let below: &str = &standing[prefix.len()..];
    if below.is_empty() {
        return false;
    }
    // The first segment of that folder, which a `mod` line declares.
    let declared: &str = match below.find('/') {
        Some(at) => &below[..at],
        None => below,
    };
    return declared_folders.contains(declared);
}

/// Every `crate/folder` the planning rows of a folder's files name,
/// sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowTargetsOf({ data, files, folder, declaredFolders }: ...): string[]
/// ```
pub fn row_targets_of(
    data: &PlacementData,
    files: &[SourceFile],
    folder: &str,
    declared_folders: &BTreeSet<String>,
) -> Vec<String> {
    // Each row's target, written the way the data writes it.
    let mut targets: BTreeSet<String> = BTreeSet::new();
    for file in files {
        if !the_folder_holds_the_file(&file.path, folder, declared_folders) {
            continue;
        }
        // The planning row for this file's module, when held.
        let row: Option<&PlacementRow> = data.placements.get(&file.module);
        if let Some(found_row) = row {
            if found_row.folder.is_empty() {
                targets.insert(found_row.crate_name.clone());
            } else {
                targets.insert(format!("{}/{}", found_row.crate_name, found_row.folder));
            }
        }
    }
    return targets.into_iter().collect();
}

/// The names one index declares with its `mod` lines,
/// once each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaredNamesOf({ text }: { text: string }): Set<string>
/// ```
pub fn declared_names_of(text: &str) -> BTreeSet<String> {
    // Each name a `mod` line of the index declares.
    let mut names: BTreeSet<String> = BTreeSet::new();
    for item in parse_old_index(text).items {
        if let OldItem::Mod(module_item) = item {
            names.insert(module_item.name);
        }
    }
    return names;
}

/// Every `crate/folder` the decided rows name for a folder's files,
/// sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decidedTargetsOf({ data, decided, files, folder, declaredFolders }: ...): string[]
/// ```
pub fn decided_targets_of(
    data: &PlacementData,
    decided: &BTreeMap<String, PlacementRow>,
    files: &[SourceFile],
    folder: &str,
    declared_folders: &BTreeSet<String>,
) -> Vec<String> {
    // The keys the decided map holds.
    let decided_keys: Vec<String> = decided.keys().cloned().collect();
    // The level the data's path keys carry.
    let level: String = level_of_data_paths(data, &decided_keys);
    // Each target a decided row names.
    let mut targets: BTreeSet<String> = BTreeSet::new();
    for file in files {
        if !the_folder_holds_the_file(&file.path, folder, declared_folders) {
            continue;
        }
        // The row that places this file at its path or its level key.
        let row: Option<&PlacementRow> = match decided.get(&file.path) {
            Some(found) => Some(found),
            None => {
                let key: String = key_of_standing_path(&file.path, &level);
                decided.get(&key)
            }
        };
        if let Some(found_row) = row {
            if found_row.folder.is_empty() {
                targets.insert(found_row.crate_name.clone());
            } else {
                targets.insert(format!("{}/{}", found_row.crate_name, found_row.folder));
            }
        }
    }
    return targets.into_iter().collect();
}
