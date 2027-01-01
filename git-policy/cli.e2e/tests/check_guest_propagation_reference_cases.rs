//! What:
//!  Controls replaying every captured propagation guest driver case through
//!  the real binary and the reusable library entry.
//! Why:
//!  The committed corpus is the durable oracle for options,
//!  validation order,
//!  command order,
//!  paths,
//!  logs,
//!  modes,
//!  environment,
//!  output and errors including multiple failures.

use monochromatic_empty_home as _;

#[path = "check_guest_propagation_support/check_guest_propagation_binary_runner.rs"]
mod check_guest_propagation_binary_runner;
#[path = "check_guest_propagation_support/check_guest_propagation_case_comparison.rs"]
mod check_guest_propagation_case_comparison;
#[path = "check_guest_propagation_support/check_guest_propagation_case_workspace.rs"]
mod check_guest_propagation_case_workspace;
#[path = "check_guest_propagation_support/check_guest_propagation_library_runner.rs"]
mod check_guest_propagation_library_runner;
#[path = "check_guest_propagation_support/check_guest_propagation_recorded_trace.rs"]
mod check_guest_propagation_recorded_trace;
#[path = "check_guest_propagation_support/check_guest_propagation_recording_reporter.rs"]
mod check_guest_propagation_recording_reporter;
#[path = "check_guest_propagation_support/check_guest_propagation_reference_records.rs"]
mod check_guest_propagation_reference_records;

use check_guest_propagation_binary_runner::run_binary_case;
use check_guest_propagation_case_workspace::create as create_workspace;
use check_guest_propagation_library_runner::run_library_case;
use check_guest_propagation_reference_records::{
    ReferenceCase,
    read_cases,
};

/// The two cases whose default log folder is outside `<case>`.
const DEFAULT_PATH_CASES: [&str; 2] = ["cli-default-create", "cli-default-prepare"];

/// Whether one case reaches the worktree snapshot archive command.
fn reaches_snapshot_push(test_case: &ReferenceCase) -> bool {
    // Inspect the captured command list for a tar invocation.
    // Why: The binary would copy the real checkout,
    // while the library replay reads the disposable sample package tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // testCase.commands.some((command) => command.program === 'tar');
    // ```
    return test_case
        .commands
        .iter()
        .any(|command| return command.program == "tar");
}

/// Whether one case runs through the library rather than the binary.
fn runs_through_library(test_case: &ReferenceCase) -> bool {
    // Default-path cases and snapshot cases use the library replay.
    // Why: The binary would create the checkout's default folder or copy
    // its real package tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // DEFAULT_PATH_CASES.includes(testCase.name) || reachesSnapshotPush(testCase);
    // ```
    return DEFAULT_PATH_CASES.contains(&test_case.name.as_str())
        || reaches_snapshot_push(test_case);
}

/// Find one captured case by name.
fn captured_case<'cases>(
    cases: &'cases [ReferenceCase],
    name: &str,
) -> &'cases ReferenceCase {
    // Find the case whose name matches.
    // Why: Focused controls derive from a captured rejection path.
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

/// Replay every captured case that names its own log folder through the compiled binary.
#[test]
fn cli_cases_match_capture_through_binary() {
    // Read all captured cases once.
    // Why: The corpus is the source of truth for every replay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = readCases();
    // ```
    let cases: Vec<ReferenceCase> = read_cases();
    let mut checked: usize = 0;
    for test_case in &cases {
        if runs_through_library(test_case) {
            continue;
        }
        // Materialize one disposable workspace for this case.
        // Why: Every case owns its stand-ins,
        // controls and logs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const workspace = workspaceOf(testCase);
        // ```
        let workspace = create_workspace(test_case);
        // Run and compare the compiled binary's behavior.
        // Why: This is the real CLI caller boundary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runBinaryCase(testCase, workspace);
        // ```
        run_binary_case(test_case, &workspace);
        checked += 1;
    }
    // Confirm every non-default case ran.
    // Why: A shrinking loop must not pass silently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(checked).toBe(cases.length - 2);
    // ```
    assert_eq!(
        checked,
        cases
            .iter()
            .filter(|test_case| return !runs_through_library(test_case))
            .count(),
        "every non-library captured case ran through the binary"
    );
}

/// Replay the default-folder and snapshot cases through the reusable library entry.
#[test]
fn library_cases_match_capture_with_disposable_roots_and_package() {
    // Read all captured cases.
    // Why: The selected cases are derived from their recorded command lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = readCases();
    // ```
    let cases: Vec<ReferenceCase> = read_cases();
    let mut checked: usize = 0;
    for test_case in &cases {
        if !runs_through_library(test_case) {
            continue;
        }
        // Create the disposable workspace with its work and package roots.
        // Why: Both the default folder and snapshot push stay disposable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const workspace = workspaceOf(testCase);
        // ```
        let workspace = create_workspace(test_case);
        // Replay through the library with disposable defaults.
        // Why: Running the binary would reach the checkout's real tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runLibraryCase(testCase, workspace);
        // ```
        run_library_case(test_case, &workspace);
        checked += 1;
    }
    // Confirm the library cases include the defaults and snapshot cases.
    // Why: A narrowing predicate must not run nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(checked).toBeGreaterThan(DEFAULT_PATH_CASES.length);
    // ```
    assert!(checked > DEFAULT_PATH_CASES.len());
    assert_eq!(
        checked,
        cases
            .iter()
            .filter(|test_case| return runs_through_library(test_case))
            .count()
    );
}

/// Check that a missing backend refuses before an unknown step creates anything.
#[test]
fn missing_backend_refusal_precedes_step_validation_and_folder_creation() {
    // Find the captured missing-backend case with an unknown step.
    // Why: This case pins the backend-before-step order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testCase = cases.find((c) => c.name === 'cli-no-backend');
    // ```
    let cases: Vec<ReferenceCase> = read_cases();
    let test_case: &ReferenceCase = captured_case(cases.as_slice(), "cli-no-backend");
    let workspace = create_workspace(test_case);
    // Replay and compare the binary's refusal.
    // Why: The message and empty command trace prove no step ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runBinaryCase(testCase, workspace);
    // ```
    run_binary_case(test_case, &workspace);
    // Confirm the log folder was not made.
    // Why: Validation creates the folder only after the step is accepted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(existsSync(logDir)).toBe(false);
    // ```
    assert!(
        !workspace.log_dir.exists(),
        "no log folder is made before backend resolution"
    );
    let error = test_case
        .outcome
        .error
        .as_ref()
        .expect("the captured case records an error");
    assert_eq!(error.name, "Error");
    assert!(error.message.starts_with("no backend named:"));
}

/// Check that an unknown step is a plain refusal and leaves no log folder.
#[test]
fn unknown_step_refusal_precedes_folder_creation() {
    // Find the captured unknown-step case with a valid backend.
    // Why: It separates backend resolution from step validation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testCase = cases.find((c) => c.name === 'cli-unknown-step');
    // ```
    let cases: Vec<ReferenceCase> = read_cases();
    let test_case: &ReferenceCase = captured_case(cases.as_slice(), "cli-unknown-step");
    let workspace = create_workspace(test_case);
    run_binary_case(test_case, &workspace);
    // Confirm the log folder was not made.
    // Why: The unknown step refused before the folder creation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(existsSync(logDir)).toBe(false);
    // ```
    assert!(
        !workspace.log_dir.exists(),
        "no log folder is made for an unknown step"
    );
    let error = test_case
        .outcome
        .error
        .as_ref()
        .expect("the captured case records an error");
    assert_eq!(error.name, "Error");
    assert_eq!(
        error.message,
        "unknown step 'bogus'; use create, prepare, build, run, destroy or all"
    );
}

/// Check that a work refusal and a destroy refusal report both lines in order
/// and return the work error.
#[test]
fn multiple_failures_keep_the_work_refusal_after_the_destroy_line() {
    // Find the captured multiple-failure case.
    // Why: It pins the two-line stderr and the surviving error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testCase = cases.find((c) => c.name === 'cli-all-work-fails-destroy-fails');
    // ```
    let cases: Vec<ReferenceCase> = read_cases();
    let name: &str = "cli-all-work-fails-destroy-fails";
    let test_case: &ReferenceCase = captured_case(cases.as_slice(), name);
    let workspace = create_workspace(test_case);
    run_binary_case(test_case, &workspace);
    let error = test_case
        .outcome
        .error
        .as_ref()
        .expect("the captured case records the work error");
    // Assert the work marker error is the reported error.
    // Why: The destroy failure stays in stderr only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.message).toContain('the pulled propagation-arm log lacks PROPAGATION done');
    // ```
    assert_eq!(error.name, "GuestDriverError");
    assert_eq!(
        error.message,
        "the pulled propagation-arm log lacks PROPAGATION done; the guest ran the arm without performing it"
    );
    // Assert both refusal lines appear in the captured stderr order.
    // Why: The destroy line comes before the work error line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stderr).toBe("git-policy guest run: destroying ...\nGuestDriverError: ...\n");
    // ```
    assert!(test_case.outcome.stderr.starts_with(
        "git-policy guest run: destroying 'zh-a7' also failed: GuestDriverError: the guest recipe's destroy step exited 6\n"
    ));
    assert!(test_case.outcome.stderr.ends_with(
        "GuestDriverError: the pulled propagation-arm log lacks PROPAGATION done; the guest ran the arm without performing it\n"
    ));
}
