//! What:
//!  The values an isolated merge passes between its steps:
//! the input,
//! the outcome,
//! the way a step gives up,
//! the settings read from Git,
//! the plan,
//! and the constants of the run.
//! Why:
//!  `merge_isolation.rs` runs the merge and stays under the file-size limit;
//! its steps and these values are shared by several files,
//! so the values live in a file that imports none of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type IsolatedMerge = { kind: "forward" } | { kind: "done"; code: number; stdout: string; stderr: string };
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The resolved command.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::ResolvedCommand;
/// The transaction Git context a correction staging runs in.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The merge another command left open in this checkout.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
/// The person's own work in the paths the merge changes.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture;
/// The command-line reading.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::MergeShape;
/// The repository shape.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// Owned operating-system text.
use std::ffi::OsString;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::Path;

/// Module tag for diagnostics.
pub const TAG: &str = "isolatedMerge";

/// Files and directories of the Git directory that show another operation is in progress;
/// native Git reports those itself,
/// so the command is forwarded.
pub const IN_PROGRESS_MARKERS: &[&str] = &[
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "rebase-merge",
    "rebase-apply",
    "sequencer",
];

/// What:
///  Writes each correction's bytes and index entry into the private index at the given path.
/// Why:
///  The merge tree rewrite stages corrections without importing the commit command's own folder,
///  so the caller that already uses that folder hands the staging in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriteTheCorrections = (context: GitContext, cwd: Path, index: Path, corrections: Array<[Uint8Array, number, Uint8Array, Uint8Array]>) => void;
/// ```
pub(crate) type WriteTheCorrections<'a> = &'a dyn Fn(
    &GitContext,
    &Path,
    &Path,
    &[(Vec<u8>, u32, Vec<u8>, Vec<u8>)],
) -> Result<(), String>;

/// Everything one isolated merge reads from its invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IsolatedMergeInput = { realGit; overlay; identity; command; environment };
/// ```
pub struct IsolatedMergeInput<'a> {
    /// Real Git executable.
    pub real_git: &'a Path,
    /// Variables added to every Git child.
    pub overlay: &'a [(OsString, OsString)],
    /// The repository shape of the invocation.
    pub identity: &'a WorktreeIdentity,
    /// The merge command after alias resolution.
    pub command: &'a ResolvedCommand,
    /// The environment the invocation inherited.
    pub environment: &'a [(OsString, OsString)],
    /// The private-index writer the version-rise stage hands its corrections to.
    pub(crate) write_corrections: WriteTheCorrections<'a>,
    /// An earlier held commit of this branch whose lock still stands,
    /// when one does.
    pub(crate) held_ahead:
        Option<&'a crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held>,
}

/// How an isolated merge attempt ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IsolatedMerge = { kind: 'forward'; notice?: string } | { kind: 'finished'; code: number; stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IsolatedMerge {
    /// The merge stopped on its conflict in the worktree,
    /// as Git leaves one,
    /// and the run goes on as after Git's own stop.
    Stopped {
        /// Git's status.
        code: i32,
        /// Git's standard output.
        stdout: String,
        /// Git's standard error.
        stderr: String,
        /// Whether the word pass runs on the stopped merge.
        second_pass: bool,
    },
    /// The command is not for the wrapper to complete:
    /// native Git runs it unchanged,
    /// after the notice if any.
    Forward {
        /// A line for standard error before Git runs.
        notice: Option<String>,
    },
    /// The wrapper completed or refused the merge.
    Finished {
        /// Exit status.
        code: i32,
        /// Text for standard output.
        stdout: String,
        /// Text for standard error.
        stderr: String,
    },
}

/// Why the attempt stopped before it finished.
pub enum Bail {
    /// Forward to native Git.
    Forward(Option<String>),
    /// Done,
    /// with this result.
    Done(IsolatedMerge),
    /// The checkout is as it was before the round and the merge is computed again,
    /// for this reason (the branch moved,
    /// or another program took the index lock in the instant before Git did).
    Again(String),
    /// The merge conflicts and is parked on a side ref:
    /// the conflicted tree,
    /// the paths still in conflict,
    /// and the lines about the parts the word pass settled.
    Conflict(String, Vec<Vec<u8>>, Vec<String>),
    /// A conflict in a linked worktree with files staged that the merge does not write:
    /// the round makes Git's stopped merge itself;
    /// the value says whether the word pass is to run on it.
    StopAsGitDoes(bool),
}

/// How many times one merge is computed again on a branch that moved underneath it before the wrapper stops.
/// Each round is a whole merge on the newest head;
/// a branch that moves faster than that for this many rounds in a row is not a race but a loop,
/// and the merge is refused with the cause named,
/// changing nothing.
pub const MAX_ROUNDS: usize = 20;

/// What:
///  The status a merge ends with when the branch moved while it was prepared and no command can land it as it was made.
/// Why:
///   Nothing of the merge is in the checkout and no record will finish it,
///  so a caller that read 0 would name a merge that never happened (issue 6473);
///  a branch that moves again later is the same ending as a branch that moved in every round of `MAX_ROUNDS`,
///  which already refuses with 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BRANCH_MOVED_EXIT_CODE = 2;
/// ```
pub const BRANCH_MOVED_EXIT_CODE: i32 = 2;

/// A failed query is a reason to forward,
/// with the cause in the diagnostic log.
impl From<String> for Bail {
    fn from(reason: String) -> Self {
        debug(TAG, format!("forwarding to native Git: {reason}").as_str());
        return Bail::Forward(None);
    }
}

/// The merge-related settings the isolated path honors or defers on.
#[derive(Debug, Default)]
pub struct MergeConfig {
    /// `merge.ff`:
    /// `Some(false)` is `--no-ff`;
    /// `Some(true)` allows;
    /// absent is unset.
    pub fast_forward: Option<bool>,
    /// `merge.ff=only`.
    pub fast_forward_only: bool,
    /// `merge.stat`:
    /// false hides the diffstat.
    pub stat: bool,
    /// `commit.gpgSign`.
    pub sign_commits: bool,
    /// Any setting that changes the merge in a way this path does not reproduce.
    pub deferred: bool,
}

/// One path kept whole because its bytes are an earlier commit's content the merge would have marked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptStalePath = { path: Uint8Array; shortCommit: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeptStalePath {
    /// Repository-relative path bytes.
    pub path: Vec<u8>,
    /// The earlier commit's short name.
    pub short_commit: String,
}

/// What the apply step needs to know about the merge it applies.
pub struct Plan<'a> {
    /// The command line.
    pub shape: &'a MergeShape,
    /// The settings read for the merge.
    pub config: &'a MergeConfig,
    /// The worktree's Git directory.
    pub git_dir: &'a Path,
    /// The worktree top level.
    pub root: &'a Path,
    /// The commit the branch holds before the merge.
    pub old_oid: &'a str,
    /// The merge commit.
    pub new_oid: &'a str,
    /// The person's own work in the paths the merge changes,
    /// kept outside the checkout before the first of them is written,
    /// or nothing when those paths held none of it.
    pub carried: Option<&'a Capture>,
    /// The merge another command left open in this checkout,
    /// when its wait ended with that merge still open:
    /// this merge's result is finished beside the checkout and saved on a side ref where a save comes,
    /// so this command applies nothing and a later command applies the saved merge.
    /// Crate-visible because that merge's own record is not part of this library's published surface.
    pub(crate) an_open_merge: Option<&'a AnOpenMerge>,
    /// Paths kept whole because carrying them would write conflict markers.
    pub kept_stale_paths: &'a [KeptStalePath],
    /// An earlier held commit of this branch whose lock still stood when the merge settled the held commits.
    pub(crate) held_ahead:
        Option<&'a crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held>,
}

/// The text a finding or failure puts on standard error,
/// as a finished merge.
pub fn refused(
    code: i32,
    stderr: String,
) -> Bail {
    return Bail::Done(IsolatedMerge::Finished {
        code,
        stdout: String::new(),
        stderr,
    });
}
