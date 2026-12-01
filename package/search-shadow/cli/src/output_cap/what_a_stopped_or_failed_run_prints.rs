//! What:
//! The three lines the cap writes to standard error:
//! the one a run the cap stopped prints,
//! the one a run whose killed tool did not go prints,
//! and the one a run whose output could not be delivered prints.
//! Why:
//! A shortened answer that does not say so is the failure this crate exists to prevent
//! (issue 3474's run printed 13,328,044,032 bytes and said nothing),
//! so the first line names the command,
//! which of the tool's two streams passed its cap,
//! how much of that stream was kept,
//! what was dropped,
//! and every way to read the rest,
//! and says that a tool which also changes what it walks was ended partway,
//! which is true whichever stream passed;
//! the second says that the tool the shadow killed is still there,
//! with its process number,
//! because a tool left behind keeps reading the disk with nobody watching its output;
//! and the third names what the output failed on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-a-stopped-or-failed-run-prints.ts
//! export function stoppedLine(name: string, args: string[], real: string, stream: Stream): string { ... }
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

/// Imports the name of the stream that passed its cap,
/// because the line has to say which side of the run was cut.
use super::the_two_streams_of_a_tool::Stream;

/// Imports the bound on waiting for a tool the cap killed,
/// so the line a person reads cannot drift from the figure the code waits,
/// which is the repository's rule that a shipped limit cites its measurement beside the value.
use super::stopping_the_tool::STOP_KILL_BOUND;

/// What:
/// `pub const NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK: &[&str]` lists the four shadowed finders,
/// the tools whose own command line can make them change what they walk while they print it.
/// Why:
/// The line is the only place a person learns that the tool was ended partway,
/// and a `find -delete` or a `find -exec` that stopped at the cap has left its work half done:
/// running the same words again starts that work over from its first path.
/// The four are the finders of the crate's seventeen shadowed names,
/// and each row of theirs in `ways_to_read_less.rs` is the finder's own.
/// What the sentence leaves to the reader is whether the command that ran used such a form:
/// `find -print` and `find -delete -print` reach the shadow as the same kind of argument list,
/// so the sentence says what a command that also changed something has left,
/// and a command that only printed has left no work at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK: readonly string[] = ['find', 'bfs', 'fd', 'fdfind'];
/// ```
pub const NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK: &[&str] = &["find", "bfs", "fd", "fdfind"];

/// What:
/// `const PARTIAL_WORK_SENTENCE: &str` is the one sentence the line adds for a tool in
/// `NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK`.
/// Why:
/// A `find -delete`,
/// `find -exec`,
/// `fd -x` or `bfs -exec` that stopped at the cap has left its work half done,
/// and running the same words again starts that work over from its first path.
/// The sentence begins with the space that separates it from the sentence before it,
/// so a line for a tool that only reads keeps exactly the words it had.
/// The period is the sentence's own,
/// because it is a whole sentence and not a row of the table the line folds into another.
/// Measured 2026-12-01T08:20:26-05:00 with GNU find 4.11.0 over `/usr/share`:
/// `-fprintf FILE '%p\n' -print` made 237,584 actions run directly and 141,246 through the shadow,
/// which ended 124 with 8,388,608 bytes of output and said nothing about the work it had left partway.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARTIAL_WORK_SENTENCE = ' A command that also changes what it walks, ...';
/// ```
const PARTIAL_WORK_SENTENCE: &str = " A command that also changes what it walks, as `find -delete`, `find -exec`, \
`fd -x` and `bfs -exec` do, was ended where it stood, so its work is partial, and running the real tool again repeats \
that work from its start; look at what it did first.";

/// What:
/// `fn partial_work_sentence(name: &str) -> &'static str` answers `PARTIAL_WORK_SENTENCE` for a name in
/// `NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK`,
/// and the empty text for every other name.
/// Why:
/// A tool that only reads has no work to leave partway,
/// and a sentence about partial work in its line would send its reader looking for a change that never happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function partialWorkSentence(name: string): string { ... }
/// ```
fn partial_work_sentence(name: &str) -> &'static str {
    // What:     `NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK.contains(&name)` answers whether this tool is one of the
    // four finders; a name that is not gets the empty text before any sentence is built.
    // Why:      Only the four can change what they walk from their own command line, so only their lines carry the
    // sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK.includes(name)) return '';
    // ```
    if !NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK.contains(&name) {
        return "";
    }
    // What:     `PARTIAL_WORK_SENTENCE` is the sentence, and its own leading space is what keeps the words before it and
    // after it apart.
    // Why:      The line composes it between two whole sentences, so the space is part of the sentence and not of the
    // format string that could leave a doubled space in a line without it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return PARTIAL_WORK_SENTENCE;
    // ```
    return PARTIAL_WORK_SENTENCE;
}

/// What:
/// `pub fn stopped_line(name, arguments, real, stream) -> String` builds the line a run the cap stopped writes to
/// standard error,
/// naming the stream that passed its cap.
/// Why:
/// It is the whole of what a person learns about the cut,
/// so it says what ran,
/// which stream was cut,
/// how much of that stream was kept,
/// that the rest of it was dropped,
/// and each way to read all of it or less of it,
/// and,
/// for a finder that can also change what it walks,
/// that its work was left partway.
/// The two streams need two remedies and two accounts of what was kept,
/// so the line has one branch and not one wording stretched over both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stoppedLine(name: string, args: string[], real: string, stream: Stream): string {
///   return `search-shadow: stopped \`${name} ${args.join(' ')}\` ...`;
/// }
/// ```
pub fn stopped_line(
    name: &str,
    arguments: &[OsString],
    real: &Path,
    stream: Stream,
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
    // What:     `ways` is the sentence of the tool that ran about printing less, and `partial_work` is the sentence
    // about work the command had already begun, or the empty text for a tool that only reads.
    // Why:      Both sentences are the same for the two streams: a tool that reads less of a tree writes fewer answers
    // and fewer messages, and a tool that was changing what it walks was ended where it stood whichever stream passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ways = waysToReadLess(name); const partialWork = partialWorkSentence(name);
    // ```
    let ways: &str = ways_to_read_less(name);
    let partial_work: &str = partial_work_sentence(name);
    // What:     `token` is the cap's own name for the stream that passed, built from `Stream::as_a_token_names_it`, so
    // the line and a caller's search of its log read the shipped token.
    // Why:      Two streams have two caps, and a reader has to be able to tell which of them fired.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = `limit=${stream === 'standard-output' ? 'output-cap' : 'standard-error-cap'}`;
    // ```
    let token: String = format!("limit={}", stream.as_a_token_names_it());
    // What:     `match stream` builds the line for the stream that passed:
    // the answer stream's line keeps the words a release before this one printed for it,
    // and the messages' line says the answer was cut where the run stopped,
    // because both pipes close when either stream passes its cap.
    // Why:      A reader of a cut on standard error would otherwise be told that everything printed past the cap was
    // dropped, which is true of neither stream past that point: the other stream's bytes were dropped as well.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stream === 'standard-output' ? outputLine() : errorLine();
    // ```
    return match stream {
        Stream::StandardOutput => format!(
            "search-shadow: stopped `{command}` after {MAX_OUTPUT_BYTES} bytes of standard output (the shadow's output cap, named `{token}`, exit status {CAPPED_EXIT_CODE}). Everything the real tool printed past that cap was dropped, so the standard output above is only its beginning, and its last line may be cut.{partial_work} To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: {ways}. To read all of it, run the real tool itself, whose path is {}; count the whole answer first, as `{} ... | wc --bytes`, and send it to a file only if there is room for that many bytes, because the run this cap answers filled a 16 GiB disk. An output a terminal shows is never capped.",
            real.display(),
            real.display(),
        ),
        Stream::StandardError => format!(
            "search-shadow: stopped `{command}` after {MAX_OUTPUT_BYTES} bytes of standard error (the shadow's cap on standard error, named `{token}`, exit status {CAPPED_EXIT_CODE}). Everything the real tool wrote to standard error past that cap was dropped, so the standard error above is only its beginning, and its last line may be cut, and standard output was cut where the run stopped, so that is not the tool's whole answer either.{partial_work} To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: {ways}. To read all of it, run the real tool itself, whose path is {}; count its messages first, as `{} ... 2>&1 >/dev/null | wc --bytes`, and send them to a file of their own only if there is room for that many bytes, because a file that fills is what this cap is for. A standard error a terminal shows is never capped.",
            real.display(),
            real.display(),
        ),
    };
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
