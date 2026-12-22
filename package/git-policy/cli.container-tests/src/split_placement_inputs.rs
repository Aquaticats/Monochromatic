//! What:
//!  The public surface of the shared crate-split reader structures.
//! Why:
//!  Follow-up modules bind to one import path for the reading context,
//!  source record,
//!  round read shapes,
//!  placement row,
//!  source functions and row readers instead of reaching into each sibling.
//!  `PlacementRow` re-exports the existing source-placement record,
//!  `is_an_object` re-exports the existing group-record guard and
//!  `source_tree_files` re-exports the existing no-link source walk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // imports from the-crate-split-rounds-left-data-shapes.ts,
//! // decided-rows.ts, groups-of-program-folders.ts, reading.ts and sources.ts
//! ```

/// Re-export the typed read,
/// parse and shape refusal.
pub use crate::split_placement_inputs_error::SplitPlacementInputsError;

/// Re-export the reading shapes,
/// constants and guard.
pub use crate::split_placement_inputs_reading::{
    CORE_RUST_FOLDER,
    CrateSources,
    FILE_RULE_ALLOW_LIST,
    FILE_USES_ENTRY,
    FOLDER_RULE_ALLOW_LIST,
    INDEX_FILE_NAMES,
    LINT_CONFIGURATION,
    PACKAGE_FOLDER,
    PACKAGE_NAME_PREFIX,
    PLACEMENT_DATA,
    PROGRAM_CRATE,
    PROGRAM_MANIFEST,
    PROGRAM_PACKAGE,
    ReadReading,
    ReadingContext,
    ReadingThrown,
    RoundReading,
    TEST_FOLDERS_LIBRARY,
    UNBOUNDED_WAIT_LEDGER_FOLDER,
    UNREAD_LIFT,
    WAIT_GUARD,
    guarded,
};

/// Re-export the shared row guard and member lookup.
pub use crate::split_placement_inputs_data_shapes::{
    PlacementRow,
    is_an_object,
    member_of,
    row_of,
};

/// Re-export the decided rows folder and reader.
pub use crate::split_placement_inputs_decided_rows::{
    DECIDED_FOLDER,
    decided_rows_of,
};

/// Re-export the program-folder group reader.
pub use crate::split_placement_inputs_groups_of_program_folders::groups_of_program_folders;

/// Re-export the crate source path,
/// walk and small file or folder questions.
pub use crate::split_placement_inputs_sources::{
    SOURCE_FOLDER,
    exists,
    is_directory,
    manifest_stands,
    read_crate_sources,
    read_text,
    source_root_of,
    source_tree_files,
};
