//! What:
//!  How a typed network command ended when the wrapper kept Git as its child:
//!  a code passes through,
//!  and a signal is this process's to end by.
//! Why:
//!  The plain forward replaced this process with Git,
//!  so its caller saw `WIFSIGNALED` when Git was signalled;
//!  a route that keeps a process around Git has to end the same way,
//!  or a script takes the wrong branch
//!  (`forwarding::end_as_git_ended`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type TypedNetworkCommandEnding = { ran: number } | { signalled: number };
//! ```

/// What:
///  How a typed network command ended when the wrapper kept Git as its child.
/// Why:
///   A code passes through,
///  and a signal is this process's to end by,
///   exactly as the process replacement let Git's caller see it
///   (`forwarding::end_as_git_ended`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TypedNetworkCommandEnding = { ran: number } | { signalled: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypedNetworkCommandEnding {
    /// Git exited with this code,
    /// and the wrapper's exit is the same code.
    Ran(i32),
    /// A signal ended Git;
    /// the wrapper ends by that signal,
    /// and this number is the fallback code.
    Signalled(i32),
}

impl TypedNetworkCommandEnding {
    /// What:
    ///  The code this process ends with,
    ///  after ending by Git's own signal when a signal ended Git.
    /// Why:
    ///   The plain forward replaced this process with Git,
    ///  so its caller saw `WIFSIGNALED` when Git was signalled;
    ///   a route that keeps a process around Git has to end the same way or a script takes the wrong branch
    ///   (`forwarding::end_as_git_ended`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exitCode(): number { return this.ran ?? endAsGitEnded(this.signalled); }
    /// ```
    pub fn exit_code(self) -> i32 {
        // `match` picks by variant and binds the number the variant carries.
        return match self {
            TypedNetworkCommandEnding::Ran(code) => code,
            TypedNetworkCommandEnding::Signalled(signal) => {
                crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::end_as_git_ended(signal)
            }
        };
    }
}
