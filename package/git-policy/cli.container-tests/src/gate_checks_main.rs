//! What:
//!  The shared exit path of the gate commands and the line printer they use.
//! Why:
//!  A gate command refusal prints only its own sentence and exits one,
//!  while any other defect is rethrown so it never reads as a gate refusal.
//!  Captured from `package/git-policy/cli/bin/native-gate-main.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateRefusalExitCode, printLine, runGateMain } from './native-gate-main.ts';
//! ```

/// Import `std::fmt` for the unexpected failure's sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // String(error) prints the message.
/// ```
use std::fmt;

/// Import `std::io` and its write trait for the testable line writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.log writes a line.
/// ```
use std::io::{
    self,
    Write,
};

/// Import the refusal type caught and reported by `run_gate_main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// Re-export the refusal exit status shared with the verdict readers.
///
/// What:
///  `GATE_REFUSAL_EXIT_CODE` is one,
///  the status a person-actionable refusal earns.
/// Why:
///  the constant already lives in the verdict constants module and has one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateRefusalExitCode = 1;
/// ```
pub use crate::gate_verdict_constants::GATE_REFUSAL_EXIT_CODE;

/// One unexpected failure that is not a gate refusal.
///
/// What:
///  `UnexpectedFailure` holds the error name and message so a caller or fixture can tell a defect from a refusal;
///  its sibling a plain `String` would lose the class name.
/// Why:
///  `runGateMain` rethrows anything that is not `NativeGateError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: error.name, message: error.message }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnexpectedFailure {
    /// The TypeScript-style error class name.
    pub name: String,
    /// The error's message text.
    pub message: String,
}

/// What one gate command's body may return.
///
/// What:
///  `GateMainFailure` is either a refusal the wrapper reports or an unexpected failure it rethrows;
///  its sibling a single error type would lose that distinction.
/// Why:
///  only a refusal is printed and converted to status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): Promise<number> // throws NativeGateError or any defect
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateMainFailure {
    /// A person-actionable refusal.
    Refusal(
        /// The refusal with its recorded class name and sentence.
        NativeGateError,
    ),
    /// An unexpected defect that must reach the caller.
    Unexpected(
        /// The defect's message text and where it came from.
        UnexpectedFailure,
    ),
}

/// Print one line of gate command output.
///
/// What:
///  uses `println!` so standard output adds the newline,
///  writing no log prefix.
/// Why:
///  the command output is the product a coordinator reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line);
/// ```
pub fn print_line(line: &str) {
    println!("{line}");
}

/// Write one line and its newline into an arbitrary writer.
///
/// What:
///  returns the write result so tests can inspect bytes without replacing stdout.
/// Why:
///  `print_line` needs one standard-output binding while fixtures compare lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(`${line}\n`);
/// ```
pub fn print_line_to<W: Write>(
    line: &str,
    writer: &mut W,
) -> io::Result<()> {
    return writeln!(writer, "{line}");
}

/// Run one gate command body and turn a refusal into status one.
///
/// What:
///  calls `main`,
///  reports a `NativeGateError` message through `report` and returns the refusal status,
///  and returns any unexpected failure unchanged for the caller to rethrow.
/// Why:
///  a coordinator reads refusal sentences beside a gate log,
///  while a package defect keeps its failure instead of reading as a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGateMain({ main, report = console.error }): Promise<number> {
///   try { return await main(); }
///   catch (error) {
///     if (!(error instanceof NativeGateError)) throw error;
///     report(error.message);
///     return gateRefusalExitCode;
///   }
/// }
/// ```
pub async fn run_gate_main<F, Fut, R>(
    main: F,
    report: &mut R,
) -> Result<i32, UnexpectedFailure>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<i32, GateMainFailure>>,
    R: FnMut(&str),
{
    match main().await {
        Ok(status) => {
            return Ok(status);
        }
        Err(GateMainFailure::Refusal(error)) => {
            report(error.message());
            return Ok(GATE_REFUSAL_EXIT_CODE);
        }
        Err(GateMainFailure::Unexpected(unexpected)) => {
            return Err(unexpected);
        }
    }
}

/// Render an unexpected failure as its message for test diagnostics.
///
/// What:
///  `Display` writes the message field unchanged.
/// Why:
///  tests compare a rethrown defect by its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for UnexpectedFailure {
    /// Write the failure's message into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// Sidecar controls for the captured main cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-gate-main cases in the gate checks corpus.
/// ```
#[cfg(test)]
#[path = "gate_checks_main_tests.rs"]
mod tests;
