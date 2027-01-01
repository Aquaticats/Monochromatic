//! What:
//!  Controls replaying captured cases through the reusable `run_the_step` entry directly.
//! Why:
//!  The module API is used by tests and other drivers,
//!  not only the shipped binary,
//!  so its validation and dispatch paths need their own controls.

use monochromatic_empty_home as _;

#[path = "check_guest_propagation_support/check_guest_propagation_case_comparison.rs"]
mod check_guest_propagation_case_comparison;
#[path = "check_guest_propagation_support/check_guest_propagation_case_workspace.rs"]
mod check_guest_propagation_case_workspace;
#[path = "check_guest_propagation_support/check_guest_propagation_recorded_trace.rs"]
mod check_guest_propagation_recorded_trace;
#[path = "check_guest_propagation_support/check_guest_propagation_recording_reporter.rs"]
mod check_guest_propagation_recording_reporter;
#[path = "check_guest_propagation_support/check_guest_propagation_reference_records.rs"]
mod check_guest_propagation_reference_records;
#[path = "check_guest_propagation_support/check_guest_propagation_step_runner.rs"]
mod check_guest_propagation_step_runner;

use check_guest_propagation_case_workspace::create as create_workspace;
use check_guest_propagation_reference_records::{
    ReferenceCase,
    read_cases,
};
use check_guest_propagation_step_runner::run_step_library_case;

/// Find one captured case by name.
fn captured_case<'cases>(
    cases: &'cases [ReferenceCase],
    name: &str,
) -> &'cases ReferenceCase {
    // Find the case whose name matches.
    // Why: The control reuses a captured case's exact input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cases.find((testCase) => testCase.name === name);
    // ```
    return cases
        .iter()
        .find(|test_case| return test_case.name == name)
        .expect("the named captured case exists");
}

/// The reusable step entry keeps the recipe step and the unknown-step refusal.
#[test]
fn reusable_step_entry_matches_captured_recipe_and_refusal_cases() {
    // Read the captured cases once.
    // Why: The two selected cases come from the committed corpus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = readCases();
    // ```
    let cases: Vec<ReferenceCase> = read_cases();
    for name in ["cli-create-named-ovh", "cli-unknown-step"] {
        let test_case: &ReferenceCase = captured_case(cases.as_slice(), name);
        // Materialize one disposable workspace for the case.
        // Why: The shared stand-ins and log folder live there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const workspace = workspaceOf(testCase);
        // ```
        let workspace = create_workspace(test_case);
        // Run the captured case through the reusable entry.
        // Why: This covers the API the binary calls after parsing words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runStepLibraryCase(testCase, workspace);
        // ```
        run_step_library_case(test_case, &workspace);
    }
}
