//! What:
//!  How a started program ended:
//!  the exit code it called with,
//!  or the signal number that ended it.
//! Why:
//!  A child killed by a signal has no exit code,
//!  and every caller that reports how a step ended needs both cases.
//!  This module stood in the program's `invocation/forwarding.rs` until round 11 lifted it here,
//!  because a watcher of a started program reads it and names no file of the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ChildOutcome = { exited: number } | { signaled: number };
//! ```

/// What:
///  How a started child ended.
///  `i32` is a signed 32-bit integer,
///  the type of exit codes and signal numbers
///  (siblings `u8`,
///  `i64`).
/// Why:
///  A child killed by a signal has no exit code;
///  callers need both cases to report the child's result faithfully.
///  `i32` is what the operating system returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChildOutcome = { exited: number } | { signaled: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChildOutcome {
    /// The child called `exit` with this code.
    Exited(i32),
    /// The child was terminated by this signal number.
    Signaled(i32),
}

/// What:
///  Read a finished child's status into a `ChildOutcome`.
///  `#[cfg(unix)]` on the inner block compiles it only on Unix-like systems.
/// Why:
///  Unix reports either an exit code or a terminating signal,
///  never both.
///  Other systems report only an exit code.
///  One function serves both,
///  so the part every system shares is the part every test run exercises;
///  a status that is neither
///  cannot be reported faithfully and counts as a general failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outcomeOf(status: { code: number | null; signal: number | null }): ChildOutcome;
/// ```
pub fn outcome_of(status: std::process::ExitStatus) -> ChildOutcome {
    // `if let Some(code) = ...` runs only when the child exited normally.
    if let Some(code) = status.code() {
        return ChildOutcome::Exited(code);
    }
    #[cfg(unix)]
    {
        // The trait adds `.signal()` to exit statuses on Unix.
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return ChildOutcome::Signaled(signal);
        }
    }
    return ChildOutcome::Exited(1);
}
