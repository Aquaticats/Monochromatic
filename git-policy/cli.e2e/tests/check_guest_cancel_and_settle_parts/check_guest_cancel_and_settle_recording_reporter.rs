//! What:
//!  A recording whole-run reporter for the guest cancel-and-settle reference tests.
//! Why:
//!  The reusable driver accepts any reporter,
//!  so tests capture its keep,
//!  creation and destruction lines without printing them.
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// A reporter that records whole-run lines instead of printing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = { stdout: '', stderr: '' };
/// ```
#[derive(Default)]
pub struct RecordingReporter {
    /// Standard output lines the driver printed.
    pub stdout: String,
    /// Standard error lines the driver printed.
    pub stderr: String,
}

impl GuestRunReporter for RecordingReporter {
    /// Record the keep-guest line.
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Match the production reporter's stdout line.
        self.stdout.push_str(
            format!(
                "{label}: --keep-guest kept '{}' to inspect and destroy\n",
                chosen.name
            )
            .as_str(),
        );
    }

    /// Record the no-guest-destroyed line.
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Match the production reporter's stderr line.
        self.stderr.push_str(
            format!(
                "{label}: no guest was destroyed, because this run did not create '{}'\n",
                chosen.name
            )
            .as_str(),
        );
    }

    /// Record the destruction-also-failed line.
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        // Match the production reporter's fixed-prefix stderr line.
        self.stderr.push_str(
            format!(
                "git-policy guest run: destroying '{}' also failed: {}: {}\n",
                chosen.name,
                destruction.name(),
                destruction.message()
            )
            .as_str(),
        );
    }
}
