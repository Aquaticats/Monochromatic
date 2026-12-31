//! The bounded check command reference corpus and TypeScript unit test cases in Rust nextest.

use monochromatic_empty_home as _;

#[path = "bounded_check_command_support/bounded_check_command_cli_case_runner.rs"]
pub mod bounded_check_command_cli_case_runner;
#[path = "bounded_check_command_cases/bounded_check_command_cli_cases.rs"]
mod bounded_check_command_cli_cases;
#[path = "bounded_check_command_cases/bounded_check_command_commit_line_cases.rs"]
mod bounded_check_command_commit_line_cases;
#[path = "bounded_check_command_support/bounded_check_command_fixture_support.rs"]
pub mod bounded_check_command_fixture_support;
#[path = "bounded_check_command_cases/bounded_check_command_result_cases.rs"]
mod bounded_check_command_result_cases;
#[path = "bounded_check_command_cases/bounded_check_command_scope_cases.rs"]
mod bounded_check_command_scope_cases;
#[path = "bounded_check_command_cases/bounded_check_command_scope_end_cases.rs"]
mod bounded_check_command_scope_end_cases;
#[path = "bounded_check_command_cases/bounded_check_command_scope_run_cases.rs"]
mod bounded_check_command_scope_run_cases;
#[path = "bounded_check_command_support/bounded_check_command_scope_run_support.rs"]
pub mod bounded_check_command_scope_run_support;
