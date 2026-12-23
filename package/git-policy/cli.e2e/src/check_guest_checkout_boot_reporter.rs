//! What:
//!  The line and lifecycle reporter the checkout boot driver writes through.
//! Why:
//!  Boot-answer lines and step-finished lines go to standard output in the TypeScript driver,
//!  and tests record them instead of printing.

/// Import the whole-run reporter trait and its production implementation.
/// What:
///     `GuestRunReporter` is the trait a whole-run driver reports its lifecycle through (`kept_guest`,
///     `no_guest_destroyed`,
///     `destroy_also_failed`);
///     `TerminalGuestRunReporter` is the implementation that prints those lines to the terminal.
/// Why:
///     `CheckoutBootReporter` extends that trait so the boot driver's own `line` method and the shared whole-run
///     messages are carried by one reporter,
///     and the terminal implementation supplies the production `line` method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalGuestRunReporter, type GuestRunReporter } from '../../bin/mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    TerminalGuestRunReporter,
};
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and the folder its logs go in,
///     which the lifecycle messages name the guest by.
/// Why:
///     `RecordingCheckoutBootReporter`'s whole-run methods take a `GuestChosen` and print its name in the message they record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal the whole-run reporter's destroy message carries.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `destroy_also_failed` prints the refusal's `name()` and `message()` beside the guest name,
///     so a failed destroy after a kept guest shows both its class and its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('...');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// One reporter that carries the whole-run lines and ordinary output lines.
pub trait CheckoutBootReporter: GuestRunReporter {
    /// Print or record one ordinary output line.
    fn line(
        &mut self,
        text: &str,
    );
}

/// Give the terminal reporter the boot driver's ordinary output line.
/// What:
///     `impl CheckoutBootReporter for TerminalGuestRunReporter` prints a boot driver line with `println!`,
///     adding one newline for whatever text the driver passed.
/// Why:
///     A real run must show the boot-answer panel lines and the step-finished line on standard output,
///     while the whole-run messages keep coming from the shared terminal implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// TerminalGuestRunReporter.prototype.line = function (text: string) { console.log(text); };
/// ```
impl CheckoutBootReporter for TerminalGuestRunReporter {
    /// What:
    ///     `fn line(&mut self, text: &str)` writes `text` followed by a newline to standard output.
    /// Why:
    ///     This is the production face of `line`,
    ///     which tests replace with a recorder instead of capturing the process's output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(text);
    /// ```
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

/// Give the recording reporter the boot driver's ordinary output line.
/// What:
///     `impl CheckoutBootReporter for RecordingCheckoutBootReporter` appends each driver line onto the record's
///     `stdout_lines` vector.
/// Why:
///     Tests read the exact lines the driver would have printed from the record rather than from the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// RecordingCheckoutBootReporter.prototype.line = function (text: string) { this.stdoutLines.push(text); };
/// ```
impl CheckoutBootReporter for RecordingCheckoutBootReporter {
    /// What:
    ///     `fn line(&mut self, text: &str)` copies `text` into the recording reporter's `stdout_lines`.
    /// Why:
    ///     Tests judge the boot-answer and step-finished lines the driver produced from this list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.stdoutLines.push(text);
    /// ```
    fn line(
        &mut self,
        text: &str,
    ) {
        self.stdout_lines.push(text.to_owned());
    }
}

/// Give the recording reporter the whole-run lifecycle messages.
/// What:
///     `impl GuestRunReporter for RecordingCheckoutBootReporter` records the three whole-run messages a run's cleanup
///     prints:
/// a kept guest,
///     a guest the run did not create,
///     and a destroy that also failed.
/// Why:
///     Tests read those lifecycle lines from the record's two vectors,
///     so the boot driver can be driven through a whole run without printing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingCheckoutBootReporter implements GuestRunReporter { keptGuest(...) {} noGuestDestroyed(...) {} destroyAlsoFailed(...) {} }
/// ```
impl GuestRunReporter for RecordingCheckoutBootReporter {
    /// What:
    ///     `fn kept_guest` appends one `<label>: --keep-guest kept '<name>' to inspect and destroy` line to `stdout_lines`.
    /// Why:
    ///     A run that kept its guest prints this line on standard output,
    ///     and the test reads it from the same list as the driver's ordinary lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.stdoutLines.push(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
    /// ```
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

    /// What:
    ///     `fn no_guest_destroyed` appends one `<label>: no guest was destroyed, because this run did not create '<name>'`
    ///     line to `stderr_lines`.
    /// Why:
    ///     The message warns on standard error that another run's guest was left standing,
    ///     and the test reads that vector to prove it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.stderrLines.push(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
    /// ```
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

    /// What:
    ///     `fn destroy_also_failed` appends one `git-policy guest run: destroying '<name>' also failed: <class>: <message>`
    ///     line to `stderr_lines`.
    /// Why:
    ///     A cleanup that failed after a run error must not hide behind the first error,
    ///     so the guest name,
    ///     the refusal class and its sentence all reach standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.stderrLines.push(`git-policy guest run: destroying '${chosen.name}' also failed: ${destruction.name()}: ${destruction.message()}`);
    /// ```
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
