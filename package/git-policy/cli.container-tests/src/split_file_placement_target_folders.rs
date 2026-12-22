//! What:
//!  The folders the plan names as target folders,
//!  each with the row that spells its path under `src`.
//! Why:
//!  A file standing in a target folder is a file the move already wrote there,
//!  and no row places what stands in one at the name it stands at.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // targetFoldersOf(data) in the-crate-split-rounds-left-placements-one-files-place.ts
//! ```

/// Import the shared placement data record.
use crate::split_rust_source_paths::PlacementDataWithTheFacts;
/// Import the target folder standing rule from the destination module.
use crate::split_placement_destinations::target_folder_under_source;
/// Import ordered maps for the target folder paths.
use std::collections::BTreeMap;

/// One target folder the plan's data names,
/// written as the row that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { crate: string; folder: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementTargetFolder {
    /// The crate the row names.
    pub crate_name: String,
    /// The target folder's own name.
    pub folder: String,
}

/// The folders the plan names as target folders,
/// each with the row that spells its path under `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// targetFoldersOf(data);
/// ```
pub fn target_folders_of(
    data: &PlacementDataWithTheFacts
) -> BTreeMap<String, PlacementTargetFolder> {
    // The folders found so far, by their paths under `src`.
    let mut found: BTreeMap<String, PlacementTargetFolder> = BTreeMap::new();
    // The target folder standings, or none when the group file was not read.
    let stands = match &data.stands {
        Some(value) => &value.stands,
        None => return found,
    };
    // Every row of the planning and decided maps, in data order.
    let rows = data
        .placements
        .values()
        .chain(data.decided.values());
    for row in rows {
        if row.folder.is_empty() {
            continue;
        }
        // The folder path this row's target stands at under `src`.
        let path: Option<String> = target_folder_under_source(row, stands);
        let folder_path: String = match path {
            Some(value) => value,
            None => continue,
        };
        if found.contains_key(&folder_path) {
            continue;
        }
        let _ = found.insert(
            folder_path,
            PlacementTargetFolder {
                crate_name: row.crate_name.clone(),
                folder: row.folder.clone(),
            },
        );
    }
    return found;
}
