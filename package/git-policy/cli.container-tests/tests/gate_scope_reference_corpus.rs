//! The gate scope reference corpus and TS unit test cases in Rust nextest.

use monochromatic_empty_home as _;

#[path = "gate_scope_corpus/gate_scope_checks_start_cases.rs"]
mod gate_scope_checks_start_cases;
#[path = "gate_scope_corpus/gate_scope_fixture_support.rs"]
pub mod gate_scope_fixture_support;
#[path = "gate_scope_corpus/gate_scope_git_fixture_support.rs"]
pub mod gate_scope_git_fixture_support;
#[path = "gate_scope_corpus/gate_scope_json_support.rs"]
pub mod gate_scope_json_support;
#[path = "gate_scope_corpus/gate_scope_launch_cli_cases.rs"]
mod gate_scope_launch_cli_cases;
#[path = "gate_scope_corpus/gate_scope_launcher_support.rs"]
pub mod gate_scope_launcher_support;
#[path = "gate_scope_corpus/gate_scope_main_tip_cli_cases.rs"]
mod gate_scope_main_tip_cli_cases;
#[path = "gate_scope_corpus/gate_scope_normalize_support.rs"]
pub mod gate_scope_normalize_support;
#[path = "gate_scope_corpus/gate_scope_options_cases.rs"]
mod gate_scope_options_cases;
#[path = "gate_scope_corpus/gate_scope_paths_cases.rs"]
mod gate_scope_paths_cases;
#[path = "gate_scope_corpus/gate_scope_retention_cases.rs"]
mod gate_scope_retention_cases;
#[path = "gate_scope_corpus/gate_scope_run_cases.rs"]
mod gate_scope_run_cases;
#[path = "gate_scope_corpus/gate_scope_start_cases.rs"]
mod gate_scope_start_cases;
#[path = "gate_scope_corpus/gate_scope_unit_cases.rs"]
mod gate_scope_unit_cases;
