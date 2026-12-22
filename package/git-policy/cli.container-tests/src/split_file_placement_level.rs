//! What:
//!  The level the plan's path keys carry above a file's own folder,
//!  and the key spelling helpers for a file standing one level up.
//! Why:
//!  A decided row and a folder target keep the `native/` level a round wrote,
//!  while a file may stand one level up after that level left the crate.
//!  The level is read from the data itself and never typed here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-level-a-data-path-carries.ts
//! ```

/// Import the shared crate-split placement data record.
use crate::split_rust_source_paths::PlacementDataWithTheFacts;
/// Import the existing placement data and folder target records the existing
/// level helper reads.
use crate::source_placement::{
    FolderTarget,
    PlacementData,
};
/// Import ordered maps for the data the existing helper reads.
use std::collections::BTreeMap;

/// Re-export the exact key spelling helper already ported for the mover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keyOfStandingPath({ pathUnderSource, level });
/// ```
pub use crate::source_placement_data_path_level::key_of_standing_path;
/// Re-export the exact twice-under helper already ported for the mover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standingTwiceUnder({ pathUnderSource, level, paths });
/// ```
pub use crate::source_placement_data_path_level::standing_twice_under;

/// The level every path key of the data carries,
/// read from the data's decided rows and folder target keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// levelOfDataPaths({ data });
/// ```
pub fn level_of_data_paths(data: &PlacementDataWithTheFacts) -> String {
    // The decided row keys the shared level reader asks about.
    let decided_keys: Vec<String> = data
        .decided
        .keys()
        .cloned()
        .collect();
    // The folder target keys the shared level reader asks about, carried as
    // folder placement entries so the existing reader is reused unchanged.
    let mut folder_placement: BTreeMap<String, Vec<FolderTarget>> = BTreeMap::new();
    for key in data.folder_targets.keys() {
        let _ = folder_placement.insert(key.clone(), Vec::new());
    }
    // The shape the existing level reader takes.
    let level_data = PlacementData {
        placements: BTreeMap::new(),
        folder_placement,
        new_target_folders: BTreeMap::new(),
        rows_whose_file_is_gone: Vec::new(),
        item_placements: BTreeMap::new(),
    };
    return crate::source_placement_data_path_level::level_of_data_paths(
        &level_data,
        decided_keys.as_slice(),
    );
}
