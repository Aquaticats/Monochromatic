//! What:
//!  Replays every captured step 19 guest driver case against the Rust module.
//! Why:
//!  The corpus pins options,
//!  ordering,
//!  scripts,
//!  logs,
//!  output and rejected inputs while no guest runs.

use monochromatic_empty_home as _;

#[path = "check_guest_checkout_boot_support/check_guest_checkout_boot_fixture_support.rs"]
mod check_guest_checkout_boot_fixture_support;
#[path = "check_guest_checkout_boot_support/check_guest_checkout_boot_module_data_support.rs"]
mod check_guest_checkout_boot_module_data_support;
#[path = "check_guest_checkout_boot_support/check_guest_checkout_boot_reference_support.rs"]
mod check_guest_checkout_boot_reference_support;
#[path = "check_guest_checkout_boot_support/check_guest_checkout_boot_runner_commands_support.rs"]
mod check_guest_checkout_boot_runner_commands_support;
#[path = "check_guest_checkout_boot_support/check_guest_checkout_boot_runner_host_support.rs"]
mod check_guest_checkout_boot_runner_host_support;
#[path = "check_guest_checkout_boot_support/check_guest_checkout_boot_runner_support.rs"]
mod check_guest_checkout_boot_runner_support;
#[path = "check_guest_checkout_boot_support/check_guest_checkout_boot_runner_trait_support.rs"]
mod check_guest_checkout_boot_runner_trait_support;
#[path = "check_guest_checkout_boot_support/check_guest_checkout_boot_scenario_support.rs"]
mod check_guest_checkout_boot_scenario_support;

use check_guest_checkout_boot_fixture_support::fixture;
use check_guest_checkout_boot_reference_support::run_cli_case;
use serde_json::Value;

#[test]
fn captured_cli_cases_match_calls_files_lines_and_refusals() {
    let document: Value = fixture("cli_cases.json");
    let cases: &Vec<Value> = document["cases"].as_array().expect("cli cases");
    assert!(!cases.is_empty(), "cli cases are present");
    for case in cases {
        run_cli_case(case);
    }
}
