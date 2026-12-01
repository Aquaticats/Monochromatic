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
//! One name is left alone whatever its standard output is,
//! and it is asked here beside the terminal question:
//! `ncdu` (`cap_never_applies_to`).
//! Without a terminal its only working mode is an export,
//! which is one document written whole,
//! and a document cut at a byte count parses as nothing,
//! so the owner decided on 2026-12-01 that a run of that one name is never capped
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "Three answers of 2026-12-01T08:32:17-05:00:
//! `ncdu` and the output cap,
//! an acting `find` at the cap,
//! and a handed-on removal that finished").

/// Imports `IsTerminal`,
/// the trait that adds `.is_terminal()` to a standard stream.
use std::io::{
    self,
    IsTerminal,
};

/// What:
/// `pub fn cap_never_applies_to(tool_name: &str) -> bool` answers whether this tool's output is left uncapped whatever
/// it is attached to,
/// which is the start the shadow takes for a terminal.
/// Why:
/// `ncdu` is the one name the owner exempted
/// (2026-12-01,
/// `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "Three answers of 2026-12-01T08:32:17-05:00":
/// "when the name is `ncdu`,
/// the shadow takes the start it already takes for a terminal").
/// Its arguments are not read either way:
/// every run of the name is exempt,
/// whatever its flags and wherever its output goes,
/// because its export (`-o -`,
/// `-O -`) is one document and a document cut at a byte count is not a shorter document.
/// What bounds an export instead is the number of entries scanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const capNeverAppliesTo = (toolName: string): boolean => toolName === 'ncdu';
/// ```
pub fn cap_never_applies_to(tool_name: &str) -> bool {
    // What:     `tool_name == "ncdu"` compares the name the shadow was started under with the one exempted name, byte
    // for byte.
    // Why:      A name and not a flag: the decision covers every `ncdu` run, so nothing of its argument list is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return toolName === 'ncdu';
    // ```
    return tool_name == "ncdu";
}

/// What:
/// `pub fn cap_applies(output_is_terminal: bool, tool_name: &str) -> bool` answers whether the cap runs at all.
/// Why:
/// It is a named question with one answer a unit test can pin,
/// where `!output_is_terminal` at the call site reads as a mistake.
/// `tool_name` is the name the shadow was started under,
/// which the shim has before it chooses its start,
/// so the one name the cap never stops is answered here rather than at the call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const capApplies = (outputIsTerminal: boolean, toolName: string): boolean =>
///   !outputIsTerminal && !capNeverAppliesTo(toolName);
/// ```
pub fn cap_applies(
    output_is_terminal: bool,
    tool_name: &str,
) -> bool {
    // What:     `!output_is_terminal && !cap_never_applies_to(tool_name)` is the whole rule: every output that is not a
    // terminal is capped, except the output of the one tool whose only working mode without a terminal is a document.
    // Why:      An output a terminal shows is being watched by the person who asked for it, and that person can stop
    // it with the terminal's own keys; `ncdu` is the one tool whose answer a byte count breaks rather than shortens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !outputIsTerminal && !capNeverAppliesTo(toolName);
    // ```
    return !output_is_terminal && !cap_never_applies_to(tool_name);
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
