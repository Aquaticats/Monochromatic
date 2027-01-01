//! Replay the captured Git container campaign workflow fixture.
//!
//! What:
//!  Runs the definition,
//!  baseline proof and hook cases from `fixtures/run-git-container-campaign/workflow.json`.
//! Why:
//!  The captured TypeScript behavior is the durable oracle for the Rust workflow glue.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(await run(testCase), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Baseline gate proof cases.
#[path = "run_git_container_campaign_cases/run_git_container_campaign_baseline_cases.rs"]
mod run_git_container_campaign_baseline_cases;
/// Shared case workflow composition helper.
#[path = "run_git_container_campaign_support/run_git_container_campaign_case_workflow.rs"]
mod run_git_container_campaign_case_workflow;
/// Definition composition cases.
#[path = "run_git_container_campaign_cases/run_git_container_campaign_definition_cases.rs"]
mod run_git_container_campaign_definition_cases;
/// Shared fixture readers and normalizers.
#[path = "run_git_container_campaign_support/run_git_container_campaign_fixture_values.rs"]
mod run_git_container_campaign_fixture_values;
/// Hook,
/// manifest and refusal cases.
#[path = "run_git_container_campaign_cases/run_git_container_campaign_hook_cases.rs"]
mod run_git_container_campaign_hook_cases;
/// Local inert effects for isolated workflow cases.
#[path = "run_git_container_campaign_support/run_git_container_campaign_recording_effects.rs"]
mod run_git_container_campaign_recording_effects;

/// Replay every captured workflow definition case.
#[test]
fn run_git_container_campaign_definition_cases_match_the_typescript_capture() {
    let fixture = run_git_container_campaign_fixture_values::load_fixture();
    run_git_container_campaign_definition_cases::replay(&fixture);
}

/// Replay every captured workflow baseline proof case.
#[test]
fn run_git_container_campaign_baseline_cases_match_the_typescript_capture() {
    let fixture = run_git_container_campaign_fixture_values::load_fixture();
    run_git_container_campaign_baseline_cases::replay(&fixture);
}

/// Replay every captured workflow hook and manifest case.
#[test]
fn run_git_container_campaign_hook_cases_match_the_typescript_capture() {
    let fixture = run_git_container_campaign_fixture_values::load_fixture();
    run_git_container_campaign_hook_cases::replay(&fixture);
}
