//! What:
//!  The scripted provider's answers to the facts interface,
//!  one method per question,
//!  beside the record they answer from.
//! Why:
//!  The provider's file was over the linter's line limit once the two hidden-work questions joined it
//!  (`rust/max-lines`,
//!  326 code lines against 300),
//!  and an `impl` found in a sibling needs no import at its callers,
//!  so the split moves the answers and changes no caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class ScriptedFacts implements RepositoryFacts { /* ... */ }
//! ```

/// The preparation a scripted repository runs,
///  and the cause it may fail with.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::{
    CandidateError,
    CandidateFailure,
};
/// Real preparation,
///  for scripted facts given a repository,
///  and the request and answer its shapes are named by.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::{
    CandidateRequest,
    PreparedCandidates,
    prepare_candidates,
};
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::StagedSelection;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::DirtyScope;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::MarksTheFormWritesOver;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_the_index_the_same_as_head::IndexVsHead;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_a_merge_or_rebase_in_progress::SequencerState;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// The record these answers read.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::ScriptedFacts;
/// The facts interface and the shapes it answers with.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::AbortDiscard;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{
    SubmoduleWork,
    WorkNoStatusNames,
};
/// The image's real Git,
///  which prepares candidates for scripted facts.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Branch names and global options are operating-system text.
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

impl RepositoryFacts for ScriptedFacts {
    fn location(&mut self) -> Result<RepositoryLocation, String> {
        // The real provider remembers the location, so a repeated question starts no
        // process; the script logs the question once for the same reason.
        let name: String = String::from("location");
        if !self.asked.contains(&name) {
            self.asked.push(name);
        }
        return self.location.clone();
    }

    fn index_vs_head(&mut self) -> Result<IndexVsHead, String> {
        self.asked.push(String::from("index"));
        return self.index.clone();
    }

    fn head_reference(&mut self) -> Result<Option<String>, String> {
        self.asked.push(String::from("head-reference"));
        return self.head_reference.clone();
    }

    fn worktree_dirty(
        &mut self,
        scope: DirtyScope,
    ) -> Result<bool, String> {
        self.asked.push(format!("dirty:{scope:?}"));
        return self.dirty.clone();
    }

    fn staged_selection(
        &mut self,
        pathspecs: Vec<OsString>,
    ) -> Result<StagedSelection, String> {
        self.asked.push(format!(
            "selection:{}",
            pathspecs.join(OsStr::new(" ")).to_string_lossy()
        ));
        return self.selection.clone();
    }

    /// What:
    ///  Answer the dry runs of one clean apart by what each query carries:
    ///  a query with `-e`/`--exclude`,
    /// and the typed clean of a second force,
    /// name `clean_deletes`;
    ///  the same clean written with one force and without them names `clean_deletes_without_exclusions`.
    /// Why:
    ///   Only a path the typed dry run names and the other does not is one the patterns alone call ignored,
    ///  and that path is what the policy still refuses;
    ///  a clean with a second force is the typed clean whether or not it carries a pattern.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cleanDeletedPaths(arguments) {
    ///   const patterns = arguments.some((one) => one.startsWith('-e') || one.startsWith('--exclude'));
    ///   const forces = arguments.filter((one) => one === '-f' || one === '--force').length;
    ///   return patterns || forces > 1 ? this.cleanDeletes : this.cleanDeletesWithoutExclusions;
    /// }
    /// ```
    fn clean_deleted_paths(
        &mut self,
        arguments: Vec<OsString>,
    ) -> Result<Vec<Vec<u8>>, String> {
        self.asked.push(format!(
            "clean-would-delete:{}",
            arguments.join(OsStr::new(" ")).to_string_lossy()
        ));
        let mut patterns: bool = false;
        let mut forces: usize = 0;
        for argument in &arguments {
            let bytes: &[u8] = argument.as_encoded_bytes();
            patterns |= bytes.starts_with(b"-e") || bytes.starts_with(b"--exclude");
            if bytes == b"-f" || bytes == b"--force" {
                forces += 1;
            }
        }
        if patterns || forces > 1 {
            return self.clean_deletes.clone();
        }
        return self.clean_deletes_without_exclusions.clone();
    }

    fn ignored_files_the_tree_tracks(
        &mut self,
        revision: Option<&OsStr>,
        _form: TreeWordForm,
        _written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String> {
        self.asked.push(format!(
            "ignored-and-tracked:{}",
            revision.unwrap_or(OsStr::new("HEAD")).to_string_lossy()
        ));
        return self.ignored_and_tracked.clone();
    }

    fn untracked_files_the_tree_tracks(
        &mut self,
        revision: &OsStr,
        _written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String> {
        self.asked.push(format!(
            "untracked-and-tracked:{}",
            revision.to_string_lossy()
        ));
        return self.untracked_and_tracked.clone();
    }

    fn untracked_files_the_tree_writes(
        &mut self,
        revision: Option<&OsStr>,
        _form: TreeWordForm,
    ) -> Result<Vec<String>, String> {
        self.asked.push(format!(
            "untracked-at-the-tree:{}",
            revision.unwrap_or(OsStr::new("HEAD")).to_string_lossy()
        ));
        return self.untracked_at_the_tree.clone();
    }

    fn entries_those_forms_write_over(
        &mut self,
        command: GuardedCommand,
        region: &[OsString],
    ) -> Result<Vec<String>, String> {
        self.asked.push(format!(
            "entries-in-the-way:{command:?}:{}",
            region.join(OsStr::new(" ")).to_string_lossy()
        ));
        return self.entries_in_the_way.clone();
    }

    fn outside_entries_a_form_would_write_over(
        &mut self,
        command: GuardedCommand,
        region: &[OsString],
    ) -> Result<
        Vec<crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry>,
        String,
    >{
        self.asked.push(format!(
            "outside-entries-in-the-way:{command:?}:{}",
            region.join(OsStr::new(" ")).to_string_lossy()
        ));
        return self.outside_entries_in_the_way.clone();
    }

    fn index_work_no_status_names(
        &mut self,
        _marks: MarksTheFormWritesOver,
    ) -> Result<WorkNoStatusNames, String> {
        self.asked.push(String::from("no-status-names"));
        return self.no_status_names.clone();
    }

    fn submodules_holding_changes(
        &mut self,
        recorded: &[String],
    ) -> Result<Vec<SubmoduleWork>, String> {
        self.asked
            .push(format!("submodule-work:{}", recorded.join(" ")));
        return self.submodule_work.clone();
    }

    fn submodule_recursion_is_on(&mut self) -> Result<bool, String> {
        self.asked.push(String::from("submodule-recursion"));
        return self.submodule_recursion.clone();
    }

    fn repository_holds_a_stash(&mut self) -> Result<bool, String> {
        self.asked.push(String::from("stash"));
        return self.stash.clone();
    }

    fn sequencer_state(&mut self) -> Result<SequencerState, String> {
        self.asked.push(String::from("sequencer"));
        return self.sequencer.clone();
    }

    fn abort_discard(
        &mut self,
        command: GuardedCommand,
    ) -> Result<AbortDiscard, String> {
        self.asked.push(format!("abort-discard:{command:?}"));
        return self.abort_discard.clone();
    }

    fn work_beside_the_recorded_result(
        &mut self
    ) -> Result<Option<(Vec<Vec<u8>>, Vec<Vec<u8>>)>, String> {
        self.asked.push(String::from("recorded-result-work"));
        return Ok(None);
    }

    fn remote_guess_creates_branch(
        &mut self,
        target: &OsStr,
    ) -> Result<bool, String> {
        self.asked
            .push(format!("remote-guess:{}", target.to_string_lossy()));
        return self.remote_guess.clone();
    }

    fn no_branch_or_tag_reaches_commit(
        &mut self,
        revision: &OsStr,
    ) -> Result<bool, String> {
        self.asked.push(format!(
            "no-reaching-branch-or-tag:{}",
            revision.to_string_lossy()
        ));
        return self.no_reaching_branch_or_tag.clone();
    }

    fn main_worktree_root(&mut self) -> Result<PathBuf, String> {
        self.asked.push(String::from("main-worktree"));
        return self.main_worktree.clone();
    }

    /// Log the question,
    ///  then prepare with real Git in the scripted repository,
    ///  or fail.
    /// Answer with the scripted Git directory,
    ///  so a fix's journals land where a sweep looks for them.
    fn known_git_dir(&mut self) -> Option<PathBuf> {
        return self.git_dir.clone();
    }

    fn candidates(
        &mut self,
        request: &CandidateRequest,
    ) -> Result<PreparedCandidates, CandidateError> {
        self.asked.push(String::from("candidates"));
        // `match` on the scripted repository: real Git prepares there, or nothing can be prepared.
        match &self.candidates_repository {
            Some(directory) => {
                return prepare_candidates(
                    Path::new(REAL_GIT),
                    &[OsString::from("-C"), directory.as_os_str().to_os_string()],
                    &[],
                    request,
                );
            }
            None => {
                return Err(CandidateError::new(
                    CandidateFailure::GitNotStarted,
                    "the scripted facts prepare no candidates",
                ));
            }
        }
    }

    fn asked_location(&self) -> Option<Result<RepositoryLocation, String>> {
        if self.asked.contains(&String::from("location")) {
            return Some(self.location.clone());
        }
        return None;
    }

    fn transaction_context(&self) -> GitContext {
        return GitContext {
            real_git: PathBuf::from(REAL_GIT),
            overlay: Vec::new(),
            global_prefix: Vec::new(),
            common_dir: None,
            step_record: CurrentStepRecord::nothing(),
        };
    }
}
