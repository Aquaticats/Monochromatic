//! What:
//!  What one scoped command answered and what its client printed.
//! Why:
//!  The runner adds how long a command ran and what its scope counted to these values,
//!  and the client's exit must be told apart from its streams closing.
//!  The record types live apart from the runner so the runner and its client do not depend in a loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ScopeCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string }
//! ```

/// One scoped command's status,
/// both streams,
/// whether its deadline stopped it,
/// and why it never ran when it never did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeCommandOutcome {
    /// Status the command exited with,
    /// or minus one when it never ran to an exit.
    pub status: i32,
    /// What the command printed on standard output.
    pub stdout: String,
    /// What the command printed on standard error.
    pub stderr: String,
    /// Whether its deadline stopped it instead of it ending by itself.
    pub timed_out: bool,
    /// Why the command never ran to an exit,
    /// when it never did.
    pub problem: Option<String>,
}

/// The text a scoped client printed on both streams,
/// once its streams closed or its grace passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeProgramOutput = { stdout: string; stderr: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeProgramOutput {
    /// What the client printed on standard output.
    pub stdout: String,
    /// What the client printed on standard error.
    pub stderr: String,
}
