//! What:
//!  The copy's contract with whoever settles a forwarded invocation:
//!  the facts a settlement is handed,
//!  the steps it asks its Git runner for,
//!  the settlement it answers with,
//!  and the summary line and exit status a person reads from it.
//! Why:
//!  The integrator builds the invocation and supplies the runner,
//!  so both sides need these names without needing the code that acts on them.
//!  Git's status is the answer unless the copy failed:
//!  a copy-only failure is 2,
//!  and a Git that ended by a signal without a status is 1.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface GitRunner { run(step: GitStep): GitStatus }
//! type Settlement = { git: GitStatus; copyFailure?: WorktreeCopyError };
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::ChildStarted;
/// How a Git step this program started ended,
/// which the status below is made from.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::ChildOutcome;
#[cfg(target_os = "linux")]
#[cfg(target_os = "linux")]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How a real Git run ended.
/// Why:
///   Its numeric status is the exit status the wrapper keeps;
/// a signal has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForwardedGitExecution = { failure?: SubprocessError };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GitStatus {
    /// The exit code,
    /// absent when Git ended by a signal.
    pub code: Option<i32>,
}

impl GitStatus {
    /// Whether Git exited with status zero.
    pub fn succeeded(&self) -> bool {
        return self.code == Some(0);
    }

    /// What:
    ///  The status a Git step's ending gives:
    ///  a code when Git exited,
    ///  and no code when a signal ended it.
    ///       `Option<i32>` is the sibling of a plain `i32`,
    ///  which states that a signal has no code at all.
    /// Why:
    ///   A caller compares statuses,
    ///  so a code the wrapper invented for a death by a signal would read as an ordinary run of Git;
    ///  one place makes a status out of an ending,
    ///  so every caller of a runner reads the same conversion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const statusOf = (ending: ChildOutcome): GitStatus => ('exited' in ending ? { code: ending.exited } : { code: null });
    /// ```
    pub(crate) fn of_an_ending(ending: ChildOutcome) -> GitStatus {
        // What: `match` picks the variant of the ending and binds the number it carries.
        // Why:  The exit code is Git's own answer, and a signal leaves the status without one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'exited' in ending ? { code: ending.exited } : { code: null };
        // ```
        match ending {
            // What: `Some(code)` is the present variant of `Option`, carrying the exit code.
            // Why:  Git called `exit` with this code, so the status states it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { code: ending.exited };
            // ```
            ChildOutcome::Exited(code) => {
                return GitStatus {
                    code: Some(code),
                };
            }
            // What: `None` is the absent variant of `Option`, which states that there is no code at all.
            // Why:  A signal ended Git, and a code invented here would hide that from the reader of the status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { code: null };
            // ```
            ChildOutcome::Signaled(_signal) => {
                return GitStatus {
                    code: None,
                };
            }
        }
    }
}

/// What:
///  Everything the lifecycle needs to decide how one invocation is settled.
/// Why:
///   The decisions that depend on argv and global options are made by their owners and passed in as facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runGitWithWorktreeCopy({ args, gitPath, identity, command, environment })
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Invocation {
    /// The effective repository identity captured before real Git.
    pub identity: WorktreeIdentity,
    /// The working directory the repository queries run in.
    pub effective_cwd: PathBuf,
    /// Whether the command creates a worktree after alias resolution.
    pub creates: bool,
    /// The destination the creating command's line names,
    /// in the form Git records it;
    /// absent when the line has a form that is not read,
    /// in which case no copy is made and the command says so.
    pub destination: Option<PathBuf>,
    /// Whether `--no-worktree-copy` appeared in flag position.
    pub opted_out: bool,
    /// Whether real Git only prints help or its version.
    pub short_circuit: bool,
    /// The real Git executable and the variables every Git child receives.
    pub context: GitContext,
    /// The destination of a `git worktree add` in a form the cheap-worktree ladder serves,
    /// when it is one.
    pub add_plan: Option<AddPlan>,
    /// Whether the person asked the add for `--quiet`,
    /// whether or not the ladder serves its form;
    /// an add the ladder does not serve still prints no line a quiet add would suppress.
    pub quiet: bool,
    /// The person's `--quiet` and `--no-checkout`,
    /// read from the arguments,
    /// which decide what the package-manager repair of a new worktree may print and whether it runs.
    #[cfg(target_os = "linux")]
    pub repair: RepairSwitch,
}

/// What:
///  The result of one settled invocation:
/// Git's status and the copy failure,
/// if any.
/// Why:
///   Both facts decide the exit status,
/// so they travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a resolved run, or a ForwardedGitWorktreeCopyError carrying both facts
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Settlement {
    /// How real Git ended.
    pub git: GitStatus,
    /// The ignored-state copy failure,
    /// when copying failed.
    pub copy_failure: Option<WorktreeCopyError>,
}

/// What:
///  Which Git run the settlement asks its runner to start.
/// Why:
///   The person's command is one run;
/// the cheap-worktree ladder adds `--no-checkout` to it and starts the commands that complete the worktree itself,
/// each with the caller's streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitStep = { kind: 'person' } | { kind: 'without-checkout'; insertAt: number } | { kind: 'other'; args: string[]; env: [string, string][] };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GitStep<'a> {
    /// The person's arguments,
    /// unchanged.
    Person,
    /// The person's arguments with `--no-checkout` inserted at this index.
    WithoutCheckout(usize),
    /// Another Git command with these arguments and these variables added.
    Other {
        /// The arguments,
        /// global options and subcommand included.
        arguments: &'a [std::ffi::OsString],
        /// The variables added to the run's environment.
        environment: &'a [(std::ffi::OsString, std::ffi::OsString)],
    },
}

/// What:
///  Runs one real Git step.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The ladder calls it once per Git step;
/// the state a step needs (the invocation,
/// the real Git,
/// the overlay,
/// the parallel-checkout decision) is a small struct that implements this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GitRunner { run(step: GitStep): GitStatus } // throws WorktreeCopyError
/// ```
pub trait GitRunner {
    /// Run `step` and report how Git ended,
    /// naming the process number of the Git it started to `child_started` as soon as it has one,
    /// so the add's record can say which Git may still be at work if this command is killed.
    fn run(
        &mut self,
        step: &GitStep<'_>,
        child_started: &mut dyn ChildStarted,
    ) -> Result<GitStatus, WorktreeCopyError>;
}

/// What:
///  The one summary line of a new worktree whose ignored files arrived with a btrfs snapshot of its source.
///  `&Path` is a borrowed path (its sibling `PathBuf` owns one),
///  and `String` an owned text (its sibling `&str` borrows one).
/// Why:
///   No copy runs for such a worktree,
///  and without a line of its own the add says nothing about ignored files.
///  It names no count:
///  the snapshot takes the whole source at once and reads no list of the ignored entries,
///  and reading one for the line would slow every such add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotSummaryLine(source: string): string;
/// ```
pub(crate) fn snapshot_summary_line(source: &Path) -> String {
    // What: the path as text in double quotes, as the line of a copy spells it.
    // Why:  one spelling of a path in both lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sourceText = JSON.stringify(source);
    // ```
    let source_text: String = quote(source.to_string_lossy().as_ref());
    return format!(
        "monochromatic-git-policy-cli: copied the ignored files of {source_text} into 1 new worktree with a snapshot of it.\n"
    );
}

/// What:
///  The one summary line a successful copy writes.
/// Why:
///   Users and agents read the count,
/// the source,
/// and the destination count from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renderSummary({ copiedEntries, destinationCount, sourceRoot })
/// ```
pub fn summary_line(
    copied: usize,
    destinations: usize,
    source: Option<&Path>,
) -> String {
    let source_text: String = match source {
        None => String::from("bare repository with an empty source set"),
        Some(path) => quote(path.to_string_lossy().as_ref()),
    };
    let worktree_noun: &str = if destinations == 1 {
        "worktree"
    } else {
        "worktrees"
    };
    let entry_noun: &str = if copied == 1 { "entry" } else { "entries" };
    return format!(
        "monochromatic-git-policy-cli: copied {copied} ignored filesystem {entry_noun} from {source_text} into {destinations} new {worktree_noun}.\n"
    );
}

/// What:
///  The exit status of a settled invocation.
/// Why:
///   A copy-only failure is 2;
/// Git's own status is kept when Git failed;
/// a signal without a status is 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // copy failure 2, Git status kept, signal 1
/// ```
pub fn exit_code(settlement: &Settlement) -> i32 {
    let git_code: i32 = settlement.git.code.unwrap_or(1);
    // `match` on whether Git and the copy each succeeded.
    match (
        settlement.git.succeeded(),
        settlement.copy_failure.is_some(),
    ) {
        (true, false) => return 0,
        (false, false) => return git_code,
        (true, true) => return 2,
        (false, true) => return git_code,
    }
}

/// Lifecycle controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_lifecycle_tests.rs"]
mod tests;
