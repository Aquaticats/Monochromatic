//! What:
//!  The keys a placement row's target folder is found by,
//!  and the path under a crate's `src` folder that folder stands at.
//! Why:
//!  A row names a folder's own name and a file name,
//!  and every placement reading compares those keys and target paths.
//!  Shared folder and standing key helpers are reused from the crate-loop
//!  placement row reader instead of being copied.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placement-rules-the-folder-a-row-names.ts
//! ```

/// Import the current placement data and target shelf records.
use crate::crate_loop_placement_data::TargetStands;
/// Import the placement row record.
use crate::crate_loop_reading_steps::PlacementRow;

/// Re-export the shared folder name,
/// standing key and whole-folder helpers.
pub use crate::crate_loop_placement_rows_helpers::{
    folder_name_of,
    standing_key,
    whole_folder_at_of,
};

/// Where one row's target folder stands inside its crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetFolderStanding {
    /// The folder's path inside its crate,
    /// and the empty text for a file the row puts at the crate's root.
    pub folder: String,
    /// The `crate/folder` key the shelf file holds no row for,
    /// absent when it holds one.
    pub missing: Option<String>,
}

/// The folder path one row's target folder stands at inside its crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stands.standingOf(row);
/// ```
pub fn standing_of(
    row: &PlacementRow,
    stands: &TargetStands,
) -> TargetFolderStanding {
    if row.folder.is_empty() {
        return TargetFolderStanding {
            folder: String::new(),
            missing: None,
        };
    }
    let key: String = format!("{}/{}", row.crate_name, row.folder);
    let shelf: &String = match stands.shelf_of.get(&key) {
        Some(found) => found,
        None => {
            return TargetFolderStanding {
                folder: String::new(),
                missing: Some(key),
            };
        }
    };
    if stands.lifted_crates.contains(&row.crate_name) {
        return TargetFolderStanding {
            folder: row.folder.clone(),
            missing: None,
        };
    }
    let above: &str = if shelf == &row.folder {
        ""
    } else {
        shelf.as_str()
    };
    let folder: String = if above.is_empty() {
        row.folder.clone()
    } else {
        format!("{above}/{}", row.folder)
    };
    return TargetFolderStanding {
        folder,
        missing: None,
    };
}

/// The folder a lifted library's files stand under,
/// named as the group file spells that library's crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spelledFolderOf({ crate, stands });
/// ```
pub fn spelled_folder_of(
    crate_name: &str,
    stands: &TargetStands,
) -> Option<String> {
    for (spelled, name) in &stands.crate_of_spelled_folder {
        if name == crate_name {
            return Some(spelled.clone());
        }
    }
    return None;
}

/// The folder one row's target stands in,
/// as a path under the crate's `src` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// targetFolderUnderSource({ row, stands });
/// ```
pub fn target_folder_under_source(
    row: &PlacementRow,
    stands: &TargetStands,
) -> Option<String> {
    let standing: TargetFolderStanding = standing_of(row, stands);
    if standing.missing.is_some() {
        return None;
    }
    if let Some(spelled) = spelled_folder_of(&row.crate_name, stands) {
        if standing.folder.is_empty() {
            return Some(spelled);
        }
        return Some(format!("{spelled}/{}", standing.folder));
    }
    return Some(standing.folder);
}
