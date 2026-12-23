//! What:
//!  Every target folder one folder's own index goes into,
//!  and the one folder it becomes whole.
//! Why:
//!  The folder's own entry names one target,
//!  and each row of a file the index holds may name another,
//!  so the command and the move ask this one reading and cannot drift apart.
//!  A folder with several targets and no single named target answers no found target.
//!  Captured from `native-source-folder-placement-the-target-folders-of-an-index.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { indexTargetFoldersOf, indexTargetOf } from './native-source-folder-placement-the-target-folders-of-an-index.ts';
//! ```

/// Import the data refusal and placement records.
use crate::source_placement::{
    FolderTarget,
    PlacementData,
    PlacementDataError,
    PlacementRow,
    SourceFile,
};
/// Import folder target name splitting.
use crate::source_placement_reading_the_planning_data::folder_named;
/// Import the row target and declared name readers.
use crate::source_placement_the_rows_an_index_reads::{
    decided_targets_of,
    declared_names_of,
    row_targets_of,
};
/// Import sorted maps and sets.
use std::collections::BTreeMap;
/// Import the sorted set that keeps each target once.
///
/// What:
///     `BTreeSet<String>` is a sorted set of owned strings in one balanced tree;
///     its siblings `HashSet` keep no order and `Vec` keeps duplicates.
/// Why:
///     two files of the folder may land in the same target folder,
///     whose index is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// Every `crate/folder` one folder's own index goes into,
/// sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexTargetFoldersOf({ data, decided, files, folder, text, folderTargets }: ...): string[]
/// ```
pub fn index_target_folders_of(
    data: &PlacementData,
    decided: &BTreeMap<String, PlacementRow>,
    files: &[SourceFile],
    folder: &str,
    text: &str,
    folder_targets: &[FolderTarget],
) -> Vec<String> {
    // The names the index declares with its `mod` lines.
    let declared_folders: BTreeSet<String> = declared_names_of(text);
    // Each target named by the folder's planning rows.
    let mut rows: BTreeSet<String> =
        row_targets_of(data, files, folder, &declared_folders)
            .into_iter()
            .collect();
    // Add each target named by decided rows.
    for target in decided_targets_of(data, decided, files, folder, &declared_folders) {
        rows.insert(target);
    }
    // Every target the index's declarations and the folder's own entry name.
    let mut named: BTreeSet<String> = rows;
    if folder_targets.len() == 1
        && let Some(only) = folder_targets.first()
    {
        named.insert(only.target.clone());
    }
    return named.into_iter().collect();
}

/// Where one folder's own index goes,
/// and what names the folders when it goes nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexTargetChoice = { found: boolean; crate: string; folder: string; fromTheRow: boolean; rows: string[]; everyTarget: FolderTarget[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexTargetChoice {
    /// Whether the folder has one target folder at all.
    pub found: bool,
    /// The target folder's crate when found.
    pub crate_name: String,
    /// The target folder's name when found.
    pub folder: String,
    /// Whether the data's folder row gave the target.
    pub from_the_row: bool,
    /// Every target folder the folder's rows name.
    pub rows: Vec<String>,
    /// Every target the data's folder row gives.
    pub every_target: Vec<FolderTarget>,
}

/// Where one folder's own index goes,
/// and what names the folders when it goes nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexTargetOf({ data, decided, files, folder, folderTargets, text }: ...): IndexTargetChoice
/// ```
pub fn index_target_of(
    data: &PlacementData,
    decided: &BTreeMap<String, PlacementRow>,
    files: &[SourceFile],
    folder: &str,
    folder_targets: &[FolderTarget],
    text: &str,
) -> Result<IndexTargetChoice, PlacementDataError> {
    // The one target the folder's own row gives, when it gives one.
    let from_the_row: bool = folder_targets.len() == 1;
    // Every target the files of the folder land in.
    let named: Vec<String> = index_target_folders_of(
        data,
        decided,
        files,
        folder,
        text,
        folder_targets,
    );
    // The one target the index's own target is read from.
    let only: Option<String> = if named.len() == 1 {
        named.first().cloned()
    } else {
        None
    };
    match only {
        Some(target) => {
            let (crate_name, target_folder) = folder_named(&target)?;
            return Ok(IndexTargetChoice {
                found: true,
                crate_name,
                folder: target_folder,
                from_the_row,
                rows: named,
                every_target: folder_targets.to_vec(),
            });
        }
        None => {
            return Ok(IndexTargetChoice {
                found: false,
                crate_name: String::new(),
                folder: String::new(),
                from_the_row,
                rows: named,
                every_target: folder_targets.to_vec(),
            });
        }
    }
}
