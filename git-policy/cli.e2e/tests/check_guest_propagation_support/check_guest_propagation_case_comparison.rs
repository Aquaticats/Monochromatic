//! What:
//!  Compare outcomes,
//!  traces and artifacts of a propagation case against the corpus.
//! Why:
//!  The binary and library replays share one comparison rule.

use crate::check_guest_propagation_case_workspace::CaseWorkspace;
use crate::check_guest_propagation_recorded_trace::{
    collect_artifacts,
    read_commands,
};
use crate::check_guest_propagation_recording_reporter::RecordingReporter;
use crate::check_guest_propagation_reference_records::ReferenceCase;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Assert one actual outcome,
/// trace and artifact set against the case.
pub fn assert_matches(
    test_case: &ReferenceCase,
    workspace: &CaseWorkspace,
    actual_exit: i32,
    actual_stdout: &str,
    actual_stderr: &str,
) {
    // Compare the exit status.
    // Why: Refusals end 1 and successful steps end 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual.exit).toBe(expected.exit);
    // ```
    assert_eq!(
        actual_exit, test_case.outcome.exit,
        "exit of {}",
        test_case.name
    );
    // Compare both stream texts.
    // Why: The corpus keeps stdout and stderr byte for byte after path
    // normalization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual.stdout).toBe(expected.stdout); expect(actual.stderr).toBe(expected.stderr);
    // ```
    assert_eq!(
        actual_stdout, test_case.outcome.stdout,
        "stdout of {}",
        test_case.name
    );
    assert_eq!(
        actual_stderr, test_case.outcome.stderr,
        "stderr of {}",
        test_case.name
    );
    // Confirm the parsed error line matches the captured error record.
    // Why: A multiline refusal keeps its class and whole message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (expected.error) expect(stderr).toContain(`${expected.error.name}: ${expected.error.message}\n`);
    // ```
    if let Some(expected_error) = test_case.outcome.error.as_ref() {
        let diagnostic: String = format!("{}: {}\n", expected_error.name, expected_error.message);
        assert!(
            actual_stderr.ends_with(diagnostic.as_str()),
            "stderr of {} ends with its recorded error",
            test_case.name
        );
    }
    // Compare the recorded invocation trace and child environment.
    // Why: Command order,
    // paths and arguments are the user-visible behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readCommands(trace)).toEqual(expected.commands);
    // ```
    let actual_commands = read_commands(workspace.trace_path.as_path(), &workspace.normalizer);
    assert_eq!(
        actual_commands, test_case.commands,
        "commands of {}",
        test_case.name
    );
    // Compare the recorded log artifacts.
    // Why: File names,
    // modes and contents are part of the captured boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(collectArtifacts(logDir)).toEqual(expected.artifacts);
    // ```
    let actual_artifacts = collect_artifacts(workspace.log_dir.as_path(), &workspace.normalizer);
    assert_eq!(
        actual_artifacts, test_case.artifacts,
        "artifacts of {}",
        test_case.name
    );
}

/// Compare one library result and its reporter with the captured outcome.
pub fn assert_library_result(
    test_case: &ReferenceCase,
    workspace: &CaseWorkspace,
    result: Result<(), GuestScriptRefusal>,
    reporter: &RecordingReporter,
) {
    // Build the stderr text from reporter lines and a refusal line.
    // Why: The binary prints the same combination to its streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = reporter.stderr() + (error ? `${error.name}: ${error.message}\n` : '');
    // ```
    let mut stderr: String = reporter.stderr();
    let exit: i32 = match result {
        Ok(()) => 0,
        Err(refusal) => {
            stderr.push_str(format!("{}: {}\n", refusal.name(), refusal.message()).as_str());
            1
        }
    };
    // Normalize both streams.
    // Why: Disposable roots must match the captured placeholders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // normalize(reporter.stdout()); normalize(stderr);
    // ```
    let stdout: String = workspace.normalizer.normalize(reporter.stdout().as_str());
    let normalized_stderr: String = workspace.normalizer.normalize(stderr.as_str());
    assert_matches(
        test_case,
        workspace,
        exit,
        stdout.as_str(),
        normalized_stderr.as_str(),
    );
}
