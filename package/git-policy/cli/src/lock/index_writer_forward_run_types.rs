//! What:
//!  The two records a coordinated forward passes around:
//!  what a forward that stays alive around Git needs,
//!  and how such a forward ended.
//! Why:
//!  `index_writer_forward.rs` runs the command,
//!  and the file that decides the pull half of it and the file that watches the second pass
//!  both name these records from their own files;
//!  the records stand in a file that imports none of those three,
//!  so the file that runs a command and the files that read what it left never use each other in a loop
//!  (`AGENTS.md` rule `LYF`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CoordinatedForward = { realGit: string; arguments: string[]; overlay: [string, string][]; identity: WorktreeIdentity; command: ResolvedCommand; environment: [string, string][]; copy?: CopyFacts };
//! type CoordinatedRun = 'not-coordinated' | { ran: number } | { killed: number } | { failed: { stderr: string; code: number } };
//! ```

/// The command after alias expansion,
/// which decides what runs around Git.
use crate::invocation::forwarded_command::ResolvedCommand;
/// The facts a settled forward carries.
use crate::worktree::worktree_command_facts::CopyFacts;
/// The repository shape the invocation selects.
use crate::worktree::worktree_identity::WorktreeIdentity;
/// `OsString` is owned operating-system text of raw bytes
/// (its sibling `String` must be UTF-8).
use std::ffi::OsString;
/// `PathBuf` is an owned filesystem path
/// (its siblings `Path` and `&Path` borrow one).
use std::path::PathBuf;

/// What:
///  Everything a forward that stays alive around Git needs,
/// owned,
/// so the planned action can carry it.
/// Why:
///   The plan decides that the wrapper stays alive;
/// the run performs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForwardToRealGit = { realGit: string; args: string[]; overlay: [string, string][]; identity; command; environment };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoordinatedForward {
    /// Real Git executable,
    /// as an owned `PathBuf` rather than a borrowed `Path`,
    /// because the action outlives the plan that read it.
    pub real_git: PathBuf,
    /// Arguments Git receives,
    ///  as the caller gave them.
    ///  `Vec<OsString>` is a growable list of owned byte strings (sibling `&[OsString]` borrows one),
    ///  and the arguments stay the caller's own bytes because Git reads them as the operating system gives them.
    pub arguments: Vec<OsString>,
    /// Environment variables added to Git's inherited environment.
    pub overlay: Vec<(OsString, OsString)>,
    /// Repository shape of the invocation.
    pub identity: WorktreeIdentity,
    /// The command after alias expansion,
    ///  which decides what runs around Git.
    pub command: ResolvedCommand,
    /// The environment the invocation inherited.
    pub environment: Vec<(OsString, OsString)>,
    /// The linked-worktree copy to settle around Git,
    /// when it applies to this invocation.
    ///  `Option<T>` is TS's `T | undefined`.
    pub copy: Option<CopyFacts>,
}

/// What:
///  How a forward that stays alive around Git ended.
/// Why:
///   Only a run that did not stay alive may replace the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForwardOutcome = 'not-coordinated' | { exitCode: number } | { signal: number } | { stderr: string; exitCode: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoordinatedRun {
    /// Nothing needs the wrapper alive;
    ///  the caller replaces its process with Git.
    NotCoordinated,
    /// Git ran as a child and exited with this status.
    Ran(i32),
    /// The signal that ended Git,
    /// whose death the caller repeats after the run has returned.
    Killed(i32),
    /// The command did not run;
    ///  its standard error and exit status.
    Failed {
        /// Text for standard error.
        stderr: String,
        /// Exit status.
        code: i32,
    },
}
