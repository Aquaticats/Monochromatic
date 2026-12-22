//! What:
//!  Shared helpers for the split file and library readings reference corpus
//!  tests.
//! Why:
//!  Each case materializes a disposable tree,
//!  runs one public round operation and compares the normalized TypeScript
//!  oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod split_file_and_library_readings_support;
//! ```

#[path = "split_file_and_library_readings_fixture_tree.rs"]
mod fixture_tree;
#[path = "split_file_and_library_readings_normalization.rs"]
mod normalization;
#[path = "split_file_and_library_readings_runner.rs"]
mod runner;
#[path = "split_file_and_library_readings_fixture_index_tests.rs"]
mod fixture_index_tests;
#[path = "split_file_and_library_readings_reference_layout_cases.rs"]
mod reference_layout_cases;
#[path = "split_file_and_library_readings_reference_lifted_cases.rs"]
mod reference_lifted_cases;
#[path = "split_file_and_library_readings_typescript_cases.rs"]
mod typescript_cases;
#[path = "split_file_and_library_readings_direct_cases.rs"]
mod direct_cases;

pub use runner::check_case;
