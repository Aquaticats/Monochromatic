//! What:
//!  A whole-run reporter that records the lines the terminal reporter prints.
//! Why:
//!  Threaded tests must not race on the process's stdout and stderr,
//!  while the captured whole-run cases compare those exact lines.

use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// A reporter that records lines in memory.
#[derive(Default)]
pub struct RecordingReporter {
    /// Lines the production reporter would print on stdout.
    pub stdout_lines: Vec<String>,
    /// Lines the production reporter would print on stderr.
    pub stderr_lines: Vec<String>,
}

impl GuestRunReporter for RecordingReporter {
    /// Record the keep-guest line on stdout.
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Build the line with the driver label and guest name.
        // Why: The captured whole-run case compares this text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
        // ```
        self.stdout_lines.push(format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        ));
    }

    /// Record the no-guest-destroyed line on stderr.
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Build the line with the driver label and guest name.
        // Why: A refused creation leaves no guest to destroy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
        // ```
        self.stderr_lines.push(format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        ));
    }

    /// Record the destruction-also-failed line on stderr.
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        // Build the line with the fixed prefix, guest name and refusal text.
        // Why: The work refusal stays reported beside this destruction news.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
        // ```
        self.stderr_lines.push(format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}

impl RecordingReporter {
    /// The recorded stdout text with one trailing newline per line.
    pub fn stdout(&self) -> String {
        // Join the lines only when any were recorded.
        // Why: An empty recording is empty text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.length === 0 ? '' : lines.join('\n') + '\n';
        // ```
        if self.stdout_lines.is_empty() {
            return String::new();
        }
        return format!("{}\n", self.stdout_lines.join("\n"));
    }

    /// The recorded stderr text with one trailing newline per line.
    pub fn stderr(&self) -> String {
        // Join the lines only when any were recorded.
        // Why: An empty recording is empty text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.length === 0 ? '' : lines.join('\n') + '\n';
        // ```
        if self.stderr_lines.is_empty() {
            return String::new();
        }
        return format!("{}\n", self.stderr_lines.join("\n"));
    }
}
