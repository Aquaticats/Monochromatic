//! What:
//!  Shared fixture,
//!  normalization,
//!  runner and named case modules for the split remaining-command corpus.
//! Why:
//!  One integration test binary replays every committed case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod split_remaining_command_support;
//! ```

#[path = "split_remaining_command_case_tests.rs"]
mod case_tests;
#[path = "split_remaining_command_cli_case_tests.rs"]
mod cli_case_tests;
#[path = "split_remaining_command_cli_runner.rs"]
pub mod cli_runner;
#[path = "split_remaining_command_direct_cases.rs"]
mod direct_cases;
#[path = "split_remaining_command_fixture_index_tests.rs"]
mod fixture_index_tests;
#[path = "split_remaining_command_fixture_tree.rs"]
pub mod fixture_tree;
#[path = "split_remaining_command_normalization.rs"]
pub mod normalization;
#[path = "split_remaining_command_pure_case_tests.rs"]
mod pure_case_tests;
#[path = "split_remaining_command_runner.rs"]
pub mod runner;
