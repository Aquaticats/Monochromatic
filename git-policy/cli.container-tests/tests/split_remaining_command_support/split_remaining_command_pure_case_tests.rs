//! What:
//!  Captured pure line-printing cases replayed against the Rust port.
//! Why:
//!  Each TypeScript `lineOf` control gets its own named Rust test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(lineOf({ reading })).toBe(expected);
//! ```

use super::runner::check_pure_case;

/// Captured TypeScript case:
/// a line names its round,
/// its reading and how much was read,
/// and never reads done on a reading of nothing.
#[test]
fn split_remaining_command_line_names_its_round_and_never_reads_done_on_nothing() {
    check_pure_case("line-of-zero-count-not-done");
}

/// Captured TypeScript case:
/// a line names the tool that failed apart from the finding it was read with.
#[test]
fn split_remaining_command_line_names_the_tool_that_failed() {
    check_pure_case("line-of-tool-failure");
}
