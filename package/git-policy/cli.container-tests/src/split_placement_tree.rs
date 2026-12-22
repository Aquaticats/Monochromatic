//! What:
//!  The public surface of the split placement tree facts and placement data
//!  reading.
//! Why:
//!  Follow-up placement rules import one facade for the walked tree facts,
//!  each source folder's files,
//!  the plan's data with the facts and the typed refusal.
//!  The implementation stays in flat sibling files:
//!  the refusal,
//!  the planning row readers,
//!  the tree facts,
//!  the folder file lists and the data reading.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { placementDataOf } from './the-crate-split-rounds-left-placement-data.ts';
//! // import { placementTreeOf, filesOfEachFolderOf } from './the-crate-split-rounds-left-placements-the-trees-facts.ts';
//! ```

/// Re-export the placement tree reading refusal.
pub use crate::split_placement_tree_error::SplitPlacementTreeError;
/// Re-export each source folder's own and below files record.
pub use crate::split_placement_tree_files_of_each_folder::{
    FilesOfEachFolder,
    files_of_each_folder_of,
};
/// Re-export the placement data reading.
pub use crate::split_placement_tree_placement_data::placement_data_of;
/// Re-export the planning row and folder target readers.
pub use crate::split_placement_tree_placement_data_rows::{
    folder_targets_in,
    placement_rows_in,
};
/// Re-export the tree facts builder.
pub use crate::split_placement_tree_tree_facts::placement_tree_of;
/// Re-export the shared placement tree record.
pub use crate::split_rust_source_paths_placement_facts::PlacementTree;
/// Re-export the shared placement data with facts record.
pub use crate::split_rust_source_paths_placement_facts::PlacementDataWithTheFacts;
/// Re-export the shared mover reading record.
pub use crate::split_rust_source_paths_placement_facts::TheMoversReading;
