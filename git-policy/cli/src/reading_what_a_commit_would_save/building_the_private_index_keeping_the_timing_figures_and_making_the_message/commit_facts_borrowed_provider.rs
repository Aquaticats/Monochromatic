//! What:
//!  A borrowed repository-facts provider that answers like the provider it borrows.
//! Why:
//!  The commit preparation and its controls pass `&mut` to the facts,
//!  so the trait implementation for the borrow forwards each question to the provider behind it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A proxy object delegating every method to the wrapped facts.
//! ```

/// Import the candidate-layer error type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateError;
/// Import the candidate prediction types.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::{
    CandidateRequest,
    PreparedCandidates,
};
/// Import the staged selection record.
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::StagedSelection;
/// Import the scope of a dirty-worktree question.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::DirtyScope;
/// Import how one form resolves the revision word it carries.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm;
/// Import the index marks one form writes over.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::MarksTheFormWritesOver;
/// Import the discarding-command forms.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
/// Import the comparison of the index with HEAD.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_the_index_the_same_as_head::IndexVsHead;
/// Import the merge or rebase progress record.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_a_merge_or_rebase_in_progress::SequencerState;
/// Import the repository location record.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// Import what one abort form would discard besides the operation's own state.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::AbortDiscard;
/// Import the rule facts interface this implementation forwards.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Import the shapes the hidden-work questions answer with.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{
    SubmoduleWork,
    WorkNoStatusNames,
};
/// Import the Git context of a transaction.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import borrowed and owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};
/// Import owned filesystem paths.
use std::path::PathBuf;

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
        written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String> {
        return (**self).ignored_files_the_tree_tracks(revision, form, written_paths);
    }

    fn untracked_files_the_tree_tracks(
        &mut self,
        revision: &OsStr,
        written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String> {
        return (**self).untracked_files_the_tree_tracks(revision, written_paths);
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

    fn outside_entries_a_form_would_write_over(
        &mut self,
        command: GuardedCommand,
        region: &[OsString],
    ) -> Result<Vec<crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry>, String>{
        return (**self).outside_entries_a_form_would_write_over(command, region);
    }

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

    fn work_beside_the_recorded_result(
        &mut self
    ) -> Result<Option<(Vec<Vec<u8>>, Vec<Vec<u8>>)>, String> {
        return (**self).work_beside_the_recorded_result();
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
