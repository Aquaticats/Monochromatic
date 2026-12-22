//! The shared exit path of the gate commands.
//!
//! What:
//!  Prints one product line to standard output,
//!  runs a gate command's main and prints a `NativeGateError` refusal to standard error as exit status one.
//! Why:
//!  A refusal stays one sentence with no stack trace while a defect still propagates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateRefusalExitCode, printLine, runGateMain } from './native-gate-main.ts';
//! ```

/// Re-export the refusal exit status the verdict and gate commands share.
///
/// What:
///     `GATE_REFUSAL_EXIT_CODE` is one.
/// Why:
///     the launch and main tip refuse with the same status as every gate command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateRefusalExitCode = 1;
/// ```
pub use crate::gate_verdict_constants::GATE_REFUSAL_EXIT_CODE;
/// Import the refusal type caught at the command boundary.
///
/// What:
///     `NativeGateError` is the one refusal the shared exit path prints.
/// Why:
///     a refusal is a sentence about the gate rather than a defect of the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// Print one line of a gate command's own output.
///
/// What:
///     writes the line and a newline to standard output.
/// Why:
///     the command's output is the product here and not a log record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function printLine(line: string): void {
///   console.log(line);
/// }
/// ```
pub fn print_line(line: &str) {
    println!("{line}");
}

/// Run one gate command's main and turn a refusal into an exit status.
///
/// What:
///     returns the status main answered,
///     or prints the refusal sentence to standard error and returns one.
/// Why:
///     every gate command shares one boundary and never prints a stack trace for a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runGateMain({ main, report }): Promise<number> {
///   try { return await main(); }
///   catch (error) { if (!(error instanceof NativeGateError)) throw error; report(error.message); return gateRefusalExitCode; }
/// }
/// ```
pub fn run_gate_main(
    main: impl FnOnce() -> Result<i32, NativeGateError>
) -> i32 {
    return match main() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("{}", error.message());
            return GATE_REFUSAL_EXIT_CODE;
        }
    };
}
