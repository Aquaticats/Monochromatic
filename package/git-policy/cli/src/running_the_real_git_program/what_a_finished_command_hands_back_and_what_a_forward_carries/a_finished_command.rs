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
/// A filesystem metadata record of one entry.
use std::fs::Metadata;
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
    pub(crate) outside_watch: Option<
        Vec<StandingOutsideEntry>,
    >,
}

/// What kind of entry stood at the path.
/// An `enum` is a closed set of named alternatives.
/// Why:
///  A file Git writes over with a directory,
/// and a link it replaces with a file,
///  are both overwritten even when the path exists afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryKind = 'directory' | 'file' | 'link' | 'other';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EntryKind {
    /// A directory.
    Directory,
    /// A regular file.
    File,
    /// A symbolic link.
    Link,
    /// Anything else.
    Other,
}

/// The identity of one entry standing at a path,
///  from `symlink_metadata` with a link read as itself.
/// Why:
///  A file Git overwrote changes inode,
///  size,
///  kind or time;
///  a file Git left alone keeps all of them,
///  so comparing the record before and after the run names only what Git replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryIdentity = { kind: EntryKind; device: number; inode: number; size: number; modified: [number, number] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct EntryIdentity {
    /// What kind of entry stood there.
    pub(crate) kind: EntryKind,
    /// The device number,
    /// or zero where the platform has none.
    pub(crate) device: u64,
    /// The inode number,
    /// or zero where the platform has none.
    pub(crate) inode: u64,
    /// The size in bytes.
    pub(crate) size: u64,
    /// Seconds since the Unix epoch of the last change to the entry.
    pub(crate) modified_seconds: u64,
    /// Nanoseconds of that time.
    pub(crate) modified_nanoseconds: u32,
}

/// The identity an operating system gives one entry's metadata.
/// `&Metadata` borrows the metadata a `symlink_metadata` call answered.
/// Why:
///  The comparison of the entry before and after Git needs one record built the same way both times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryIdentityOf(metadata): EntryIdentity;
/// ```
pub(crate) fn entry_identity_of(metadata: &Metadata) -> EntryIdentity {
    let kind: EntryKind = if metadata.file_type().is_dir() {
        EntryKind::Directory
    } else if metadata.file_type().is_file() {
        EntryKind::File
    } else if metadata.file_type().is_symlink() {
        EntryKind::Link
    } else {
        EntryKind::Other
    };
    let (device, inode): (u64, u64) = platform_inode(metadata);
    let modified: std::time::Duration = match metadata.modified().ok().and_then(duration_since_epoch) {
        Some(duration) => duration,
        None => std::time::Duration::default(),
    };
    return EntryIdentity {
        kind,
        device,
        inode,
        size: metadata.len(),
        modified_seconds: modified.as_secs(),
        modified_nanoseconds: modified.subsec_nanos(),
    };
}

/// The time a metadata record reports since the Unix epoch,
/// or nothing where it cannot be read.
fn duration_since_epoch(time: std::time::SystemTime) -> Option<std::time::Duration> {
    return time.duration_since(std::time::UNIX_EPOCH).ok();
}

/// The device and inode numbers on a Unix platform,
/// and zeros elsewhere.
/// Why:
///  The crate is built for Linux only,
///  and the portable call keeps the library compiling where `MetadataExt` is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inode = (metadata) => [metadata.dev, metadata.ino]; // [0, 0] elsewhere
/// ```
#[cfg(unix)]
fn platform_inode(metadata: &Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt as _;
    return (metadata.dev(), metadata.ino());
}

/// The device and inode numbers on a platform without them,
/// which are zeros.
#[cfg(not(unix))]
fn platform_inode(_metadata: &Metadata) -> (u64, u64) {
    return (0, 0);
}

impl EntryIdentity {
    /// Whether two records describe the same entry.
    pub(crate) fn same(&self, other: &EntryIdentity) -> bool {
        return self == other;
    }
}

/// One entry that stood outside the worktree before Git ran,
///  with the path as the notice names it and the identity it had.
/// Why:
///  The notice names it where it lies,
///  and the record tells an entry Git overwrote from one it left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandingOutsideEntry = { shown: string; path: PathBuf; identity: EntryIdentity };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StandingOutsideEntry {
    /// The path as the person reads it in the notice.
    pub(crate) shown: String,
    /// The path looked at before and after the run.
    pub(crate) path: PathBuf,
    /// The identity the entry had before the run.
    pub(crate) identity: EntryIdentity,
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
