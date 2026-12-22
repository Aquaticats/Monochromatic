//! What:
//!  The folders the plan's rows and source folder targets name as target
//!  folders,
//!  as paths under the crate's `src` folder.
//! Why:
//!  An old folder index standing in one of these folders is an index the move
//!  wrote there,
//!  and no index a source folder left behind.
//!  A shelf,
//!  the parent of a group folder,
//!  is held beside the folder it holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // targetFoldersOf({ data, stands }) in the-crate-split-rounds-left-sidecars-and-old-index-files-the-folders-the-rows-name.ts
//! ```

/// Import the shared placement card with facts.
use crate::split_rust_source_paths::PlacementDataWithTheFacts;
/// Import the target folder standing record.
use crate::split_rust_source_paths::WhereEachTargetFolderStands;
/// Import the existing target folder row lookup helper.
use crate::split_placement_destinations::target_folder_under_source;
/// Import the existing placement row record.
use crate::crate_loop_reading_steps::PlacementRow;
/// Import the existing row-based target folder map helper.
use crate::split_file_placement_target_folders::target_folders_of;
/// Import ordered sets for the folder paths.
use std::collections::BTreeSet;

/// The folders the plan's rows and source folders name as targets,
/// as paths under the crate's `src` folder,
/// with each group folder's shelf beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// targetFoldersOf({ data, stands });
/// ```
pub fn leftover_target_folders_of(
    data: &PlacementDataWithTheFacts,
    stands: &WhereEachTargetFolderStands,
) -> BTreeSet<String> {
    // The target folder paths found so far.
    let mut found: BTreeSet<String> = BTreeSet::new();
    // The rows of the data in the shape the existing row folder helper reads:
    // the same placements and decided rows, with the caller's standings.
    let row_data = PlacementDataWithTheFacts {
        placements: data.placements.clone(),
        folder_targets: data.folder_targets.clone(),
        stands: Some(stands.clone()),
        stands_problem: None,
        decided: data.decided.clone(),
        test_targets: None,
        lifted: Vec::new(),
        folded: Vec::new(),
        lifted_libraries_problem: None,
        tree: None,
        mover: None,
        mover_problem: None,
    };
    // Every target folder the placements and decided rows name.
    let row_folders = target_folders_of(&row_data);
    for path in row_folders.keys() {
        hold_target(&mut found, path.as_str());
    }
    // Every target folder a source folder row names, written `crate/folder`.
    for targets in data.folder_targets.values() {
        for target in targets {
            // Where the crate name ends and the folder name begins.
            let slash: Option<usize> = target.find('/');
            let slash_at: usize = match slash {
                Some(found_at) if found_at > 0 => found_at,
                _ => continue,
            };
            // The row the target string spells, with no file name of its own.
            let row = PlacementRow {
                crate_name: target[..slash_at].to_string(),
                folder: target[slash_at + 1..].to_string(),
                file: String::new(),
            };
            // Where that row's folder stands under the crate's `src`.
            let path: String = match target_folder_under_source(&row, &stands.stands) {
                Some(found_path) => found_path,
                None => continue,
            };
            hold_target(&mut found, path.as_str());
        }
    }
    return found;
}

/// One target folder's path and its shelf parent added to the set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdTarget({ found, path });
/// ```
fn hold_target(
    found: &mut BTreeSet<String>,
    path: &str,
) {
    if path.is_empty() {
        return;
    }
    let _ = found.insert(path.to_string());
    // Where the last slash stands, or no parent when the path has none.
    let above: &str = match path.rfind('/') {
        Some(at) => &path[..at],
        None => "",
    };
    if !above.is_empty() && above != path {
        let _ = found.insert(above.to_string());
    }
}
