//! What:
//!  The public surface of the crate split's file and lifted library readings:
//!  rounds three,
//!  nine,
//!  ten and eleven,
//!  the package allow-list record,
//!  and the manifest and tree-name helpers the TypeScript module exports.
//! Why:
//!  Follow-up bindings import one path for the ported rounds,
//!  while the implementation stays in flat sibling modules over the shared
//!  placement,
//!  lifted-library and sentence readers.
//!  The manifest and tree-name helpers re-export the existing implementations
//!  from `split_dependency_uses_library_and_folder_readings`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-file-readings.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-library-and-folder-readings.ts
//! ```

/// Re-export the refusal type for the four rounds.
pub use crate::split_file_and_library_readings_error::SplitFileAndLibraryReadingsError;
/// Re-export the package allow-list records and readers.
pub use crate::split_file_and_library_readings_layout_lists::{
    PackageListReading,
    PackageListsReading,
    entries_of_the_lists,
    file_loops_of,
    file_rule_list_of,
    folder_rule_list_of,
    lists_that_are_missing,
    lists_that_stand,
    missing_lists_said,
    package_lists_of,
};
/// Re-export round nine and its unread sentence.
pub use crate::split_file_and_library_readings_round_nine::{
    UNREAD_FOLDER_LISTS,
    round_nine,
};
/// Re-export round eleven.
pub use crate::split_file_and_library_readings_round_eleven::round_eleven;
/// Re-export round ten.
pub use crate::split_file_and_library_readings_round_ten::round_ten;
/// Re-export round three and its unread sentence.
pub use crate::split_file_and_library_readings_round_three::{
    UNREAD_LOOP_BREAKS,
    round_three,
};
/// Re-export the existing lifted-library manifest path helper unchanged.
pub use crate::split_dependency_uses_library_and_folder_readings::library_manifest_of;
/// Re-export the existing tree-relative path namer unchanged.
pub use crate::split_dependency_uses_library_and_folder_readings::named_in_tree;
