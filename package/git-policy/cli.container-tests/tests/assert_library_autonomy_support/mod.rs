//! What:
//!  Shared readers and disposable fixtures for the library autonomy controls.
//! Why:
//!  The TypeScript suites keep their path assembly in test-local helpers;
//!  these Rust helpers compose the already ported public operations so the
//!  checks assert the same reads without adding a production surface.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { programPathsOfALibrary } from './assert-library-autonomy-support.ts';
//! ```

mod fixture_trees;
mod library_program_paths;
mod parallel_control_reading;
mod parallel_library_reading;

pub use fixture_trees::{
    expected_entry,
    materialize_fixture,
    new_fixture,
    source_layout_base,
};
pub use library_program_paths::{
    LibraryReading,
    LibraryTestFilesReading,
    ProgramPath,
    program_paths_of_a_library,
    program_paths_of_the_librarys_test_files,
};
pub use parallel_control_reading::{
    panic_control_fault_of,
    transaction_control_fault_of,
};
pub use parallel_library_reading::{
    ParallelLibraryRows,
    placing_targets_of_file,
    parallel_library_rows_of,
};

// The repair library's job name.
pub const REPAIR_LIBRARY: &str = "fix-packages-after-copying-a-folder";
// The version-bump library's job name.
pub const VERSION_LIBRARY: &str = "dependent-version-bump-check";
// The parallel library's job name.
pub const PARALLEL_LIBRARY: &str = "parallel-work-within-a-budget";
// The one folder the plan gives the parallel library.
pub const PARALLEL_LIBRARY_FOLDER: &str = "running_independent_jobs_side_by_side";
// The program folder the awaited Git step belongs to.
pub const TRANSACTION_PROGRAM_FOLDER: &str = "the_word_a_typed_line_names_and_running_git_for_it";
// The program group the version-bump library reaches.
pub const VERSION_PROGRAM_GROUP: &str = "running_every_check_in_order";
// The program folder the version-bump check owns.
pub const VERSION_PROGRAM_FOLDER: &str = "checking_version_bumps_in_a_commit";
// The program folder the fixture's program module stands in.
pub const REPAIR_PROGRAM_FOLDER: &str = "foundation";
// The program source folder holding the awaited Git step and its sidecar.
pub const TRANSACTION_SOURCE_FOLDER: &str =
    "running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it";
// The library package source folder holding its panic subject and sidecar.
pub const PANIC_LIBRARY_SOURCE_FOLDER: &str =
    "package/parallel-work-within-a-budget/core-rust/src";
// The subject file the moved transaction control stands beside.
pub const TRANSACTION_SUBJECT_FILE: &str = "transaction_git_awaiting.rs";
// The moved transaction control file.
pub const TRANSACTION_CONTROL_FILE: &str = "an_item_may_await_a_git_child_tests.rs";
// The panic subject file.
pub const PANIC_SUBJECT_FILE: &str = "a_panic_that_ends_one_item.rs";
// The panic control file.
pub const PANIC_CONTROL_FILE: &str = "a_panic_that_ends_one_item_tests.rs";
// The lifted repair test file's path from the repository root.
pub const REPAIR_LIFTED_TEST_FILE_RELATIVE: &str =
    "package/fix-packages-after-copying-a-folder/core-rust/src/a_lifted_library_test_file_tests.rs";
// The lifted version-bump reader's path from the repository root.
pub const VERSION_LIFTED_READER_RELATIVE: &str =
    "package/dependent-version-bump-check/core-rust/src/a_library_reader.rs";
