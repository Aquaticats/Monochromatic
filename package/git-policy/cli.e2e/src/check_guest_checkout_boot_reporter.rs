//! What:
//!  The line and lifecycle reporter the checkout boot driver writes through.
//! Why:
//!  Boot-answer lines and step-finished lines go to standard output in the
//!  TypeScript driver,
//!  and tests record them instead of printing.

use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    TerminalGuestRunReporter,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// One reporter that carries the whole-run lines and ordinary output lines.
pub trait CheckoutBootReporter: GuestRunReporter {
    /// Print or record one ordinary output line.
    fn line(
        &mut self,
        text: &str,
    );
}

impl CheckoutBootReporter for TerminalGuestRunReporter {
    fn line(
        &mut self,
        text: &str,
    ) {
        println!("{text}");
    }
}

/// A reporter that writes lines and whole-run messages to owned vectors.
#[derive(Debug, Default)]
pub struct RecordingCheckoutBootReporter {
    /// Lines written on standard output.
    pub stdout_lines: Vec<String>,
    /// Lines written on standard error.
    pub stderr_lines: Vec<String>,
}

impl CheckoutBootReporter for RecordingCheckoutBootReporter {
    fn line(
        &mut self,
        text: &str,
    ) {
        self.stdout_lines.push(text.to_owned());
    }
}

impl GuestRunReporter for RecordingCheckoutBootReporter {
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
