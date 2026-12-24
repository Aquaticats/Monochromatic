//! What:
//!  The public surface of one file's split placement:
//!  the level and key checks,
//!  the placement rule and answer records,
//!  the one reading of a file's place and the destination reporting helpers.
//! Why:
//!  Follow-up modules import one path for the ported placement reading,
//!  while the implementation stays in flat sibling modules over the shared
//!  destination and crate-split source path types.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placements.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-level-a-data-path-carries.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placements-one-files-place.ts
//! ```

/// Re-export the shared row record and source file record.
pub use crate::crate_loop_reading_steps::PlacementRow;
/// Re-export the source file record the placement reading takes.
///
/// What:
///     `SourceFile` is one Rust source file of a source folder,
///     with its path under `src`,
///     module name,
///     text,
///     sidecar and test target flags;
///     its sibling a bare path would lose the module name and text the reading needs.
/// Why:
///     a caller of one file's placement hands its file in as this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SourceFile } from './source-placement.ts';
/// ```
pub use crate::source_placement::SourceFile;
/// Re-export the level and standing key checks.
pub use crate::split_file_placement_level::{
    key_of_standing_path,
    level_of_data_paths,
    standing_twice_under,
};
/// Re-export the placement reading records and entry point.
pub use crate::split_file_placement_placements::{
    Placements,
    PlacementsInput,
    placements_in,
};
/// Re-export the placement rule,
/// answer,
/// refusal and prepared folder file record.
pub use crate::split_file_placement_types::{
    PlacementError,
    PlacementFolderFiles,
    PlacementOfFile,
    PlacementRule,
};
/// Re-export the existing destination reporting helpers unchanged.
pub use crate::split_placement_destinations::{
    RowRule,
    TargetPath,
    crate_of_row,
    last_name_of,
    target_path_of,
};
/// Re-export the shared crate-split placement fact types this reading takes.
pub use crate::split_rust_source_paths::{
    PlacementDataWithTheFacts,
    PlacementTree,
    TheMoversReading,
    WhereEachTargetFolderStands,
};
