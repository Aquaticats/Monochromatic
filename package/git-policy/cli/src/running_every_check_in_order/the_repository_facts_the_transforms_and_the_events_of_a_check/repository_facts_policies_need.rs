//! What:
//!  The repository facts policies and fixed transforms need,
//!  behind one small interface,
//!  with the provider that asks real Git.
//! Why:
//!  The rule cores decide from arguments alone and name the fact they still need.
//!      This module fetches those facts lazily and at most once:
//!  an invocation whose rules need nothing starts no Git process,
//!  and several rules that need the repository's location share one query.
//!  Tests drive the rules with a scripted provider.
//!  The provider that asks real Git holds its own values and one query in `repository_facts_git_provider.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const facts = createGitFacts({ gitPath, globalPrefix }); await facts.location();
//! ```

use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateError;
/// Candidate preparation on a private index.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::{
    CandidateRequest,
    PreparedCandidates,
    prepare_candidates,
};
use crate::running_the_real_git_program::what_clean_deletes_and_which_config_file_is_read_or_written::command_clean::clean_deleted_paths_from_answer;
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::StagedSelection;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_branch_worktree_only::{
    a_stranded_commit_was_found,
    remote_guess_creates_branch,
    remote_guess_query_arguments,
    stranded_commit_query_arguments,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_repository_stash::{
    stash_from_output,
    stash_query_arguments,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::{
    DirtyScope,
    dirty_from_output,
    dirty_query_arguments,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_the_index_the_same_as_head::{
    IndexVsHead,
    index_query_arguments,
    index_state_from_exit,
};
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_a_merge_or_rebase_in_progress::{
    SequencerFacts,
    SequencerState,
    sequencer_head_paths,
    sequencer_query_arguments,
    sequencer_state,
    sequencer_state_when_query_fails,
};
/// What:
///  `use` brings names from sibling files into this file;
///  `super::` means "the parent module",
///  where every sibling file of this crate is declared.
/// Why:
///   Each fact has a pure core that builds its query and reads its answer;
///  this module only runs the query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { indexQueryArguments, indexStateFromExit } from './rule_commit_index.ts';
/// ```
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::settle_kept_names;
use crate::rules_about_what_a_command_may_do::turning_a_read_layout_into_the_shapes_callers_hold::repo_read_adapter::{
    location_of,
    sequencer_of,
};
/// The one query for the main checkout,
///  which a linked-worktree refusal names.
use crate::running_the_real_git_program::asking_git_which_worktree_is_the_main_checkout::repo_read_main_worktree::{
    main_worktree_from_answer,
    main_worktree_query_arguments,
};
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// The reading of a dry run written with one force,
///  which names the nested repositories that force keeps.
/// The answer one `git add` selection question gives.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::error_as_message;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::{
    RepositoryLocation,
    location_query_arguments,
    parse_location_output,
};
use crate::running_the_real_git_program::deciding_without_git_whether_a_marker_name_may_exist::sequencer_marker::head_file_exists;
/// What one abort form would discard,
/// and the forms that ask.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::AbortDiscard;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// The captured-query runner and its byte helpers.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// The transaction Git context.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The common directory of a location's identity.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    common_directory,
    git_directory,
};
/// What:
///  `OsStr`/`OsString` are borrowed/owned operating-system text of raw bytes.
///  Sibling the reader might expect:
///  `&str`/`String`,
///  which must be valid UTF-8.
/// Why:
///   Global options and branch names are passed to Git unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw bytes.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `impl RepositoryFacts for GitFacts` provides the interface's methods for the real-Git provider.
/// Why:
///   Each method is one query whose arguments and reading belong to a pure core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GitFacts implements RepositoryFacts { /* ... */ }
/// ```
impl RepositoryFacts for GitFacts {
    fn location(&mut self) -> Result<RepositoryLocation, String> {
        // `if let Some(known) = &self.location` borrows the remembered answer when present.
        if let Some(known) = &self.location {
            // `.clone()` copies the remembered answer for the caller.
            return known.clone();
        }
        // A plain layout is read from the file system; only a layout the reader declines costs a Git process.
        let read: Option<RepositoryLocation> = self.layout().map(location_of);
        if let Some(found) = read {
            self.location = Some(Ok(found.clone()));
            return Ok(found);
        }
        let arguments: Vec<OsString> = location_query_arguments(self.global_prefix.as_slice());
        let answer: Result<RepositoryLocation, String> =
            match self.query(arguments, "the repository location") {
                // An unreadable answer becomes the message the caller reports.
                Ok(output) => parse_location_output(output.success, output.stdout.as_slice())
                    .map_err(error_as_message),
                Err(message) => Err(message),
            };
        // `Some(x)` is the "present" case of `Option`.
        // Git answered because the layout reader declined: the same settling as for a layout read from disk.
        if let Ok(found) = &answer
            && let Some(git_dir) = git_directory(&found.identity)
        {
            settle_kept_names(
                git_dir,
                common_directory(&found.identity).unwrap_or(git_dir),
            );
        }
        self.location = Some(answer.clone());
        return answer;
    }

    fn head_reference(&mut self) -> Result<Option<String>, String> {
        let mut arguments: Vec<OsString> = self.global_prefix.clone();
        arguments.push(OsString::from("symbolic-ref"));
        arguments.push(OsString::from("--quiet"));
        arguments.push(OsString::from("HEAD"));
        let output: MetadataOutput = self.query(arguments, "the checked-out branch")?;
        if !output.success {
            return Ok(None);
        }
        let text: String = String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_owned();
        if text.is_empty() {
            return Ok(None);
        }
        return Ok(Some(text));
    }

    fn index_vs_head(&mut self) -> Result<IndexVsHead, String> {
        let arguments: Vec<OsString> = index_query_arguments(self.global_prefix.as_slice());
        // A trailing `?` returns the failure to our caller, or unwraps the output.
        let output: MetadataOutput = self.query(arguments, "the index state")?;
        return Ok(index_state_from_exit(output.code));
    }

    fn staged_selection(
        &mut self,
        pathspecs: Vec<OsString>,
    ) -> Result<StagedSelection, String> {
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_staged_selection::staged_selection(
            self, pathspecs,
        );
    }

    fn worktree_dirty(
        &mut self,
        scope: DirtyScope,
    ) -> Result<bool, String> {
        let arguments: Vec<OsString> = dirty_query_arguments(self.global_prefix.as_slice(), scope);
        let output: MetadataOutput = self.query(arguments, "the worktree status")?;
        return dirty_from_output(&output);
    }

    fn repository_holds_a_stash(&mut self) -> Result<bool, String> {
        let arguments: Vec<OsString> = stash_query_arguments(self.global_prefix.as_slice());
        let output: MetadataOutput = self.query(arguments, "the repository stash")?;
        return stash_from_output(&output);
    }

    fn clean_deleted_paths(
        &mut self,
        arguments: Vec<OsString>,
    ) -> Result<Vec<Vec<u8>>, String> {
        let output: MetadataOutput = self.query(arguments, "what the clean would delete")?;
        return clean_deleted_paths_from_answer(&output);
    }

    fn ignored_files_the_tree_tracks(
        &mut self,
        revision: Option<&OsStr>,
        form: crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm,
        written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String> {
        // The query and its reading live beside this provider, as the `git add` fact's do.
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_ignored_files::ignored_files_the_tree_tracks(
            self, revision, form, written_paths,
        );
    }

    fn untracked_files_the_tree_tracks(
        &mut self,
        revision: &OsStr,
        written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String> {
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_untracked_files::untracked_files_the_tree_tracks(
            self, revision, written_paths,
        );
    }

    fn untracked_files_the_tree_writes(
        &mut self,
        revision: Option<&OsStr>,
        form: crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm,
    ) -> Result<Vec<String>, String> {
        // The query and its reading live beside this provider, as the ignored files' do.
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_entries_in_the_way::untracked_files_the_tree_writes(
            self, revision, form,
        );
    }

    fn entries_those_forms_write_over(
        &mut self,
        command: GuardedCommand,
        region: &[OsString],
    ) -> Result<Vec<String>, String> {
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_entries_in_the_way::entries_those_forms_write_over(
            self, command, region,
        );
    }

    fn outside_entries_a_form_would_write_over(
        &mut self,
        command: GuardedCommand,
        region: &[OsString],
    ) -> Result<
        Vec<crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry>,
        String,
    >{
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_entries_in_the_way::outside_entries_a_form_would_write_over(
            self, command, region,
        );
    }

    fn index_work_no_status_names(
        &mut self,
        marks: crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::MarksTheFormWritesOver,
    ) -> Result<crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::WorkNoStatusNames, String>{
        // The reading lives beside this provider, as the entries-in-the-way question does.
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_the_marks_the_index_hides::index_work_no_status_names(
            self, marks,
        );
    }

    fn submodules_holding_changes(
        &mut self,
        recorded: &[String],
    ) -> Result<Vec<crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::SubmoduleWork>, String>{
        // The reading sits beside this provider for the same reason, and it asks each submodule in its own repository.
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_submodules_with_changes::submodules_holding_changes(
            self, recorded,
        );
    }

    fn submodule_recursion_is_on(&mut self) -> Result<bool, String> {
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_submodules_with_changes::submodule_recursion_is_on(self);
    }

    fn sequencer_state(&mut self) -> Result<SequencerState, String> {
        if let Some(state) = self.layout().and_then(sequencer_of) {
            return Ok(state);
        }
        let arguments: Vec<OsString> = sequencer_query_arguments(self.global_prefix.as_slice());
        let output: MetadataOutput = self.query(arguments, "the Git directory")?;
        if !output.success {
            return Ok(sequencer_state_when_query_fails());
        }
        let paths: Vec<Vec<u8>> = match sequencer_head_paths(output.stdout.as_slice()) {
            Ok(found) => found,
            Err(error) => return Err(error.to_string()),
        };
        return Ok(sequencer_state(SequencerFacts {
            merge_head: head_file_exists(paths[0].as_slice()),
            cherry_pick_head: head_file_exists(paths[1].as_slice()),
            revert_head: head_file_exists(paths[2].as_slice()),
        }));
    }

    fn main_worktree_root(&mut self) -> Result<PathBuf, String> {
        // `--porcelain -z` prints the main worktree's path on the first line, whatever its bytes are.
        let arguments: Vec<OsString> = main_worktree_query_arguments(self.global_prefix.as_slice());
        let output: MetadataOutput = self.query(arguments, "the worktrees of the repository")?;
        return main_worktree_from_answer(&output);
    }

    fn abort_discard(
        &mut self,
        command: GuardedCommand,
    ) -> Result<AbortDiscard, String> {
        return crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_abort_discard::abort_discard(self, command);
    }

    fn remote_guess_creates_branch(
        &mut self,
        target: &OsStr,
    ) -> Result<bool, String> {
        let arguments: Vec<OsString> =
            remote_guess_query_arguments(self.global_prefix.as_slice(), target);
        let output: MetadataOutput = self.query(arguments, "branch names")?;
        if !output.success {
            return Ok(false);
        }
        // `.as_encoded_bytes()` lends the raw bytes of the branch name.
        return Ok(remote_guess_creates_branch(
            output.stdout.as_slice(),
            target.as_encoded_bytes(),
        ));
    }

    fn no_branch_or_tag_reaches_commit(
        &mut self,
        revision: &OsStr,
    ) -> Result<bool, String> {
        let arguments: Vec<OsString> =
            stranded_commit_query_arguments(self.global_prefix.as_slice(), revision);
        let output: MetadataOutput = self.query(arguments, "a commit no branch or tag reaches")?;
        if !output.success {
            // A revision Git cannot resolve reaches no commit, so the branch creation stays refused.
            return Ok(false);
        }
        return Ok(a_stranded_commit_was_found(output.stdout.as_slice()));
    }

    /// Prepare the candidates with this provider's Git,
    ///  prefix and environment.
    fn candidates(
        &mut self,
        request: &CandidateRequest,
    ) -> Result<PreparedCandidates, CandidateError> {
        // The same Git, prefix and environment as every other question, so the prediction
        // looks at the repository the command will change.
        return prepare_candidates(
            self.real_git.as_path(),
            self.global_prefix.as_slice(),
            self.overlay.as_slice(),
            request,
        );
    }

    /// What:
    ///  The location when it was already asked for,
    ///  without asking.
    fn asked_location(&self) -> Option<Result<RepositoryLocation, String>> {
        return self.location.clone();
    }

    fn known_common_dir(&mut self) -> Option<PathBuf> {
        if let Some(Ok(found)) = &self.location {
            return common_directory(&found.identity).map(Path::to_path_buf);
        }
        // A plain layout is read from the file system; a layout the reader declines is not worth a Git process here.
        let found = self.layout()?;
        return Some(found.common_dir.clone());
    }

    fn known_git_dir(&mut self) -> Option<PathBuf> {
        if let Some(Ok(found)) = &self.location {
            return git_directory(&found.identity).map(Path::to_path_buf);
        }
        let found = self.layout()?;
        return Some(found.git_dir.clone());
    }

    fn transaction_context(&self) -> GitContext {
        return GitContext {
            real_git: self.real_git.clone(),
            overlay: self.overlay.clone(),
            global_prefix: self.global_prefix.clone(),
            // The repository is known once its location was asked; a context made before that has none.
            common_dir: match &self.location {
                Some(Ok(found)) => common_directory(&found.identity).map(Path::to_path_buf),
                Some(Err(_)) | None => None,
            },
            step_record: CurrentStepRecord::nothing(),
        };
    }
}

/// Query-count and disposable-repository controls stay out of the release executable.
#[cfg(test)]
#[path = "repository_facts_policies_need_tests.rs"]
mod tests;
