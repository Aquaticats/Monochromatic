//! What:
//!  The public surface of the split placement destination rules:
//!  target folder keys and paths,
//!  the placement index,
//!  split and one-target lookups,
//!  one file's placement,
//!  destination reporting and data faults.
//! Why:
//!  Callers import one facade while the implementation stays in flat sibling
//!  modules that rely on the current crate-loop placement data shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placement-rules.ts
//! ```

/// Re-export the target folder key,
/// standing and path rules.
pub use crate::split_placement_destinations_target_folder_rules::{
    TargetFolderStanding,
    folder_name_of,
    spelled_folder_of,
    standing_key,
    standing_of,
    target_folder_under_source,
    whole_folder_at_of,
};

/// Re-export the placement index,
/// split rule and one-target lookup.
pub use crate::split_placement_destinations_placement_index::{
    PlacementIndex,
    SplitFrom,
    one_target_of,
    placement_index_in,
    split_from,
};

/// Re-export the file place,
/// row rule and placement order lookup.
pub use crate::split_placement_destinations_row_lookup::{
    FilePlace,
    FileRowPlacement,
    RowRule,
    place_of,
    placement_in,
};

/// Re-export the destination reporting rules.
pub use crate::split_placement_destinations_reporting::{
    PROGRAM_CRATE,
    TargetPath,
    crate_of_row,
    last_name_of,
    target_path_of,
};

/// Re-export the placement data fault checks.
pub use crate::split_placement_destinations_faults::{
    PlaceTwoRowsName,
    PlacementFaults,
    RowAtNeitherEnd,
    RowKind,
    faults_of,
};
