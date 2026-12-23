//! What:
//!  The line sink the managed-Git-lock guest driver writes its progress and refusals to.
//! Why:
//!  The binary prints each line as it happens,
//!  while a test needs the exact bytes without printing to the test runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.log(line); console.error(line);
//! ```

/// What:
///  The shared whole-run reporter trait whose lines the sink formats.
///  `GuestRunReporter` receives the kept,
///  refused-creation and refused-destruction events (sibling direct printing would hide them from tests).
/// Why:
///  The reporter adapter below turns those events into the captured lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`${label}: --keep-guest kept '${chosen.name}'`);
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;

/// What:
///  The chosen guest name and log folder record.
///  `GuestChosen` owns both strings (sibling `&str` would borrow from the parsed command line).
/// Why:
///  The reporter names the guest in each line it writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestChosen = { name: string; logDir: string };
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// What:
///  The typed refusal whose class name and message the destruction line prints.
///  `GuestScriptRefusal` carries both fields owned (sibling `String` alone would lose the error class).
/// Why:
///  A destruction that refused is reported beside the work's own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(destruction);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  A destination for complete driver lines and rendered error text.
///  A trait rather than one concrete writer lets the binary print and a test
///  collect the same calls (sibling `String` alone could not preserve timing).
/// Why:
///  The shared whole-run reporter takes a reporter implemented over this sink,
///  so its lines reach the chosen destination as soon as a step finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Output = { stdoutLine(line: string): void; stderrLine(line: string): void; stderrText(text: string): void };
/// ```
pub trait DriverOutput {
    /// Write one standard-output line,
    /// adding its newline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(line);
    /// ```
    fn stdout_line(
        &mut self,
        line: &str,
    );
    /// Write one standard-error line,
    /// adding its newline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(line);
    /// ```
    fn stderr_line(
        &mut self,
        line: &str,
    );
    /// Write already-rendered standard-error text without adding a newline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.stderr.write(text);
    /// ```
    fn stderr_text(
        &mut self,
        text: &str,
    );
}

/// What:
///  The production sink that prints to this process's standard streams.
///  An empty struct owns no state (sibling fields would only copy what the process streams already hold).
/// Why:
///  The binary's output matches the TypeScript driver's `console.log` and `console.error` lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const terminal = { log: console.log, error: console.error };
/// ```
pub struct TerminalDriverOutput;

/// What:
///     `impl DriverOutput for TerminalDriverOutput` gives the production sink the three writes:
///     `stdout_line` and `stderr_line` print one line with its newline through `println!` and `eprintln!`,
///     and `stderr_text` prints already-rendered text without adding one through `eprint!`.
/// Why:
///     The binary's progress and refusal lines then match the TypeScript driver's `console.log` and `console.error`
///     output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const terminal = { stdoutLine: console.log, stderrLine: console.error, stderrText: process.stderr.write };
/// ```
impl DriverOutput for TerminalDriverOutput {
    /// Print one line to standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(line);
    /// ```
    fn stdout_line(
        &mut self,
        line: &str,
    ) {
        // `println!` writes the line and a newline to standard output.
        // Why: The driver's finished and kept-guest lines are ordinary log lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(line);
        // ```
        println!("{line}");
    }

    /// Print one line to standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(line);
    /// ```
    fn stderr_line(
        &mut self,
        line: &str,
    ) {
        // `eprintln!` writes the line and a newline to standard error.
        // Why: Refusals and whole-run warnings belong on standard error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(line);
        // ```
        eprintln!("{line}");
    }

    /// Print rendered standard-error text exactly as given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.stderr.write(text);
    /// ```
    fn stderr_text(
        &mut self,
        text: &str,
    ) {
        // `eprint!` writes the text without adding another newline.
        // Why: A rendered command-line refusal already ends with its own newline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write(text);
        // ```
        eprint!("{text}");
    }
}

/// The reporter that writes the shared whole-run lines to the driver sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reporter = { keptGuest, noGuestDestroyed, destroyAlsoFailed };
/// ```
pub struct SinkGuestRunReporter<'sink, Output: DriverOutput> {
    /// Where each line is written as soon as the whole run reports it.
    pub output: &'sink mut Output,
}

/// What:
///     `impl<Output: DriverOutput> GuestRunReporter for SinkGuestRunReporter<'_, Output>` turns the three whole-run events
///     into lines:
///     a kept guest and its destroy hint on standard output,
///     a guest the run did not create on standard error,
///     and a destroy that also failed on standard error with the refusal's class and sentence.
/// Why:
///     The shared whole-run lifecycle reports those three events,
///     and the driver's sink needs the exact captured wording on the right stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reporter = { keptGuest, noGuestDestroyed, destroyAlsoFailed };
/// ```
impl<Output: DriverOutput> GuestRunReporter for SinkGuestRunReporter<'_, Output> {
    /// Report a guest kept for inspection on standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
    /// ```
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        let line: String = format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        );
        self.output.stdout_line(line.as_str());
    }

    /// Report a refused creation on standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
    /// ```
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        let line: String = format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        );
        self.output.stderr_line(line.as_str());
    }

    /// Report a destruction that refused beside the work's own refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
    /// ```
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        let line: String = format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        );
        self.output.stderr_line(line.as_str());
    }
}
