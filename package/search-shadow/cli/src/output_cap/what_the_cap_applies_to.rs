//! What:
//! The one decision the cap turns on,
//! once for each of the tool's two streams:
//! whether a stream is watched by nothing that a person reads,
//! which is a file,
//! a pipe or `/dev/null`,
//! and not a terminal.
//! Why:
//! The incident that asked for the cap (issue 3474) wrote 13,328,044,032 bytes into a file,
//! so the case a cap protects is a stream nothing is watching.
//! A terminal is left alone:
//! capping there would cost the real tool its terminal
//! (no colors,
//! and a full-screen tool such as `ncdu` cannot work at all).
//! Each stream answers the question for itself and no other,
//! so a run whose standard output is a file and whose standard error is a terminal is capped on the file alone,
//! and a run whose standard error is a file and whose standard output is a terminal is capped on the messages.
//! A stream the decision does not cap keeps the caller's own descriptor:
//! the tool writes into the terminal itself,
//! with no pipe and no count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-the-cap-applies-to.ts
//! export const capApplies = (streamIsTerminal: boolean): boolean => !streamIsTerminal;
//! export const cappedStreams = (): CappedStreams => ({ standardOutput: capApplies(process.stdout.isTTY), standardError: capApplies(process.stderr.isTTY) });
//! ```

/// Imports `IsTerminal`,
/// the trait that adds `.is_terminal()` to a standard stream.
use std::io::{
    self,
    IsTerminal,
};

/// What:
/// `pub struct CappedStreams` answers,
/// for one run,
/// which of the tool's two streams the shadow pipes and counts.
/// The siblings a reader might expect are a `bool` (which would cap both streams or neither)
/// and a list of names (which allocates a list of at most two and cannot be read in one place).
/// Why:
/// The two answers are decided together and read together:
/// the shim asks whether any stream is capped at all,
/// and the capped run asks which pipe to open for each stream.
/// One record keeps the pair from being asked twice and answered differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CappedStreams = { standardOutput: boolean; standardError: boolean };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CappedStreams {
    /// Whether the tool's standard output is piped and counted.
    pub standard_output: bool,
    /// Whether the tool's standard error is piped and counted.
    pub standard_error: bool,
}

/// The questions one run's two streams are asked.
impl CappedStreams {
    /// What:
    /// `pub fn of_streams(standard_output_is_terminal, standard_error_is_terminal) -> CappedStreams` answers which
    /// streams a run with those two descriptors caps.
    /// Why:
    /// A unit test can pin all four combinations of terminal and file without a terminal,
    /// and the run's own answer is computed from the same function.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ofStreams = (outputIsTerminal: boolean, errorIsTerminal: boolean): CappedStreams => ({ standardOutput: capApplies(outputIsTerminal), standardError: capApplies(errorIsTerminal) });
    /// ```
    pub fn of_streams(
        standard_output_is_terminal: bool,
        standard_error_is_terminal: bool,
    ) -> CappedStreams {
        // What:     `cap_applies(...)` of each stream's own answer is each field, so one stream's terminal leaves that
        // stream alone and does not decide the other's.
        // Why:      The two streams reach two different destinations, and only the stream nothing watches is the one
        // that can fill a disk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { standardOutput: capApplies(outputIsTerminal), standardError: capApplies(errorIsTerminal) };
        // ```
        return CappedStreams {
            standard_output: cap_applies(standard_output_is_terminal),
            standard_error: cap_applies(standard_error_is_terminal),
        };
    }

    /// What:
    /// `pub fn any(self) -> bool` answers whether this run caps at least one stream.
    /// Why:
    /// A run with a terminal on each stream is the run the shadow still replaces itself in,
    /// so the shim asks this before it starts a child.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const any = (capped: CappedStreams): boolean => capped.standardOutput || capped.standardError;
    /// ```
    pub fn any(self) -> bool {
        // What:     `self.standard_output || self.standard_error` is true for every run but the one whose two streams
        // are both terminals.
        // Why:      The `||` is what makes a run with one piped stream a child run and not a replacement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return capped.standardOutput || capped.standardError;
        // ```
        return self.standard_output || self.standard_error;
    }
}

/// What:
/// `pub fn cap_applies(stream_is_terminal: bool) -> bool` answers whether one stream's cap runs at all.
/// Why:
/// It is a named question with one answer a unit test can pin,
/// where `!stream_is_terminal` at the call site reads as a mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const capApplies = (streamIsTerminal: boolean): boolean => !streamIsTerminal;
/// ```
pub fn cap_applies(stream_is_terminal: bool) -> bool {
    // What:     `!stream_is_terminal` is the whole rule: every stream that is not a terminal is capped.
    // Why:      A terminal shows a stream to the person who asked for it, and that person can stop it with the
    // terminal's own keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !streamIsTerminal;
    // ```
    return !stream_is_terminal;
}

/// What:
/// `pub fn standard_output_is_terminal() -> bool` asks whether this process's standard output is a terminal.
/// Why:
/// The decision above needs that answer for the answer-stream,
/// and asking the system is the only answer that is right for every case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const standardOutputIsTerminal = (): boolean => process.stdout.isTTY === true;
/// ```
pub fn standard_output_is_terminal() -> bool {
    // What:     `io::stdout().is_terminal()` asks the operating system whether file descriptor 1 is a terminal.
    // Why:      A file, a pipe, `/dev/null` and a terminal are four different things, and only the last is one a
    // person is reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.stdout.isTTY === true;
    // ```
    return io::stdout().is_terminal();
}

/// What:
/// `pub fn standard_error_is_terminal() -> bool` asks whether this process's standard error is a terminal.
/// Why:
/// The messages reach the caller through a descriptor of their own,
/// so a run may have a terminal there while its standard output is a file,
/// and that stream is then left alone while the other is capped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const standardErrorIsTerminal = (): boolean => process.stderr.isTTY === true;
/// ```
pub fn standard_error_is_terminal() -> bool {
    // What:     `io::stderr().is_terminal()` asks the operating system whether file descriptor 2 is a terminal.
    // Why:      The tool's messages and its answer can reach two different destinations, and each one decides its own
    // cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.stderr.isTTY === true;
    // ```
    return io::stderr().is_terminal();
}

/// What:
/// `pub fn streams_to_cap() -> CappedStreams` asks this run's own two descriptors and answers which streams the cap
/// turns on.
/// Why:
/// The shim asks one question and gets the pair,
/// so the two answers cannot come from two reads of the process's descriptors at two moments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const streamsToCap = (): CappedStreams => CappedStreams.ofStreams(standardOutputIsTerminal(), standardErrorIsTerminal());
/// ```
pub fn streams_to_cap() -> CappedStreams {
    // What:     `CappedStreams::of_streams(standard_output_is_terminal(), standard_error_is_terminal())` is the one
    // place the two answers are put together.
    // Why:      The rule lives in `of_streams`, so the run and its tests decide the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ofStreams(standardOutputIsTerminal(), standardErrorIsTerminal());
    // ```
    return CappedStreams::of_streams(standard_output_is_terminal(), standard_error_is_terminal());
}

/// The unit tests of the decision.
#[cfg(test)]
#[path = "what_the_cap_applies_to_tests.rs"]
mod tests;
