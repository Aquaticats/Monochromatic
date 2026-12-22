//! What:
//!  Replay one captured case through the reusable `run_driver` entry.
//! Why:
//!  The default log folder cases must not create a folder in the real
//!  checkout,
//!  and the library entry is tested with disposable defaults.

use crate::check_guest_propagation_case_comparison::assert_library_result;
use crate::check_guest_propagation_case_workspace::CaseWorkspace;
use crate::check_guest_propagation_recording_reporter::RecordingReporter;
use crate::check_guest_propagation_reference_records::ReferenceCase;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_e2e::check_guest_propagation_driver::run_driver;

/// Replay one default-path case through the reusable library entry.
pub fn run_library_case(
    test_case: &ReferenceCase,
    workspace: &CaseWorkspace,
) {
    // Create the in-memory reporter for whole-run lines.
    // Why: Tests must not write to shared process streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reporter = new RecordingReporter();
    // ```
    let mut reporter: RecordingReporter = RecordingReporter::default();
    // Run the shared driver body with the disposable defaults.
    // Why: This avoids creating the checkout's default folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await runDriver(argv, environment, defaultLogDir, packageRoot, reporter);
    // ```
    let result: Result<(), GuestScriptRefusal> = run_driver(
        workspace.argv.as_slice(),
        workspace.environment.as_slice(),
        workspace.default_log_dir.as_str(),
        workspace.package_root.as_path(),
        &mut reporter,
    );
    assert_library_result(test_case, workspace, result, &reporter);
}
