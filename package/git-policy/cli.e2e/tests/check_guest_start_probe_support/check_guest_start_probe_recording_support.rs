//! In-memory reporters and diagnostic sinks for the reference runs.

use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_e2e::check_guest_start_probe_build::StartProbeDiagnostics;

/// A reporter that records whole-run lines in memory.
#[derive(Default)]
pub struct RecordingReporter {
    /// Lines the production reporter would print on stdout.
    pub stdout_lines: Vec<String>,
    /// Lines the production reporter would print on stderr.
    pub stderr_lines: Vec<String>,
}

impl GuestRunReporter for RecordingReporter {
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stdout_lines.push(format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        ));
    }

    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stderr_lines.push(format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        ));
    }

    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        self.stderr_lines.push(format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}

/// A diagnostic sink that records lines in memory.
#[derive(Default)]
pub struct RecordingDiagnostics {
    /// Lines the production sink would print on stderr.
    pub lines: Vec<String>,
}

impl StartProbeDiagnostics for RecordingDiagnostics {
    fn report_line(
        &mut self,
        line: &str,
    ) {
        self.lines.push(line.to_owned());
    }
}
