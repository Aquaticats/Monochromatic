//! What:
//!  What a command hands back when it runs:
//!  the exit status and the bytes of each stream of a command that only finishes,
//!  how one forwarded run ended,
//!  the facts a forward that stays alive around Git carries,
//!  and how that forward ended.
//! Why:
//!  Returning the answer of a command that only finishes as a value keeps the one place that writes a report
//!  (`what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::exit_report_written::write_exit`),
//!  so a later sweep over every exit still sees these commands,
//!  and it lets three folders stop naming the one that decides what a command ends in
//!  (`doc/planning/cli-git-crate-split-round-4-the-five-changed-signatures.md`,
//!  "Commands that only finish").
//!  The three records of a forwarded run stand beside it because they are one run's answer at the other level:
//!  a run the wrapper handed to Git says how it ended,
//!  and a forward that stays alive around Git says what it carries and how it ended,
//!  so the file that runs a command and the files that read what it left never use each other in a loop
//!  (`AGENTS.md` rule `LYF`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Finished = { code: number; standardOutput: Uint8Array; standardError: Uint8Array };
//! type ForwardedRun = { kind: 'ran'; code: number } | { kind: 'killed'; signal: number } | { kind: 'failed'; stderr: string; code: number };
//! type CoordinatedForward = { realGit: string; arguments: string[]; overlay: [string, string][]; identity: WorktreeIdentity; command: ResolvedCommand; environment: [string, string][]; copy?: CopyFacts };
//! type CoordinatedRun = 'not-coordinated' | { ran: number } | { killed: number } | { failed: { stderr: string; code: number } };
//! ```

/// The command after alias expansion,
/// which decides what runs around Git.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::ResolvedCommand;
/// The facts a settled forward carries.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
/// The repository shape the invocation selects.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// `OsString` is owned operating-system text of raw bytes
/// (its sibling `String` must be UTF-8).
use std::ffi::OsString;
/// `PathBuf` is an owned filesystem path
/// (its siblings `Path` and `&Path` borrow one).
use std::path::PathBuf;

/// What:
///  What a command that only finishes hands back:
///  the status it ends with,
///  and the bytes of what it answers and of what it explains.
///  `i32` is a signed 32-bit integer and is the type of a process exit status;
///  its unsigned sibling `u32` cannot hold the negative statuses a signal leaves.
///  `Vec<u8>` is an owned run of bytes,
///  whose text sibling is `String`;
///  the doctor's report names hook files by the bytes of their paths,
///  and a pathname spelled as text with replacement characters names a different file.
/// Why:
///   The top level turns this one value into the action it runs,
///  so no command that only finishes needs to know how a report is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finished = { code: number; standardOutput: Uint8Array; standardError: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finished {
    /// The status the command ends with.
    pub(crate) code: i32,
    /// What the command answers,
    /// as bytes.
    pub(crate) standard_output: Vec<u8>,
    /// What it explains,
    /// as bytes.
    pub(crate) standard_error: Vec<u8>,
}

/// How a command's answer is built.
impl Finished {
    /// What:
    ///  A command that printed `text` on standard output and ended with `code`,
    ///  and said nothing on standard error.
    ///  `&str` is borrowed UTF-8 text,
    ///  whose owned sibling is `String`.
    /// Why:
    ///   The help text and the list of traditional hooks are text a person reads,
    ///  and a caller that has text should not have to convert it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static saying(code: number, text: string): Finished
    /// ```
    pub(crate) fn saying(
        code: i32,
        text: &str,
    ) -> Finished {
        return Finished {
            code,
            standard_output: text.as_bytes().to_vec(),
            standard_error: Vec::new(),
        };
    }

    /// What:
    ///  A command that explained itself on standard error and ended with `code`,
    ///  and printed nothing on standard output.
    /// Why:
    ///   A refusal explains on standard error and leaves standard output empty,
    ///  which is what a script that reads only standard output expects.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static explaining(code: number, text: string): Finished
    /// ```
    pub(crate) fn explaining(
        code: i32,
        text: &str,
    ) -> Finished {
        return Finished {
            code,
            standard_output: Vec::new(),
            standard_error: text.as_bytes().to_vec(),
        };
    }

    /// What:
    ///  A command whose progress went to the terminal as it ran and ended with `code`,
    ///  so both streams it hands back are empty.
    /// Why:
    ///   A migration or a conversion says its lines while it works,
    ///  and the report a person reads is what the top level writes once it is over.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static quietly(code: number): Finished
    /// ```
    pub(crate) fn quietly(code: i32) -> Finished {
        return Finished {
            code,
            standard_output: Vec::new(),
            standard_error: Vec::new(),
        };
    }

    /// What:
    ///  A command that hands back both streams as bytes,
    ///  which is the doctor's report whenever any of it names a pathname.
    /// Why:
    ///   The doctor lists hooks on standard output and explains what it found on standard error,
    ///  and a report of either stream is bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static reporting(code: number, standardOutput: Uint8Array, standardError: Uint8Array): Finished
    /// ```
    pub(crate) fn reporting(
        code: i32,
        standard_output: Vec<u8>,
        standard_error: Vec<u8>,
    ) -> Finished {
        return Finished {
            code,
            standard_output,
            standard_error,
        };
    }
}

/// What:
///  How one forwarded run ended.
/// Why:
///   Only a run that failed before or after Git needs its own text;
/// otherwise the status is Git's,
/// and a Git that was ended by a signal is this process's to end by (`Killed`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForwardedRun = { exitCode: number } | { signal: number } | { stderr: string; exitCode: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForwardedRun {
    /// Git ran (and the copy,
    /// when one applied,
    /// finished);
    /// this is the exit status.
    Ran(i32),
    /// Git was ended by this signal,
    /// so this process ends by it too;
    /// a wrapper cannot always die of the same signal,
    /// but [`crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::end_as_git_ended`] does where it can.
    Killed(i32),
    /// The run could not start or settle;
    /// the standard error text and exit status.
    Failed {
        /// Text for standard error.
        stderr: String,
        /// Exit status.
        code: i32,
    },
}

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
    /// What stood outside the worktree where this command writes,
    ///  recorded before Git runs so the notice after it names only what Git overwrote.
    pub outside_watch: Option<
        crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_outside_overwritten::OutsideOverwrittenWatch,
    >,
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
