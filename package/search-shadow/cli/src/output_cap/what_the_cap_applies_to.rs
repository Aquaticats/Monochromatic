//! What:
//! The one decision the cap turns on:
//! whether this run's standard output is watched by nothing that a person reads,
//! which is a file,
//! a pipe or `/dev/null`,
//! and not a terminal.
//! Why:
//! The incident that asked for the cap (issue 3474) wrote 13,328,044,032 bytes into a file,
//! so the case a cap protects is an output nothing is watching.
//! A terminal is left alone:
//! capping there would cost the real tool its terminal
//! (no colors,
//! and a full-screen tool such as `ncdu` cannot work at all).

/// Imports `IsTerminal`,
/// the trait that adds `.is_terminal()` to a standard stream.
use std::io::{
    self,
    IsTerminal,
};

/// What:
/// `pub fn cap_applies(output_is_terminal: bool) -> bool` answers whether the cap runs at all.
/// Why:
/// It is a named question with one answer a unit test can pin,
/// where `!output_is_terminal` at the call site reads as a mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const capApplies = (outputIsTerminal: boolean): boolean => !outputIsTerminal;
/// ```
pub fn cap_applies(output_is_terminal: bool) -> bool {
    // What:     `!output_is_terminal` is the whole rule: every output that is not a terminal is capped.
    // Why:      An output a terminal shows is being watched by the person who asked for it, and that person can stop
    // it with the terminal's own keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !outputIsTerminal;
    // ```
    return !output_is_terminal;
}

/// What:
/// `pub fn standard_output_is_terminal() -> bool` asks whether this process's standard output is a terminal.
/// Why:
/// The shim asks it to choose between replacing itself with the real tool (a terminal)
/// and running the tool as a child it copies from (`cap_applies`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const standardOutputIsTerminal = (): boolean => process.stdout.isTTY === true;
/// ```
pub fn standard_output_is_terminal() -> bool {
    // What:     `io::stdout().is_terminal()` asks the operating system whether file descriptor 1 is a terminal.
    // Why:      Asking the system is the only answer that is right for every case: a file, a pipe, `/dev/null` and a
    // terminal are four different things, and only the last is one a person is reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.stdout.isTTY === true;
    // ```
    return io::stdout().is_terminal();
}

/// The unit test of the decision.
#[cfg(test)]
#[path = "what_the_cap_applies_to_tests.rs"]
mod tests;
