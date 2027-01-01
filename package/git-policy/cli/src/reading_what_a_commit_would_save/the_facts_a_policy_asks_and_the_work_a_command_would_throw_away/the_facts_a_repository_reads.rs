//! What:
//!  The facts a policy may ask a repository read for,
//!  and the two shapes the question about an abort form answers in.
//! Why:
//!  A policy names the interface and never the provider behind it,
//!  and the readings that answer one question of it name the same interface,
//!  so the interface lives in a file of its own that both use:
//!  in the file that defined it,
//!  the readings and the interface used each other,
//!  and a folder's files may not use each other in a loop (`AGENTS.md` rule `LYF`).
//!  The answer to the abort question is here for the same reason:
//!  the interface's own signature names it,
//!  so an interface file that reached back into the reading for it would close the loop again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface RepositoryFacts { location(): Promise<RepositoryLocation>; /* ... */ }
//! type AbortDiscard = { kind: 'nothing-waiting' } | { kind: 'waiting'; /* ... */ };
//! ```

/// Import the cause a candidate preparation may fail with.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateError;
/// Import what a content policy reads and the candidates prepared for it.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::{
    CandidateRequest,
    PreparedCandidates,
};
/// Import the operation an abort form ends and how it ends it.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_abort_operation::{
    AbortOperation,
    OperationEnd,
};
/// Import what one `git add` selects.
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::StagedSelection;
/// Import the scope of uncommitted state a question asks about.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::DirtyScope;
/// Import how one form resolves the revision word it carries.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm;
/// Import which index marks one form writes over.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::MarksTheFormWritesOver;
/// Import one entry that stood outside the worktree at a written place.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry;
/// Import the command a rule guards before it runs.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
/// Import whether the index differs from `HEAD`.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_the_index_the_same_as_head::IndexVsHead;
/// Import the state of a merge,
///  a cherry-pick or a revert that waits for its concluding commit.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_a_merge_or_rebase_in_progress::SequencerState;
/// Import the location a policy asks for once.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// Import the transaction Git context the interface hands to recovery work.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import how a location's identity names its common and its own Git directory.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    common_directory,
    git_directory,
};
/// Import the borrowed and owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};
/// Import the owned filesystem path a question answers with.
use std::path::PathBuf;

/// What:
///  The facts a rule may ask for.
///  A `trait` is a named set of methods a type promises to provide,
///  like a TS `interface`;
///  `&mut self` lends the provider for writing,
///       because it remembers answers.
///  `Result<T, String>` is "a value,
///  or a message saying why Git could not be asked or understood".
/// Why:
///   Two providers exist:
///  real Git for the executable,
///  a script for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RepositoryFacts { location(): Promise<RepositoryLocation>; indexVsHead(): Promise<IndexVsHead>; /* ... */ }
/// ```
pub trait RepositoryFacts {
    /// Repository identity,
    ///  worktree top level and the path below it;
    ///  asked once.
    fn location(&mut self) -> Result<RepositoryLocation, String>;
    /// The full reference name `HEAD` points at,
    ///  such as `refs/heads/main`,
    ///  or nothing when `HEAD` is detached or unreadable.
    fn head_reference(&mut self) -> Result<Option<String>, String>;
    /// Whether the index differs from `HEAD`.
    fn index_vs_head(&mut self) -> Result<IndexVsHead, String>;
    /// How many paths the given positional pathspecs select,
    ///  and how many the whole worktree and the directory the command runs in give,
    ///  for the `git add` these pathspecs belong to.
    /// Asked only when a pathspec is no ordinary named path.
    fn staged_selection(
        &mut self,
        pathspecs: Vec<OsString>,
    ) -> Result<StagedSelection, String>;
    /// Whether the worktree holds uncommitted state of the given scope.
    fn worktree_dirty(
        &mut self,
        scope: DirtyScope,
    ) -> Result<bool, String>;
    /// The worktree's ignored files whose paths the given revision's tree also tracks,
    /// asked for a forced checkout,
    ///  a forced switch and a hard reset.
    /// A revision Git cannot resolve falls back to `HEAD`,
    /// because every form that names no tree writes `HEAD`'s content there;
    /// an unreadable `HEAD` is a failure,
    ///  never an empty answer.
    fn ignored_files_the_tree_tracks(
        &mut self,
        revision: Option<&OsStr>,
        form: TreeWordForm,
        written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String>;
    /// The worktree's untracked files whose paths the given revision's tree also tracks,
    /// asked before an abort restores that tree.
    /// A reset refuses an untracked file at one of those paths and loses nothing,
    ///  so the command does not run and no copy is owed.
    fn untracked_files_the_tree_tracks(
        &mut self,
        revision: &OsStr,
        written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String>;
    /// The worktree's untracked files at the paths a revision's tree writes,
    ///  asked before a forced form replaces them.
    /// A revision Git cannot resolve falls back to `HEAD`,
    /// because every form that names no tree writes `HEAD`'s content there;
    /// an unreadable `HEAD` is a failure,
    ///  never an empty answer.
    fn untracked_files_the_tree_writes(
        &mut self,
        revision: Option<&OsStr>,
        form: TreeWordForm,
    ) -> Result<Vec<String>, String>;
    /// The entries a forced `git mv` or `git checkout-index` would write over,
    ///  untracked and ignored ones alike,
    ///  which are the paths those forms write and the directories on the way to them.
    /// A `checkout-index --stdin` names its paths on a stream the guard never reads,
    ///  which is a failure and never an empty answer.
    fn entries_those_forms_write_over(
        &mut self,
        command: GuardedCommand,
        region: &[OsString],
    ) -> Result<Vec<String>, String>;
    /// The entries standing outside the worktree at the places a `git checkout-index` or `git read-tree` writes,
    ///  each with its identity before Git runs.
    /// A look that fails is a failure,
    /// and the command still runs with one line saying the wrapper could not tell;
    ///  it is never an empty answer that would read as "nothing stood there".
    fn outside_entries_a_form_would_write_over(
        &mut self,
        command: GuardedCommand,
        region: &[OsString],
    ) -> Result<Vec<StandingOutsideEntry>, String>;
    /// The work this worktree holds that no `git status` names:
    ///  the tracked entries an index mark hides a change behind,
    ///  and the paths this repository records as submodules.
    /// Asked before a form writes worktree files over such an entry,
    ///  and before a recursive form writes each submodule's worktree.
    /// One listing of the index answers both,
    ///  so the question costs one Git start.
    fn index_work_no_status_names(
        &mut self,
        marks: MarksTheFormWritesOver,
    ) -> Result<WorkNoStatusNames, String>;
    /// Which of the submodules `recorded` names hold tracked changes in their own worktree,
    ///  each with the paths its own status lists.
    /// Untracked and ignored files inside a submodule are left where they are by a recursive form,
    ///  so they are not part of the answer,
    ///  and a submodule that is not checked out holds no worktree to write.
    fn submodules_holding_changes(
        &mut self,
        recorded: &[String],
    ) -> Result<Vec<SubmoduleWork>, String>;
    /// Whether this repository's own configuration turns the recursion into submodules on,
    ///  as `submodule.recurse` does,
    ///  for a form whose region never spelled `--recurse-submodules`.
    fn submodule_recursion_is_on(&mut self) -> Result<bool, String>;
    /// Whether the repository holds a stash entry.
    /// Asked for `git stash drop` and `git stash clear`,
    /// which delete entries of the one stash every worktree shares.
    fn repository_holds_a_stash(&mut self) -> Result<bool, String>;
    /// The paths the given `git clean --dry-run` argument list would delete,
    /// each as Git printed it,
    /// asked for a clean
    ///  that carries its own `-e`/`--exclude` patterns.
    fn clean_deleted_paths(
        &mut self,
        arguments: Vec<OsString>,
    ) -> Result<Vec<Vec<u8>>, String>;
    /// Whether a merge,
    ///  cherry-pick or revert awaits its concluding commit.
    fn sequencer_state(&mut self) -> Result<SequencerState, String>;
    /// The directory of the main checkout,
    ///  the worktree that owns the configuration file every worktree of the repository shares.
    /// Asked by a refusal in a linked worktree,
    ///  which must name where the setting belongs.
    fn main_worktree_root(&mut self) -> Result<PathBuf, String>;

    /// What the abort form `command` would discard besides the state of the operation it undoes,
    /// and whether that operation waits at all.
    /// Asked before an abort form runs,
    /// so the person's own work is saved first and the operation's own state is let go.
    fn abort_discard(
        &mut self,
        command: GuardedCommand,
    ) -> Result<AbortDiscard, String>;
    /// The worktree and index paths that differ from the result Git recorded for the stopped conflict
    ///  (`AUTO_MERGE`),
    ///  with a recorded `rerere` postimage counted as Git's own work,
    ///  or nothing when Git recorded no result.
    /// Asked by the abort carve-out and by the conflict-side guard.
    fn work_beside_the_recorded_result(
        &mut self
    ) -> Result<Option<(Vec<Vec<u8>>, Vec<Vec<u8>>)>, String>;
    /// Whether `git switch <target>` or `git checkout <target>` would create a local
    /// branch from the one remote branch of that name.
    fn remote_guess_creates_branch(
        &mut self,
        target: &OsStr,
    ) -> Result<bool, String>;
    /// Whether the commit `revision` names is reached by no branch or tag.
    /// Asked when `git branch <name> <start-point>` names a commit and starts no work in a checkout.
    /// An unresolvable revision and a query Git refuses answer false,
    ///  so the branch creation is refused as it was before.
    fn no_branch_or_tag_reaches_commit(
        &mut self,
        revision: &OsStr,
    ) -> Result<bool, String>;
    /// The candidates a content policy reads for this request,
    ///  prepared on a private index;
    ///  a failure carries the candidate layer's cause.
    fn candidates(
        &mut self,
        request: &CandidateRequest,
    ) -> Result<PreparedCandidates, CandidateError>;
    /// The location when it was already asked for,
    ///  without asking.
    fn asked_location(&self) -> Option<Result<RepositoryLocation, String>>;
    /// The repository's common Git directory when it is known without starting Git:
    /// from the location already asked,
    ///  or from the file system.
    /// A provider that has neither answers nothing.
    fn known_common_dir(&mut self) -> Option<PathBuf> {
        let asked: Option<Result<RepositoryLocation, String>> = self.asked_location();
        if let Some(Ok(found)) = asked
            && let Some(directory) = common_directory(&found.identity)
        {
            return Some(directory.to_path_buf());
        }
        return None;
    }
    /// The invocation's own Git directory (the worktree's,
    /// which holds its work records and notices) when it is known without starting Git:
    /// from the location already asked,
    /// or from the file system.
    /// A provider that has neither answers nothing.
    fn known_git_dir(&mut self) -> Option<PathBuf> {
        let asked: Option<Result<RepositoryLocation, String>> = self.asked_location();
        if let Some(Ok(found)) = asked
            && let Some(directory) = git_directory(&found.identity)
        {
            return Some(directory.to_path_buf());
        }
        return None;
    }
    /// Real Git,
    ///  the child environment and the invocation's global options,
    ///  for transaction
    /// and recovery work.
    fn transaction_context(&self) -> GitContext;
}

/// What:
///  The tracked entries a `git status` cannot see a change in,
///  because the index marks them.
///  A `struct` is a record with named fields.
/// Why:
///   `git status` does not compare the worktree copy of an entry the index marks assume-unchanged or skip-worktree,
///  so the guard compares the bytes itself;
///  the two marks are written by different forms,
///  so each owns a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HiddenChanges = { assumeUnchanged: string[]; skipWorktree: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HiddenChanges {
    /// The paths whose entry is marked assume-unchanged and whose worktree bytes the entry's object does not match.
    pub(crate) assume_unchanged: Vec<String>,
    /// The paths whose entry is marked skip-worktree and whose worktree bytes the entry's object does not match.
    pub(crate) skip_worktree: Vec<String>,
}

/// What:
///  The two things one listing of the index answers:
///  the tracked entries an index mark hides a change behind,
///  and the paths the repository records as submodules.
///  A `struct` is a record with named fields.
/// Why:
///  A `git ls-files --stage -v -z` answer holds both,
///  so one question and one Git start serve both the entry a form writes over and the submodule it moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkNoStatusNames = { hidden: HiddenChanges; submodules: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkNoStatusNames {
    /// The tracked entries an index mark hides a change behind,
    ///  whose worktree bytes the entry's own object does not match.
    pub(crate) hidden: HiddenChanges,
    /// The paths this repository records as submodules,
    ///  from the top of the worktree.
    pub(crate) submodules: Vec<String>,
}

/// What:
///  One submodule whose own worktree holds tracked changes,
///  and the paths its own `git status` lists for them.
/// Why:
///   The refusal names the submodule and the work inside it,
///  and both come from that submodule's own repository,
///  never from the outer status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SubmoduleWork = { path: string; changes: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubmoduleWork {
    /// The submodule's path,
    /// from the top of the worktree the command runs in.
    pub(crate) path: String,
    /// The tracked paths the submodule's own status lists as changed or deleted.
    pub(crate) changes: Vec<String>,
}

/// What:
///  What an abort form would discard,
///  from the shape of the repository alone.
/// Why:
///   The guard needs three different answers from this:
///  no state of this operation is there (Git refuses the command itself),
///  the operation this command ends waits and these paths hold the person's work,
///  or the commit whose tree the abort writes back is recorded somewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AbortDiscard = { kind: 'nothing-waiting' } | { kind: 'waiting'; inProgress: AbortOperation; restored: string; worktree: string[]; staged: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AbortDiscard {
    /// The state this command's own operation writes is absent,
    ///  so Git refuses the command and discards nothing.
    NothingWaiting,
    /// The command's operation waits,
    ///  and these paths hold the work its command would discard besides its own.
    Waiting {
        /// Which operation this command ends.
        in_progress: AbortOperation,
        /// Whether the command ends the operation or goes on with the next commit or patch.
        ends: OperationEnd,
        /// The revision whose tree the abort writes back into the worktree,
        ///  as Git's own implementation of this abort finds it:
        ///  a name Git resolves,
        ///  or the commit read from the record Git wrote.
        restored: OsString,
        /// What the two listings below compare each side with:
        ///  the result Git recorded for a merge,
        ///  or the state the operation started from.
        baseline: DiscardBaseline,
        /// The repository-relative paths where the worktree differs from that baseline,
        ///  in a settled order and each once.
        worktree: Vec<Vec<u8>>,
        /// The listed paths whose index holds a whole entry (stage 0),
        ///  in a settled order and each once:
        ///  that is content the command's reset drops from the index itself.
        ///  A path whose index entry was erased is not among them and is no reason to refuse,
        ///  because the tree the reset writes back holds that path and its content:
        ///  an abort undoes the deletion and loses nothing of the person's.
        staged: Vec<Vec<u8>>,
        /// The paths the operation is still stopped at,
        ///  named by the worktree listing,
        ///  when Git recorded no result for the conflict.
        ///  Nothing tells the conflict text Git wrote there from a resolution the person wrote over it,
        ///  so each of them is kept as the person's and named as one the wrapper cannot judge.
        conflicted: Vec<Vec<u8>>,
        /// The staged paths a waiting merge did not change.
        apart_from_the_merge: ApartFromTheMerge,
        /// The paths a merge abort can write back from its restored tree,
        ///  or nothing for an operation whose whole restored tree is asked about:
        ///  the paths the worktree and index differ in and the paths the merge changed.
        ///  The ignored- and untracked-file questions ask only these,
        ///  so an ignored folder no tree names is never opened.
        written_paths: Option<Vec<Vec<u8>>>,
    },
}

/// What:
///  Staged work at paths a waiting merge did not change,
///  whenever it was staged.
/// Why:
///   A commit of such a path keeps what is staged only while the file in the folder holds the same content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ApartFromTheMerge = { asStaged: string[]; editedSince: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ApartFromTheMerge {
    /// The folder holds what is staged.
    pub as_staged: Vec<Vec<u8>>,
    /// The folder holds something else.
    pub edited_since: Vec<Vec<u8>>,
}

/// What:
///  What the two listings of a waiting command compare the worktree and the index with.
/// Why:
///   Git records the result it computed for the conflict it stopped at (`AUTO_MERGE`),
///  for a merge and for the rebase,
///  pick and `am` that use the same merge machinery (measured with Git 2.56.0),
///  so a path that still holds that result was never touched by the person.
///  A path whose worktree file still holds the recorded result and whose index entry differs
///  is content that stands only in the index.
///  Where Git recorded no result (an older Git,
/// a state it does not write for),
///  the listings compare each side with the other,
///  and a staged path's content is in the worktree as well.
///  A refusal that named the wrong one would tell the person the wrong place to look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DiscardBaseline = 'recorded-result' | 'operation-start';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiscardBaseline {
    /// `AUTO_MERGE` holds the result Git computed for the conflict it stopped at,
    ///  and both listings are read against it.
    RecordedResult,
    /// No such result is recorded:
    ///  the worktree is read against the index,
    ///  and the index against `HEAD`.
    OperationStart,
}
