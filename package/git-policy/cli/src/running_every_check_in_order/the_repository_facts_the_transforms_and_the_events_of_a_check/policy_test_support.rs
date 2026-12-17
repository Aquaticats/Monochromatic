//! What:
//!  A scripted provider of repository facts for unit tests of checks,
//!  transforms and lifecycles.
//! Why:
//!  Those modules decide from facts;
//!  a script supplies each fact directly and logs
//!      which ones were asked for,
//!  so a test can prove a command asked for nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const facts = scriptedFacts(); facts.location = mainWorktree('/r', 'sub/');
//! ```

use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::StagedSelection;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_the_index_the_same_as_head::IndexVsHead;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_a_merge_or_rebase_in_progress::SequencerState;
/// The configuration one policy's severity is replaced in.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::PolicyConfig;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    PolicyId,
    Severity,
};
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::AbortDiscard;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// The shapes the answers of the hidden work take.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{
    HiddenChanges,
    SubmoduleWork,
    WorkNoStatusNames,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// Locations and repositories are paths.
use std::path::PathBuf;

/// A provider that answers from fields and logs every fact it was asked for.
#[derive(Clone, Debug)]
pub(crate) struct ScriptedFacts {
    /// The answer to `location`.
    pub(crate) location: Result<RepositoryLocation, String>,
    /// The answer to `index_vs_head`.
    pub(crate) index: Result<IndexVsHead, String>,
    /// The answer to `head_reference`.
    pub(crate) head_reference: Result<Option<String>, String>,
    /// The answer to `sequencer_state`.
    pub(crate) sequencer: Result<SequencerState, String>,
    /// The answer to `abort_discard`,
    ///  whatever the command.
    pub(crate) abort_discard: Result<AbortDiscard, String>,
    /// The answer to `worktree_dirty`,
    /// whatever the scope.
    pub(crate) dirty: Result<bool, String>,
    /// The answer to `staged_selection`,
    /// whatever the pathspecs.
    pub(crate) selection: Result<StagedSelection, String>,
    /// The answer to `ignored_files_the_tree_tracks`.
    pub(crate) ignored_and_tracked: Result<Vec<String>, String>,
    /// The answer to `untracked_files_the_tree_tracks`.
    pub(crate) untracked_and_tracked: Result<Vec<String>, String>,
    /// The answer to `untracked_files_the_tree_writes`.
    pub(crate) untracked_at_the_tree: Result<Vec<String>, String>,
    /// The answer to `entries_those_forms_write_over`.
    pub(crate) entries_in_the_way: Result<Vec<String>, String>,
    /// The answer to `outside_entries_a_form_would_write_over`.
    pub(crate) outside_entries_in_the_way: Result<
        Vec<crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry>,
        String,
    >,
    /// The answer to `index_work_no_status_names`.
    pub(crate) no_status_names: Result<WorkNoStatusNames, String>,
    /// The answer to `submodules_holding_changes`.
    pub(crate) submodule_work: Result<Vec<SubmoduleWork>, String>,
    /// The answer to `submodule_recursion_is_on`.
    pub(crate) submodule_recursion: Result<bool, String>,
    /// The paths the dry run of the clean as typed names,
    ///  which is the one carrying the clean's own exclusion patterns.
    pub(crate) clean_deletes: Result<Vec<Vec<u8>>, String>,
    /// The paths the same clean names without those patterns;
    ///  the whole answer is the same when the query carries none.
    pub(crate) clean_deletes_without_exclusions: Result<Vec<Vec<u8>>, String>,
    /// The answer to `repository_holds_a_stash`.
    pub(crate) stash: Result<bool, String>,
    /// The answer to `remote_guess_creates_branch`.
    pub(crate) remote_guess: Result<bool, String>,
    /// The answer to `no_branch_or_tag_reaches_commit`,
    ///  whatever the revision.
    pub(crate) no_reaching_branch_or_tag: Result<bool, String>,
    /// The answer to `main_worktree_root`,
    ///  the checkout that owns the configuration file of a linked worktree's repository.
    pub(crate) main_worktree: Result<PathBuf, String>,
    /// Every fact asked for,
    ///  in call order;
    ///  the location is logged once,
    ///  and a remote guess with its target.
    pub(crate) asked: Vec<String>,
    /// The repository real Git prepares candidates in;
    ///  none makes preparation fail.
    pub(crate) candidates_repository: Option<PathBuf>,
    /// The invocation's own Git directory,
    ///  where a fix keeps its journals;
    ///  none is the answer of a provider that knows neither the location nor the file system.
    pub(crate) git_dir: Option<PathBuf>,
}

/// The location of a command run in the main worktree rooted at `root`,
///  `prefix` below its top level.
pub(crate) fn main_worktree(
    root: &str,
    prefix: &str,
) -> RepositoryLocation {
    return RepositoryLocation {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: PathBuf::from(format!("{root}/.git")),
            git_dir: PathBuf::from(format!("{root}/.git")),
            worktree_root: PathBuf::from(root),
        },
        prefix: prefix.as_bytes().to_vec(),
        common_directory_outside_a_worktree: None,
    };
}

/// The location of a command run at the top level of a linked worktree at `root` of the repository at `main`.
pub(crate) fn linked_worktree(
    main: &str,
    root: &str,
) -> RepositoryLocation {
    return RepositoryLocation {
        identity: WorktreeIdentity::LinkedWorktree {
            common_dir: PathBuf::from(format!("{main}/.git")),
            git_dir: PathBuf::from(format!("{main}/.git/worktrees/linked")),
            worktree_root: PathBuf::from(root),
        },
        prefix: Vec::<u8>::new(),
        common_directory_outside_a_worktree: None,
    };
}

/// The location of a command run where there is no worktree.
pub(crate) fn outside_worktree() -> RepositoryLocation {
    return RepositoryLocation {
        identity: WorktreeIdentity::OutsideWorktree,
        prefix: Vec::<u8>::new(),
        common_directory_outside_a_worktree: None,
    };
}

/// A script for the top level of the main worktree at `/r`:
///  clean index,
///  no operation in progress,
///  no remote guess.
pub(crate) fn scripted_facts() -> ScriptedFacts {
    return ScriptedFacts {
        location: Ok(main_worktree("/r", "")),
        index: Ok(IndexVsHead::Matches),
        head_reference: Ok(None),
        sequencer: Ok(SequencerState::NotInProgress),
        abort_discard: Ok(AbortDiscard::NothingWaiting),
        dirty: Ok(false),
        selection: Ok(StagedSelection {
            selected: 0,
            repository: 1,
            directory: 1,
        }),
        stash: Ok(false),
        remote_guess: Ok(false),
        no_reaching_branch_or_tag: Ok(false),
        // The scripts below name `/r` as the repository whose linked worktree `/w` is,
        // so the main checkout of a region that refuses there is `/r`.
        main_worktree: Ok(PathBuf::from("/r")),
        ignored_and_tracked: Ok(Vec::<String>::new()),
        untracked_and_tracked: Ok(Vec::<String>::new()),
        untracked_at_the_tree: Ok(Vec::<String>::new()),
        entries_in_the_way: Ok(Vec::<String>::new()),
        outside_entries_in_the_way: Ok(Vec::new()),
        no_status_names: Ok(WorkNoStatusNames {
            hidden: HiddenChanges {
                assume_unchanged: Vec::<String>::new(),
                skip_worktree: Vec::<String>::new(),
            },
            submodules: Vec::<String>::new(),
        }),
        submodule_work: Ok(Vec::<SubmoduleWork>::new()),
        submodule_recursion: Ok(false),
        clean_deletes: Ok(Vec::<Vec<u8>>::new()),
        clean_deletes_without_exclusions: Ok(Vec::<Vec<u8>>::new()),
        asked: Vec::<String>::new(),
        candidates_repository: None,
        git_dir: None,
    };
}

/// A copy of `config` with one policy's severity replaced.
pub(crate) fn with_severity(
    config: &PolicyConfig,
    policy: PolicyId,
    severity: Severity,
) -> PolicyConfig {
    let mut changed: PolicyConfig = config.clone();
    for setting in &mut changed.settings {
        if setting.id == policy {
            setting.severity = severity;
        }
    }
    return changed;
}
