//! What:
//!  A scripted provider of repository facts for unit tests of checks,
//!  transforms and
//!       lifecycles.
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

use crate::candidate_error::{
    CandidateError,
    CandidateFailure,
};
/// Real preparation,
///  for scripted facts given a repository.
use crate::candidate_prediction::{
    CandidateRequest,
    PreparedCandidates,
    prepare_candidates,
};
use crate::config_schema::PolicyConfig;
/// The facts interface and the fact types the script answers with.
/// Where the landing a run serves writes the step it is inside.
use crate::current_step_record::CurrentStepRecord;
use crate::policy_registry::{
    PolicyId,
    Severity,
};
use crate::repository_facts::RepositoryFacts;
use crate::repository_facts_abort_discard::AbortDiscard;
use crate::repository_location::RepositoryLocation;
use crate::rule_add_explicit::StagedSelection;
use crate::rule_commit_index::IndexVsHead;
use crate::rule_commit_sequencer::SequencerState;
use crate::rule_linked_worktree::GuardedCommand;
use crate::rule_worktree_dirty::DirtyScope;
/// Which index marks a form writes over,
///  and the two shapes the answers of the hidden work take.
use crate::rule_worktree_the_marks_the_index_hides::MarksTheFormWritesOver;
/// The image's real Git,
///  which prepares candidates for scripted facts.
use crate::test_support::REAL_GIT;
use crate::the_facts_a_repository_reads::{
    HiddenChanges,
    SubmoduleWork,
    WorkNoStatusNames,
};
use crate::transaction_git::GitContext;
use crate::worktree_identity::WorktreeIdentity;
/// Branch names and global options are operating-system text.
use std::ffi::{
    OsStr,
    OsString,
};
/// Locations and repositories are paths.
use std::path::{
    Path,
    PathBuf,
};

/// A provider that answers from fields and logs every fact it was asked for.
#[derive(Clone, Debug)]
pub(crate) struct ScriptedFacts {
    /// The answer to `location`.
    pub(crate) location: Result<RepositoryLocation, String>,
    /// The answer to `index_vs_head`.
    pub(crate) index: Result<IndexVsHead, String>,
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
    /// The answer to `main_worktree_root`,
    ///  the checkout that owns the configuration file of a linked worktree's repository.
    pub(crate) main_worktree: Result<PathBuf, String>,
    /// Every fact asked for,
    ///  in call order;
    ///  the location is logged once,
    ///  and a remote
    /// guess with its target.
    pub(crate) asked: Vec<String>,
    /// The repository real Git prepares candidates in;
    ///  none makes preparation fail.
    pub(crate) candidates_repository: Option<PathBuf>,
    /// The invocation's own Git directory,
    ///  where a fix keeps its journals;
    ///  none is the answer of a provider that knows
    ///       neither the location nor the file system.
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
        // The scripts below name `/r` as the repository whose linked worktree `/w` is,
        // so the main checkout of a region that refuses there is `/r`.
        main_worktree: Ok(PathBuf::from("/r")),
        ignored_and_tracked: Ok(Vec::<String>::new()),
        untracked_and_tracked: Ok(Vec::<String>::new()),
        untracked_at_the_tree: Ok(Vec::<String>::new()),
        entries_in_the_way: Ok(Vec::<String>::new()),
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
