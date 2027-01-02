//! What:
//!     Holds the two answers every command shares:
//!     hand over,
//!     or the streams and status.
//! Why:
//!     Every command answer names the same choice without any provider's words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type SizesAnswer = { kind: 'handOver' } | { kind: 'answered'; stdout: string; stderr: string; status: number };
//! ```

/// What this answer is:
/// a hand-over to today's program,
/// or today's lines and status.
/// What:
///     `HandOver` asks `main` to start Node with the caller's words,
///     `Answered` carries the standard output,
/// standard error and exit status.
///     Its sibling in `command_line_answer` is the general answer of every command.
/// Why:
///     A missing or old kept file leaves the call to today's program with nothing printed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SizesAnswer = { kind: 'handOver' } | { kind: 'answered'; stdout: string; stderr: string; status: number };
/// ```
// What: `#[derive(Clone)]` lets one shared listing answer be copied to every waiting caller.
// Why:  each caller's handler writes its own copy to that caller's open output and error.
#[derive(Clone)]
pub(crate) enum SizesAnswer {
    /// The call needs today's program,
    /// such as when a kept file is missing or too old.
    HandOver,
    /// The command answered with today's streams and status.
    Answered {
        /// Text printed on standard output.
        stdout: String,
        /// Text printed on standard error.
        stderr: String,
        /// Process exit status.
        status: i32,
    },
}
