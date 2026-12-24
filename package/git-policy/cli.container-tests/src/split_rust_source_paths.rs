//! What:
//!  The reusable public surface of the split's source path,
//!  standing module,
//!  sidecar subject,
//!  placement fact and target folder standing modules.
//! Why:
//!  A later binding imports one module and reaches every function and record this group ported,
//!  while each implementation stays in a small sibling file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-source-paths.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-subjects-of-sidecars.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-modules-standing-in-each-folder.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-what-a-placing-is-handed.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-where-each-target-folder-stands.ts
//! ```

/// Re-export the declared file record and reader.
pub use crate::split_rust_source_paths_declarations::{
    DeclaredFile,
    declared_files_of,
};
/// Re-export the source path helpers and records.
pub use crate::split_rust_source_paths_paths::{
    CrateAndPath,
    Declaration,
    OLD_INDEX_FILE,
    SIDECAR_ENDING,
    crate_and_path_of,
    folder_of,
    is_old_index,
    is_old_index_file,
    is_placed_by_its_own_row,
    is_sidecar,
    module_chain_of,
    module_of,
};
/// Re-export the placement fact records and mover reading.
pub use crate::split_rust_source_paths_placement_facts::{
    MoversReadingError,
    PlacementDataWithTheFacts,
    PlacementTree,
    TheMoversReading,
    the_movers_reading_of,
};
/// Re-export the sidecar subject and manifest test target readers.
pub use crate::split_rust_source_paths_sidecar_subjects::{
    MOST_SUBJECTS_IN_A_CHAIN,
    TestTargetsError,
    subjects_of_sidecars,
    test_targets_of,
};
/// Re-export the source walk record and shared names.
pub use crate::split_rust_source_paths_sources::{
    CrateSources,
    INDEX_FILE_NAMES,
    PACKAGE_FOLDER,
    PROGRAM_CRATE,
    PROGRAM_MANIFEST,
    base_name_of,
    name_in_tree,
};
/// Re-export the standing module reading.
pub use crate::split_rust_source_paths_standing::{
    ModulesStandingInFolders,
    modules_standing_in_each_folder_of,
};
/// Re-export the target folder standing reader and records.
pub use crate::split_rust_source_paths_target_folders::{
    THE_GROUP_OF_EACH_TARGET_FOLDER,
    TargetFolderStanding,
    WhereEachTargetFolderStands,
    WhereEachTargetFolderStandsReading,
    where_each_target_folder_stands_of,
};
