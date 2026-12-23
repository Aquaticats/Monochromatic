//! What:
//!  The typed records shared by the host control requirements,
//!  the host control gate and the host control runner.
//! Why:
//!  One name pair and one run shape are passed between all three modules,
//!  and keeping them in a leaf module avoids a module loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type HostControlName = { readonly suite: string; readonly test: string };
//! export type HostControlEnding = { kind: 'exited'; status: number } | { kind: 'stopped'; signal: string };
//! export type HostControlRun = { ending: HostControlEnding; output: string; timedOut: boolean };
//! ```

/// What:
///  Imports `fmt` to give the runner error a printable sentence.
///  The sibling `std::error::Error` trait is implemented separately for callers
///  that need a standard error.
/// Why:
///  The gate prints the error's sentence as `caughtValueText(error)` did in the TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in; Error carries its message.
/// ```
use std::fmt;

/// What:
///  `HostControlName` is one nextest status entry:
///  the binary nextest prints and the test's name inside it.
///  `String` owns both pieces because fixture inputs and run output outlive the borrowed line they came from;
///  the sibling `&str` could not be stored past one parsed line.
/// Why:
///  Required controls and observed passing or failing tests are compared by this pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlName = { readonly suite: string; readonly test: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostControlName {
    /// Binary identifier nextest prints before the test name.
    pub suite: String,
    /// Test name within that binary.
    pub test: String,
}

/// What:
///  `HostControlEnding` says whether the host control run exited with a status
///  or was stopped by a signal.
///  An enum is used instead of an optional status and optional signal because exactly one ending happened;
///  the sibling struct would allow both or neither.
/// Why:
///  The gate distinguishes a clean exit from a signal that cut the run short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlEnding = { kind: 'exited'; status: number } | { kind: 'stopped'; signal: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HostControlEnding {
    /// The program exited normally with this status.
    Exited {
        /// Exit status the program returned.
        status: i32,
    },
    /// A signal ended the program before it exited.
    Stopped {
        /// Signal name nextest or Node reported.
        signal: String,
    },
}

/// What:
///  `HostControlRun` is one finished host control run:
///  how it ended,
///  everything it printed and whether the gate deadline stopped it.
///  `String` owns the captured text because the gate judges it after the run returns;
///  the sibling borrowed text could not outlive the capture buffer.
/// Why:
///  The judge and gate cases read this single record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlRun = { readonly ending: HostControlEnding; readonly output: string; readonly timedOut: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostControlRun {
    /// How the run ended.
    pub ending: HostControlEnding,
    /// Everything the run printed.
    pub output: String,
    /// Whether the deadline stopped the run.
    pub timed_out: bool,
}

/// What:
///  `HostControlRunError` carries the sentence a runner that could not start
///  or could not be watched reports.
///  `String` owns the sentence;
///  the sibling `std::io::Error` would carry a host error code the gate prints through the same one-line path.
/// Why:
///  The gate catches any runner failure and prints the same refusal with the failure's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('the runner could not start');
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostControlRunError {
    /// User-facing sentence naming why the run could not start.
    message: String,
}

/// What:
///  `impl HostControlRunError` holds the runner error's constructor and its message reader.
/// Why:
///  the runner returns this error when it cannot start,
///  and the gate prints the message it carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HostControlRunError extends Error {}
/// ```
impl HostControlRunError {
    /// What:
    ///  `new` wraps a failure sentence for the gate to print.
    /// Why:
    ///  The runner returns this typed error instead of a bare string.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message)
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        // `Self { ... }` constructs the error while owning the sentence.
        return Self {
            // `.into()` owns a `&str` or `String` in the `String` field.
            message: message.into(),
        };
    }

    /// What:
    ///  `message` borrows the failure sentence.
    /// Why:
    ///  Tests compare the gate's printed line with the runner's message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        // `&self.message` lends the owned text as a borrowed slice.
        return self.message.as_str();
    }
}

/// What:
///  `impl fmt::Display for HostControlRunError` prints the error as its stored sentence alone.
/// Why:
///  a printed refusal must match the sentence the runner built,
///  with no type name in front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for HostControlRunError {
    /// What:
    ///  `fmt` writes the stored failure sentence into the formatter unchanged.
    /// Why:
    ///  the gate prints the error with `{}` and expects the runner's own words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(error.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // `write_str` prints the stored sentence unchanged.
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///  `impl std::error::Error for HostControlRunError` makes the runner error a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed class.
/// Why:
///  the gate's `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HostControlRunError extends Error {}
/// ```
impl std::error::Error for HostControlRunError {}
