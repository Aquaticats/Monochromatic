//! What:
//!  The public surface of the split sidecar positions group:
//!  the leftover target folder set,
//!  the sidecar and old-index reading,
//!  and round seven over
//!  the placement tree and placement reading.
//! Why:
//!  Follow-up modules import one path for the ported sidecar and old-index
//!  checks,
//!  the round-seven reading and the shared types they consume.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-sidecars-and-old-index-files.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-sidecars-and-old-index-files-the-folders-the-rows-name.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-seven.ts
//! ```

/// Re-export the target folder path set the sidecar checks compare.
pub use crate::split_sidecar_positions_target_folders::leftover_target_folders_of;
/// Re-export the sidecar and old-index reading.
pub use crate::split_sidecar_positions_leftovers::{
    LeftoversError,
    LeftoversInput,
    LeftoversReading,
    leftovers_read,
};
/// Re-export the input source conversion for the tree facts readers.
pub use crate::split_sidecar_positions_tree_sources::tree_sources_of_input;
/// Re-export the round-seven refusal.
pub use crate::split_sidecar_positions_round_seven_error::RoundSevenError;
/// Re-export round seven.
pub use crate::split_sidecar_positions_round_seven::round_seven;
/// Re-export the reading context,
/// round shapes and the input source walk.
pub use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    ReadingContext,
    RoundReading,
    read_crate_sources,
};
/// Re-export the placement reading and its records.
pub use crate::split_file_placement::{
    PlacementError,
    PlacementFolderFiles,
    PlacementOfFile,
    PlacementRule,
    Placements,
    PlacementsInput,
    crate_of_row,
    key_of_standing_path,
    level_of_data_paths,
    placements_in,
    standing_twice_under,
    target_path_of,
};
/// Re-export the conversion from the shared placement row.
pub use crate::crate_loop_reading_steps::PlacementRow;
/// Re-export the shared tree,
/// data and standing records.
pub use crate::split_rust_source_paths::{
    CrateSources as TreeSources,
    PlacementDataWithTheFacts,
    PlacementTree,
    WhereEachTargetFolderStands,
};
