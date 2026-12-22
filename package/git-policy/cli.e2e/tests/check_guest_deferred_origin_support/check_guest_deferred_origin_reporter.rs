//! What:
//!  A capturing whole-run reporter for the deferred-origin fixture controls.
//! Why:
//!  The shared terminal reporter writes to process streams,
//!  while a fixture
//!  case compares captured stdout and stderr lines with the TypeScript
//!  reference.
//!  This reporter formats the same three lines and stores them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = { stdout: [], stderr: [] };
//! ```

/// Import the shared whole-run reporter trait and chosen guest record.
/// What:
///     `GuestRunReporter` has one method per lifecycle message;
///     `GuestChosen` names the guest in each line (sibling
///     `TerminalGuestRunReporter` prints to streams).
/// Why:
///     The capture reporter implements the same trait the production reporter
///     implements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestRunReporter } from './mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// Import the guest refusal type for the destruction-failed line.
/// What:
///     `GuestScriptRefusal` carries the refused step's class name and
///     sentence (sibling `String` carries only its message).
/// Why:
///     The destruction line names both the class and the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  The lines one whole run printed,
///  kept in arrival order.
///  `Vec<String>` owns each line because a run's reporter outlives the call
///  that printed it (sibling `&str` would borrow temporary phrases).
/// Why:
///  The fixture comparison joins these lines with newlines and compares them
///  with the reference stdout and stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Captured = { stdoutLines: string[]; stderrLines: string[] };
/// ```
#[derive(Debug, Default)]
pub struct CapturingReporter {
    /// The lines the terminal reporter would print on standard output.
    pub stdout_lines: Vec<String>,
    /// The lines the terminal reporter would print on standard error.
    pub stderr_lines: Vec<String>,
}

impl GuestRunReporter for CapturingReporter {
    /// Store the keep-guest line on standard output.
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // What: Format the same keep-guest sentence the terminal reporter
        // prints and store it.
        // Why:  A kept guest on success and on refusal prints this one line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stdoutLines.push(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
        // ```
        self.stdout_lines.push(format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        ));
    }

    /// Store the no-guest-destroyed line on standard error.
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // What: Format the same creation-refusal sentence the terminal reporter
        // prints and store it.
        // Why:  A refused create owns no guest to destroy and says so.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stderrLines.push(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
        // ```
        self.stderr_lines.push(format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        ));
    }

    /// Store the destruction-also-failed line on standard error.
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        // What: Format the same destruction sentence the terminal reporter
        // prints and store it.
        // Why:  The work's own refusal stays reported after this line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stderrLines.push(`git-policy guest run: destroying '${chosen.name}' also failed: ${destruction.name}: ${destruction.message}`);
        // ```
        self.stderr_lines.push(format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}
