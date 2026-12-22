//! What:
//!  Replay every captured step 22 CLI case through the Rust driver.
//! Why:
//!  The capture pins options,
//!  ordering,
//!  paths,
//!  files,
//!  lines and refusals.

use super::cli_case_support::run_cli_case;
use super::fixture_support::fixture;
use serde_json::Value;

#[test]
pub fn captured_cli_cases_match_calls_files_lines_and_refusals() {
    let document: Value = fixture("cli_cases.json");
    for case in document["cases"].as_array().expect("cli cases") {
        run_cli_case(case);
    }
}
