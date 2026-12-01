//! What:
//! The three lines the cap writes to standard error:
//! the one a run the cap stopped prints,
//! the one a run whose killed tool did not go prints,
//! and the one a run whose output could not be delivered prints.
//! Why:
//! A shortened answer that does not say so is the failure this crate exists to prevent
//! (issue 3474's run printed 13,328,044,032 bytes and said nothing),
//! so the first line names the command,
//! the cap,
//! what was dropped,
//! and every way to read the rest;
//! the second says that the tool the shadow killed is still there,
//! with its process number,
//! because a tool left behind keeps reading the disk with nobody watching its output;
//! and the third names what the output failed on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-a-stopped-or-failed-run-prints.ts
//! export function stoppedLine(name: string, args: string[], real: string): string { ... }
//! export function didNotGoLine(name: string, real: string, process: number): string { ... }
//! export function couldNotPassOn(real: string, cause: string): string { ... }
//! ```

/// Imports the owned operating-system text type:
/// an argument of a search may not be valid UTF-8,
/// and the line shows it as best it can without changing what ran.
use std::ffi::OsString;

/// Imports the borrowed path type,
/// the real tool's path on `PATH`.
use std::path::Path;

/// Imports the cap and the status the line states,
/// so the figures a reader is told cannot drift from the code that enforces them.
use crate::constants::{
    CAPPED_EXIT_CODE,
    MAX_OUTPUT_BYTES,
};

/// Imports the sentence of the tool that ran,
/// because each shadowed tool offers a different way to print less.
use super::ways_to_read_less::ways_to_read_less;

/// Imports the bound on waiting for a tool the cap killed,
/// so the line a person reads cannot drift from the figure the code waits,
/// which is the repository's rule that a shipped limit cites its measurement beside the value.
use super::stopping_the_tool::STOP_KILL_BOUND;

/// What:
/// `pub fn stopped_line(name: &str, arguments: &[OsString], real: &Path) -> String` builds the line a run the cap
/// stopped writes to standard error.
/// Why:
/// It is the whole of what a person learns about the cut,
/// so it says what ran,
/// how much was kept,
/// that the rest was dropped,
/// and each way to read all of it or less of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stoppedLine(name: string, args: string[], real: string): string {
///   return `search-shadow: stopped \`${name} ${args.join(' ')}\` ...`;
/// }
/// ```
pub fn stopped_line(
    name: &str,
    arguments: &[OsString],
    real: &Path,
) -> String {
    // What:     `String::from(name)` makes an owned copy of the shadowed name to build the command text in; `name` is
    // borrowed and the line outlives the call.
    // Why:      The line quotes the command as it was typed, which starts with the name the shadow ran under.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let command = name;
    // ```
    let mut command: String = String::from(name);
    for argument in arguments {
        command.push(' ');
        // What:     `argument.to_string_lossy().as_ref()` reads the argument as text, replacing any byte that is not
        // valid UTF-8 with a placeholder, and `push_str` appends it.
        // Why:      The line is text on standard error, so it cannot carry the original bytes; the search that ran still
        // received them unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command += ' ' + Buffer.from(argument).toString('utf8');
        // ```
        command.push_str(argument.to_string_lossy().as_ref());
    }
    // What:     This tail is the line: `format!` fills the placeholders in the order given, `command` quotes what ran,
    // `MAX_OUTPUT_BYTES` and `CAPPED_EXIT_CODE` are the shipped figures, `real.display()` is the real tool's own path,
    // `ways_to_read_less(name)` is the sentence of the tool that ran, and `token` names the cap's own name.
    // Why:      Each remedy is a thing a reader can act on, and the order is the order of cost: reading less prints
    // less and cannot fill anything, while the real tool's whole answer may be larger than the disk;
    // the count tells a reader the size before they choose a file,
    // and the last sentence says why a terminal never sees this line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = 'limit=output-cap';
    // return `search-shadow: stopped \`${command}\` after ${MAX_OUTPUT_BYTES} bytes of output (named \`${token}\`, exit status ${CAPPED_EXIT_CODE}). ... To read less, narrow the request: a narrower path, or ${waysToReadLess(name)} ...`;
    // ```
    //
    // What:     `format!` fills the placeholders in the order given; `token` is the cap's own name, built as a
    // borrowed `&str` (a read-only piece of text, where `String` is the owned kind) because it is a fixed word.
    // Why:      The line printed `limit=output-cap` with no word saying what it names, which is a term a reader cannot
    // act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = 'limit=output-cap';
    // ```
    let token: &str = "limit=output-cap";
    // What:     `format!` builds the owned `String` this function answers: `{command}` is what the caller typed,
    // `{ways}` is the tool's own sentence, and the rest is the line's fixed words.
    // Why:      Nothing in the sentence says how much a tool's own limit limits, which is why the first remedy names
    // the narrower request and the tool's options rather than promising a bound on the output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `...`;
    // ```
    let ways: &str = ways_to_read_less(name);
    return format!(
        "search-shadow: stopped `{command}` after {MAX_OUTPUT_BYTES} bytes of output (the shadow's output cap, named `{token}`, exit status {CAPPED_EXIT_CODE}). Everything the real tool printed past that cap was dropped, so the output above is only its beginning, and its last line may be cut. To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: {ways}. To read all of it, run the real tool itself, whose path is {}; count the whole answer first, as `{} ... | wc --bytes`, and send it to a file only if there is room for that many bytes, because the run this cap answers filled a 16 GiB disk. An output a terminal shows is never capped.",
        real.display(),
        real.display(),
    );
}

/// What:
/// `pub fn did_not_go_line(name: &str, real: &Path, process: u32) -> String` builds the line a run prints when the tool
/// the cap killed was not reported gone inside `STOP_KILL_BOUND`.
/// Why:
/// The shadow ends while that tool may still be running,
/// so somebody has to be told:
/// which tool was killed (the name the person typed and the program the lookup chose),
/// that it did not go,
/// the process number to look up,
/// and how long it was given.
/// A run that said nothing here would leave a tool reading the disk with nobody reading its output,
/// which is the failure the carried signal exists to prevent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function didNotGoLine(name: string, real: string, process: number): string {
///   return `search-shadow: \`${name}\` was still there ${STOP_KILL_BOUND} ms after the \`SIGKILL\` ... process ${process} ...`;
/// }
/// ```
pub fn did_not_go_line(
    name: &str,
    real: &Path,
    process: u32,
) -> String {
    // What:     `STOP_KILL_BOUND.as_millis()` is the shipped bound as a whole number of milliseconds, and it is printed
    // rather than typed so the sentence and the wait read one figure.
    // Why:      A person deciding whether to look the process up needs to know how long it was given to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundMs = STOP_KILL_BOUND;
    // ```
    let bound_in_milliseconds: u128 = STOP_KILL_BOUND.as_millis();
    // What:     This tail is the line: `{name}` is the tool the person typed, `{real}` is the program the `PATH` lookup
    // chose, `{process}` is the number the signal was sent to, and the two commands are the checks a person can make.
    // Why:      Every sentence is a thing the reader can act on: what was killed, that it did not go, that nothing reads
    // its output any more, how to look at it, and how to end it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `search-shadow: \`${name}\` was still there ${boundMs} ms after the \`SIGKILL\` the shadow sent it, so the real tool at ${real}, process ${process}, may still be running. ...`;
    // ```
    return format!(
        "search-shadow: `{name}` was still there {bound_in_milliseconds} ms after the `SIGKILL` the shadow sent it, so the real tool at {}, process {process}, may still be running: the kernel has not released it, and this shadow ends without it. Nothing is reading its output any more, so a tool that is still writing ends at its next write, and one the kernel is holding ends when the call it is inside returns. Look at it with `ps --pid {process}`, and end it with `kill -9 {process}` if it should not be there.",
        real.display(),
    );
}

/// What:
/// `pub fn could_not_pass_on(real: &Path, cause: &str) -> String` builds the line a run prints when the real tool's
/// output could not be delivered to whoever asked for it.
/// Why:
/// A disk that filled,
/// or an input/output error,
/// ends the run in a way the caller has to be told about:
/// the answer on standard output is short,
/// and the line says what stopped it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function couldNotPassOn(real: string, cause: string): string {
///   return `search-shadow: could not pass ${real}'s output on: ${cause}`;
/// }
/// ```
pub fn could_not_pass_on(
    real: &Path,
    cause: &str,
) -> String {
    // What:     This tail builds the line: the possessive form of the real tool's path, and the system's own words for
    // what went wrong ("No space left on device", "Input/output error").
    // Why:      The cause is the system's text, which a person can look up, rather than a sentence of the shadow's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `search-shadow: could not pass ${real}'s output on: ${cause}`;
    // ```
    return format!(
        "search-shadow: could not pass {}'s output on: {cause}",
        real.display()
    );
}

/// The unit tests of the three lines.
#[cfg(test)]
#[path = "what_a_stopped_or_failed_run_prints_tests.rs"]
mod tests;
