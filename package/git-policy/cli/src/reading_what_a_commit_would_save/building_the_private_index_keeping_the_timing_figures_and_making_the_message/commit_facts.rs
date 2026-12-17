//! What:
//!  The repository facts of a commit transaction:
//!  every rule fact is read from the real repository,
//! and the candidate files are read from the private index
//!  and the shadow object store against the recorded base.
//! Why:
//!  The incumbent's rules (`commit-only`,
//! `commit-index`,
//! `commit-sequencer`) ask real Git about the real index and the real sequencer state,
//! while the content policies read the private commit index that the transaction corrects.
//!  Pointing every fact at the private index would answer the rules about a state the user never staged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = { ...realRepositoryFacts, ...createPrivateIndexFacts({ indexPath, paths, baseRevision, objectDirectory }) };
//! ```

/// Errors of the candidate layer.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateError;
/// The prediction entry point and the request kinds.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::ObjectId;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::{
    CandidateRequest,
    PreparedCandidates,
    prepare_candidates,
};
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::StagedSelection;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::DirtyScope;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm;
/// Which index marks one form writes over.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::MarksTheFormWritesOver;
/// The discarding-command forms.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_the_index_the_same_as_head::IndexVsHead;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_a_merge_or_rebase_in_progress::SequencerState;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// What one abort form would discard besides the operation's own state.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::AbortDiscard;
/// Rule facts.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// The shapes the hidden-work questions answer with.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{
    SubmoduleWork,
    WorkNoStatusNames,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// The two child variables that select a private index and its object store.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_facts_private_entries::private_entries;

/// The one question both providers below answer by handing it to the facts they wrap.
#[rustfmt::skip]
macro_rules! delegate_outside_entries { (inner) => { fn outside_entries_a_form_would_write_over(&mut self, command: GuardedCommand, region: &[OsString]) -> Result<Vec<crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry>, String> { return self.inner.outside_entries_a_form_would_write_over(command, region); } }; (deref) => { fn outside_entries_a_form_would_write_over(&mut self, command: GuardedCommand, region: &[OsString]) -> Result<Vec<crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry>, String> { return (**self).outside_entries_a_form_would_write_over(command, region); } }; }

/// What:
///  Rule facts from the wrapped real repository and candidate reads from a private index.
/// Why:
///   The private index changes from one replay to the next,
/// so the facts keep it as a replaceable value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitFacts = { rules: RepositoryFacts; privateIndex: { indexPath: string; objectDirectory: string } };
/// ```
pub struct PrivateIndexFacts<F: RepositoryFacts> {
    /// The facts every rule reads.
    inner: F,
    /// `GIT_INDEX_FILE` and `GIT_OBJECT_DIRECTORY` of the candidate reads.
    private: Vec<(OsString, OsString)>,
    /// The bytes this command already holds,
    ///  by the object name they hash to,
    ///  which a commit that read its named worktree files in process answers with.
    known: Vec<(ObjectId, Rc<[u8]>)>,
}

impl<F: RepositoryFacts> PrivateIndexFacts<F> {
    /// What:
    ///  Wrap rule facts with the private index and the object store the candidates are read from.
    /// Why:
    ///   The candidate prediction copies the named index,
    /// so reading never changes the transaction's index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// createPrivateIndexFacts({ indexPath, objectDirectory });
    /// ```
    pub fn new(
        inner: F,
        index: &Path,
        object_directory: &Path,
    ) -> Self {
        return PrivateIndexFacts::new_remembering(inner, index, object_directory, Vec::new());
    }

    /// What:
    ///  The same facts,
    ///  with the bytes this command already holds for the candidates it staged in process.
    /// Why:
    ///   A commit that reads its named worktree files before anything is staged has each candidate's bytes and object
    ///  name in hand,
    ///  and the policies must judge those bytes rather than start Git for each one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// createPrivateIndexFacts({ indexPath, objectDirectory, known });
    /// ```
    pub(crate) fn new_remembering(
        inner: F,
        index: &Path,
        object_directory: &Path,
        known: Vec<(ObjectId, Rc<[u8]>)>,
    ) -> Self {
        return PrivateIndexFacts {
            inner,
            private: private_entries(index, object_directory),
            known,
        };
    }

    /// What:
    ///  Read the candidates from another private index from now on.
    /// Why:
    ///   A replay validates its own merged tree in `replay-<n>/commit.index`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// facts = createPrivateIndexFacts({ indexPath: replayIndexPath, objectDirectory });
    /// ```
    pub fn use_index(
        &mut self,
        index: &Path,
        object_directory: &Path,
    ) {
        self.private = private_entries(index, object_directory);
    }
}

impl<F: RepositoryFacts> RepositoryFacts for PrivateIndexFacts<F> {
    fn location(&mut self) -> Result<RepositoryLocation, String> {
        return self.inner.location();
    }

    fn index_vs_head(&mut self) -> Result<IndexVsHead, String> {
        return self.inner.index_vs_head();
    }

    fn head_reference(&mut self) -> Result<Option<String>, String> {
        return self.inner.head_reference();
    }

    fn staged_selection(
        &mut self,
        pathspecs: Vec<OsString>,
    ) -> Result<StagedSelection, String> {
        return self.inner.staged_selection(pathspecs);
    }

    fn worktree_dirty(
        &mut self,
        scope: DirtyScope,
    ) -> Result<bool, String> {
        return self.inner.worktree_dirty(scope);
    }

    fn ignored_files_the_tree_tracks(
        &mut self,
        revision: Option<&OsStr>,
        form: TreeWordForm,
    ) -> Result<Vec<String>, String> {
        return self.inner.ignored_files_the_tree_tracks(revision, form);
    }

    fn untracked_files_the_tree_tracks(
        &mut self,
        revision: &OsStr,
    ) -> Result<Vec<String>, String> {
        return self.inner.untracked_files_the_tree_tracks(revision);
    }

    fn untracked_files_the_tree_writes(
        &mut self,
        revision: Option<&OsStr>,
        form: TreeWordForm,
    ) -> Result<Vec<String>, String> {
        return self.inner.untracked_files_the_tree_writes(revision, form);
    }

    fn entries_those_forms_write_over(
        &mut self,
        command: GuardedCommand,
        region: &[OsString],
    ) -> Result<Vec<String>, String> {
        return self.inner.entries_those_forms_write_over(command, region);
    }

    delegate_outside_entries!(inner);

    fn index_work_no_status_names(
        &mut self,
        marks: MarksTheFormWritesOver,
    ) -> Result<WorkNoStatusNames, String> {
        return self.inner.index_work_no_status_names(marks);
    }

    fn submodules_holding_changes(
        &mut self,
        recorded: &[String],
    ) -> Result<Vec<SubmoduleWork>, String> {
        return self.inner.submodules_holding_changes(recorded);
    }

    fn submodule_recursion_is_on(&mut self) -> Result<bool, String> {
        return self.inner.submodule_recursion_is_on();
    }

    fn clean_deleted_paths(
        &mut self,
        arguments: Vec<OsString>,
    ) -> Result<Vec<Vec<u8>>, String> {
        return self.inner.clean_deleted_paths(arguments);
    }

    fn repository_holds_a_stash(&mut self) -> Result<bool, String> {
        return self.inner.repository_holds_a_stash();
    }

    fn sequencer_state(&mut self) -> Result<SequencerState, String> {
        return self.inner.sequencer_state();
    }

    fn abort_discard(
        &mut self,
        command: GuardedCommand,
    ) -> Result<AbortDiscard, String> {
        return self.inner.abort_discard(command);
    }

    fn remote_guess_creates_branch(
        &mut self,
        target: &OsStr,
    ) -> Result<bool, String> {
        return self.inner.remote_guess_creates_branch(target);
    }

    fn no_branch_or_tag_reaches_commit(
        &mut self,
        revision: &OsStr,
    ) -> Result<bool, String> {
        return self.inner.no_branch_or_tag_reaches_commit(revision);
    }

    fn main_worktree_root(&mut self) -> Result<PathBuf, String> {
        return self.inner.main_worktree_root();
    }

    fn candidates(
        &mut self,
        request: &CandidateRequest,
    ) -> Result<PreparedCandidates, CandidateError> {
        let context: GitContext = self.inner.transaction_context();
        let mut overlay: Vec<(OsString, OsString)> = context.overlay.clone();
        overlay.extend(self.private.iter().cloned());
        let mut prepared: PreparedCandidates = prepare_candidates(
            context.real_git.as_path(),
            context.global_prefix.as_slice(),
            overlay.as_slice(),
            request,
        )?;
        // What: the bytes this command read from the named worktree files answer for their object names.
        // Why:  the entry written in process names an object that is not in the store until a start writes it,
        //  and the policies must not start Git to read bytes this process already holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [object, bytes] of this.known) prepared.store.remember(object, bytes);
        // ```
        for (object, bytes) in &self.known {
            prepared.store.remember(object.clone(), Rc::clone(bytes));
        }
        return Ok(prepared);
    }

    fn asked_location(&self) -> Option<Result<RepositoryLocation, String>> {
        return self.inner.asked_location();
    }

    fn transaction_context(&self) -> GitContext {
        return self.inner.transaction_context();
    }
}

/// A borrowed provider answers like the provider it borrows.
impl<F: RepositoryFacts> RepositoryFacts for &mut F {
    fn location(&mut self) -> Result<RepositoryLocation, String> {
        return (**self).location();
    }

    fn index_vs_head(&mut self) -> Result<IndexVsHead, String> {
        return (**self).index_vs_head();
    }

    fn head_reference(&mut self) -> Result<Option<String>, String> {
        return (**self).head_reference();
    }

    fn staged_selection(
        &mut self,
        pathspecs: Vec<OsString>,
    ) -> Result<StagedSelection, String> {
        return (**self).staged_selection(pathspecs);
    }

    fn worktree_dirty(
        &mut self,
        scope: DirtyScope,
    ) -> Result<bool, String> {
        return (**self).worktree_dirty(scope);
    }

    fn ignored_files_the_tree_tracks(
        &mut self,
        revision: Option<&OsStr>,
        form: TreeWordForm,
    ) -> Result<Vec<String>, String> {
        return (**self).ignored_files_the_tree_tracks(revision, form);
    }

    fn untracked_files_the_tree_tracks(
        &mut self,
        revision: &OsStr,
    ) -> Result<Vec<String>, String> {
        return (**self).untracked_files_the_tree_tracks(revision);
    }

    fn untracked_files_the_tree_writes(
        &mut self,
        revision: Option<&OsStr>,
        form: TreeWordForm,
    ) -> Result<Vec<String>, String> {
        return (**self).untracked_files_the_tree_writes(revision, form);
    }

    fn entries_those_forms_write_over(
        &mut self,
        command: GuardedCommand,
        region: &[OsString],
    ) -> Result<Vec<String>, String> {
        return (**self).entries_those_forms_write_over(command, region);
    }

    delegate_outside_entries!(deref);

    fn index_work_no_status_names(
        &mut self,
        marks: MarksTheFormWritesOver,
    ) -> Result<WorkNoStatusNames, String> {
        return (**self).index_work_no_status_names(marks);
    }

    fn submodules_holding_changes(
        &mut self,
        recorded: &[String],
    ) -> Result<Vec<SubmoduleWork>, String> {
        return (**self).submodules_holding_changes(recorded);
    }

    fn submodule_recursion_is_on(&mut self) -> Result<bool, String> {
        return (**self).submodule_recursion_is_on();
    }

    fn clean_deleted_paths(
        &mut self,
        arguments: Vec<OsString>,
    ) -> Result<Vec<Vec<u8>>, String> {
        return (**self).clean_deleted_paths(arguments);
    }

    fn repository_holds_a_stash(&mut self) -> Result<bool, String> {
        return (**self).repository_holds_a_stash();
    }

    fn sequencer_state(&mut self) -> Result<SequencerState, String> {
        return (**self).sequencer_state();
    }

    fn abort_discard(
        &mut self,
        command: GuardedCommand,
    ) -> Result<AbortDiscard, String> {
        return (**self).abort_discard(command);
    }

    fn remote_guess_creates_branch(
        &mut self,
        target: &OsStr,
    ) -> Result<bool, String> {
        return (**self).remote_guess_creates_branch(target);
    }

    fn no_branch_or_tag_reaches_commit(
        &mut self,
        revision: &OsStr,
    ) -> Result<bool, String> {
        return (**self).no_branch_or_tag_reaches_commit(revision);
    }

    fn main_worktree_root(&mut self) -> Result<PathBuf, String> {
        return (**self).main_worktree_root();
    }

    fn candidates(
        &mut self,
        request: &CandidateRequest,
    ) -> Result<PreparedCandidates, CandidateError> {
        return (**self).candidates(request);
    }

    fn asked_location(&self) -> Option<Result<RepositoryLocation, String>> {
        return (**self).asked_location();
    }

    fn known_common_dir(&mut self) -> Option<PathBuf> {
        return (**self).known_common_dir();
    }

    fn known_git_dir(&mut self) -> Option<PathBuf> {
        return (**self).known_git_dir();
    }

    fn transaction_context(&self) -> GitContext {
        return (**self).transaction_context();
    }
}

/// Controls for this module stay out of the release executable.
#[cfg(test)]
#[path = "commit_facts_tests.rs"]
mod tests;
