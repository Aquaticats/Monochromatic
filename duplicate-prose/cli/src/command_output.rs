//! What:
//!     Writes and flushes the summary lines of the embed and score commands.
//! Why:
//!     Both commands print their estimate before paying and their spent totals after,
//!     and a closed standard output must fail with the command's own advice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commandOutput.ts
//! export function writeSummaryLine(output, command, line): void
//! export function flushSummary(output, command): void
//! ```

/// Import the writer trait so the commands can write to standard output or a test buffer.
/// What:
///     `Write` is the trait of anything that accepts bytes and reports write failures;
///     its sibling `BufWriter` adds a buffer around another writer.
/// Why:
///     Taking any writer lets tests call the library and inspect the printed summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream.
/// ```
use std::io::Write;

/// What:
///     Writes one summary line to the command's output writer.
/// Why:
///     Every summary line of a command shares the same failure message when standard output is closed or full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeSummaryLine(output: Writable, command: string, line: string): void {
///   try { output.write(line + '\n'); } catch (error) { throw new Error(`... duplicate-prose ${command} again`); }
/// }
/// ```
pub(crate) fn write_summary_line<W: Write>(
    output: &mut W,
    command: &'static str,
    line: &str,
) -> Result<(), String> {
    // `writeln!` writes the line and its line break and reports a closed or full stream.
    writeln!(output, "{line}").map_err(|error| {
        return format!(
            "standard output: cannot write the {command} summary: {error}; check that standard output is open and writable, then run duplicate-prose {command} again"
        );
    })?;
    return Ok(());
}

/// What:
///     Flushes the summary writer before requests begin or the command ends.
/// Why:
///     A reader must see the estimate before a long paid request starts,
///     and a closed pipe must fail before finishing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flushSummary(output: Writable, command: string): void {
///   try { output.flush(); } catch (error) { throw new Error(`... duplicate-prose ${command} again`); }
/// }
/// ```
pub(crate) fn flush_summary<W: Write>(
    output: &mut W,
    command: &'static str,
) -> Result<(), String> {
    // `flush` pushes buffered bytes to the underlying stream.
    output.flush().map_err(|error| {
        return format!(
            "standard output: cannot flush the {command} summary: {error}; check that standard output is open and writable, then run duplicate-prose {command} again"
        );
    })?;
    return Ok(());
}
