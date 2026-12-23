//! What:
//!  The folder a file stands in with its targets,
//!  and the decided row that places it.
//! Why:
//!  A walk file of a nested folder takes that folder's targets,
//!  and a decided row is found at the file's own path or at the key carrying the data level.
//!  The target a row gives is also checked so a moved file finds its row again.
//!  Captured from `native-source-folder-placement-reading-where-a-file-stands.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { decidedRowOf, sourceFolderTargetsOf, theFolderTheFileStandsIn, theWholeFolderTheFileStandsIn } from './native-source-folder-placement-reading-where-a-file-stands.ts';
//! ```

/// Import placement records and target path helpers.
use crate::source_placement::{
    FolderTarget,
    PlacementData,
    PlacementRow,
    SourceFile,
    TheFolderAFileStandsIn,
};
/// Import the three readings of the level the data keys carry.
///
/// `level_of_data_paths` reads the level segment each data key begins with,
/// `key_of_standing_path` spells a path under `src/` the way the data keys do,
/// and `standing_twice_under` answers a second level-bearing key when the tree holds both.
use crate::source_placement_data_path_level::{
    key_of_standing_path,
    level_of_data_paths,
    standing_twice_under,
};
/// Import the group record naming each target folder's shelf.
///
/// What:
///     `TheGroupOfEachTargetFolder` is the parsed group file;
///     its sibling the raw manifest would make the reader parse shelves again at each use.
/// Why:
///     a row's target folder path and shelf are read from the group record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheGroupOfEachTargetFolder } from './source-placement-group-record.ts';
/// ```
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import the two path readers a placed file's row needs.
///
/// `target_folder_path` gives the path and shelf one target folder has after the move,
/// and `whole_path_of_row` the whole path of one row's file with its shelf or a refusal.
use crate::source_placement_the_path_a_placed_file_takes::{
    target_folder_path,
    whole_path_of_row,
};
/// Import sorted maps and sets for decided keys.
use std::collections::BTreeMap;
/// Import the sorted set of different path keys.
///
/// What:
///     `BTreeSet<String>` is a sorted set of owned strings in one balanced tree;
///     its siblings `HashSet` keep no order and `Vec` keeps duplicates.
/// Why:
///     a folder standing under two keys is looked up by path text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The directory part of a forward-slash path,
/// as Node's `path.dirname` returns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dirname(path: string): string {
///   const at = path.lastIndexOf('/');
///   return at < 0 ? '.' : at === 0 ? '/' : path.slice(0, at);
/// }
/// ```
pub fn dirname_of(path: &str) -> String {
    match path.rfind('/') {
        None => return ".".to_string(),
        Some(0) => return "/".to_string(),
        Some(at) => return path[..at].to_string(),
    }
}

/// The targets the data gives one source folder,
/// read at its path and at its level key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceFolderTargetsOf({ data, folder }: { data: PlacementData; folder: string }): FolderTarget[]
/// ```
pub fn source_folder_targets_of(
    data: &PlacementData,
    folder: &str,
) -> Vec<FolderTarget> {
    // The targets the data gives at the path the tree spells.
    if let Some(found) = data.folder_placement.get(folder) {
        return found.clone();
    }
    // The level the data's own keys carry, from folder keys alone here.
    let level: String = level_of_data_paths(data, &[]);
    // The path the data keys spell this folder with.
    let key: String = key_of_standing_path(folder, &level);
    return data
        .folder_placement
        .get(&key)
        .cloned()
        .unwrap_or_default();
}

/// The folder a file of a walk immediately stands in with the targets the data gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFolderTheFileStandsIn({ data, file, folder }: ...): TheFolderAFileStandsIn
/// ```
pub fn the_folder_the_file_stands_in(
    data: &PlacementData,
    file: &SourceFile,
    folder: &str,
) -> TheFolderAFileStandsIn {
    // The folder the file's path names, `.` for a file at the source root level.
    let named: String = dirname_of(&file.path);
    // The folder the file stands in, using the walk folder for `.`.
    let own_folder: String = if named == "." {
        folder.to_string()
    } else {
        named
    };
    return TheFolderAFileStandsIn {
        targets: source_folder_targets_of(data, &own_folder),
        folder: own_folder,
    };
}

/// One decided row and whether it was found by the file's current path key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DecidedRowAnswer = { row: PlacementRow; byKey: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecidedRowAnswer {
    /// The decided row that places the file.
    pub row: PlacementRow,
    /// Whether the row was found by the file's current path key.
    pub by_key: bool,
}

/// The decided row that places one file,
/// read from its key and target ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decidedRowOf({ file, decided, data, group, programCrate, sourceFolder }: ...): DecidedRowAnswer | undefined
/// ```
pub fn decided_row_of(
    file: &SourceFile,
    decided: &BTreeMap<String, PlacementRow>,
    data: &PlacementData,
    group: Option<&TheGroupOfEachTargetFolder>,
    program_crate: &str,
    source_folder: &str,
) -> Option<DecidedRowAnswer> {
    // The row keyed by the path the file stands at now.
    if let Some(by_key) = decided.get(&file.path) {
        return Some(DecidedRowAnswer {
            row: by_key.clone(),
            by_key: true,
        });
    }
    // The keys the decided map holds, for the twice-under check.
    let keys: BTreeSet<String> = decided.keys().cloned().collect();
    // The level the data's path keys carry.
    let decided_keys: Vec<String> = decided.keys().cloned().collect();
    let level: String = level_of_data_paths(data, &decided_keys);
    // The row's key as the tree spells it under the removed level.
    if let Some(under) = standing_twice_under(&file.path, &level, &keys)
        && let Some(row) = decided.get(&under)
    {
        return Some(DecidedRowAnswer {
            row: row.clone(),
            by_key: false,
        });
    }
    let group_found: &TheGroupOfEachTargetFolder = group?;
    for row in decided.values() {
        // The path this row gives the file, skipping rows whose target has no path.
        let whole = whole_path_of_row(
            row,
            group_found,
            program_crate,
            source_folder,
            &file.path,
        );
        if let Ok((path, _)) = whole
            && path == file.path
        {
            return Some(DecidedRowAnswer {
                row: row.clone(),
                by_key: false,
            });
        }
    }
    return None;
}

/// The row of a source folder the data places whole into the folder a file stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWholeFolderTheFileStandsIn({ data, group, folder, sourceFolder }: ...): { crate: string; folder: string } | undefined
/// ```
pub fn the_whole_folder_the_file_stands_in(
    data: &PlacementData,
    group: Option<&TheGroupOfEachTargetFolder>,
    folder: &str,
    source_folder: &str,
) -> Option<(String, String)> {
    let group_found: &TheGroupOfEachTargetFolder = group?;
    for targets in data.folder_placement.values() {
        if targets.len() != 1 {
            continue;
        }
        // The one target this source folder's files stand in.
        let target: String = match targets.first() {
            Some(entry) => entry.target.clone(),
            None => continue,
        };
        // Where the crate and folder meet.
        let slash_found: Option<usize> = target.find('/');
        let slash: usize = match slash_found {
            Some(at) if at > 0 => at,
            _ => continue,
        };
        let crate_name: String = target[..slash].to_string();
        let row_folder: String = target[slash + 1..].to_string();
        if row_folder.is_empty() {
            continue;
        }
        let path = target_folder_path(group_found, &crate_name, &row_folder, source_folder);
        if path.path == folder {
            return Some((crate_name, row_folder));
        }
    }
    return None;
}
