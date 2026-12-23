//! What:
//!  Test-only observation read implementation over real Git for scenario expectation controls.
//! Why:
//!  The amend expectation tests run real Git reads in disposable repositories,
//!  while sibling methods remain explicit refusals because these tests do not exercise them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a minimal real-Git ObservationRepositoryReads stand-in for fixture replay
//! ```

/// Import the existing real-Git read functions the four used methods delegate to.
/// What:
///     `changed_paths`,
///     `is_ancestor` and `tree_bytes` are the sibling Git read ports,
///     and `GitHistoryCommit` is their commit-record input.
/// Why:
///     Reusing them avoids a second Git query implementation in the test helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changedPaths, isAncestor, treeBytes } from './git-read-fixture.ts';
/// ```
use crate::concurrent_git_read_history::{
    HistoryCommit as GitHistoryCommit,
    changed_paths,
    is_ancestor,
    tree_bytes,
};

/// Import the Git read target and watched runner.
/// What:
///     `GitReadTarget` holds the worktree,
///     Git path and complete environment,
///     and `WatchedRealGitRunner` runs commands through the shared supervisor.
/// Why:
///     `git_text` needs a checked Git text command while the sibling reads take the same target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkedStdout, WatchedRealGitRunner } from './git-read-target.ts';
/// ```
use crate::concurrent_git_read_target::{
    GitReadTarget,
    WatchedRealGitRunner,
    checked_stdout,
};

/// Import the observation read trait and its boundary records.
/// What:
///     `ObservationRepositoryReads`,
///     `ScenarioRepository`,
///     `HistoryCommit` and `MergeOutcome` are the trait contract.
/// Why:
///     The expectation module awaits this trait and tests supply a real-Git implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservationRepositoryReads } from './concurrent_observations_repository_reads.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit,
    MergeOutcome,
    ObservationRepositoryReads,
    ScenarioRepository,
};

/// Import the ledger records and mutable ledger required by unused trait methods.
/// What:
///     `AttemptRecord`,
///     `AuxiliaryRecord`,
///     `ProcessOutcome` and `WorkloadLedger` complete the trait signature.
/// Why:
///     The implementation must name every method even when the expectation calls only four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord, ProcessOutcome, WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  These four types are the shared ledger records the read trait names:
///  `AttemptRecord` one finished attempt,
///  `AuxiliaryRecord` one finished auxiliary command,
///  `CapturedBytes` a captured byte column,
///  and `ProcessOutcome` a settled child's exit code,
///  streams and duration.
///  `WorkloadLedger` above is the mutable ledger they are added to.
/// Why:
///  the read trait implementation below must name every method's signature,
///  even though the expectation control calls only four of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord, CapturedBytes, ProcessOutcome } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    CapturedBytes,
    ProcessOutcome,
};

/// Import collections and path types needed by the trait signatures.
/// What:
///     `BTreeMap` carries complete environments and `Path` names commands and directories.
/// Why:
///     Unused method signatures still require their concrete boundary types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Path } from 'node:path';
/// ```
use std::collections::BTreeMap;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  the trait implementation below names commands and directories as borrowed paths in its signatures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::Path;

/// What:
///  A real-Git observation reader for the scenario expectation fixture controls.
/// Why:
///  It delegates the four amend landing reads to the existing Git read functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScenarioExpectationRealGitReads implements ObservationRepositoryReads { ... }
/// ```
pub(crate) struct ScenarioExpectationRealGitReads;

/// Build the real-Git target for one observation repository record.
/// What:
///     The target keeps the worktree,
///     absolute Git executable and complete environment.
/// Why:
///     Existing Git read functions accept this target instead of the observation record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv }
/// ```
fn target_of(repository: &ScenarioRepository) -> GitReadTarget {
    return GitReadTarget {
        worktree: repository.worktree.clone(),
        real_git: repository.real_git.clone(),
        real_env: repository.real_env.clone(),
    };
}

/// The real-Git trait implementation for scenario expectation controls.
impl ObservationRepositoryReads for ScenarioExpectationRealGitReads {
    /// What:
    ///  Refuse the history read this helper does not supply.
    /// Why:
    ///  The amend expectation reads only log text,
    ///  tree bytes,
    ///  ancestry and changed paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    async fn read_history(
        &self,
        _repository: &ScenarioRepository,
    ) -> Result<Vec<HistoryCommit>, String> {
        return Err(String::from(
            "scenario expectation test reads do not supply history",
        ));
    }

    /// What:
    ///  Read one path's bytes at a commit through the existing Git tree reader.
    /// Why:
    ///  The amend expectation compares landed bytes and treats a missing path as absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await treeBytes({ repository, commit, path });
    /// ```
    async fn tree_bytes(
        &self,
        repository: &ScenarioRepository,
        commit: &str,
        path: &str,
    ) -> Result<Option<Vec<u8>>, String> {
        let target: GitReadTarget = target_of(repository);
        let bytes: Option<CapturedBytes> =
            tree_bytes(&WatchedRealGitRunner, &target, commit, path).await?;
        return Ok(bytes.map(|value| return value.0));
    }

    /// What:
    ///  Report whether one commit is an ancestor of a reference through the existing Git reader.
    /// Why:
    ///  The amend expectation asks whether the requested base reaches the observed parent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await isAncestor({ repository, gitDir, oid, ref });
    /// ```
    async fn is_ancestor(
        &self,
        repository: &ScenarioRepository,
        git_dir: Option<&Path>,
        oid: &str,
        reference: &str,
    ) -> Result<bool, String> {
        let target: GitReadTarget = target_of(repository);
        return is_ancestor(&WatchedRealGitRunner, &target, git_dir, oid, reference).await;
    }

    /// What:
    ///  List changed paths through the existing Git reader.
    /// Why:
    ///  The amend expectation compares landed scope against its selected paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await changedPaths({ repository, commit });
    /// ```
    async fn changed_paths(
        &self,
        repository: &ScenarioRepository,
        commit: &HistoryCommit,
    ) -> Result<Vec<String>, String> {
        let target: GitReadTarget = target_of(repository);
        let history_commit: GitHistoryCommit = GitHistoryCommit {
            oid: commit.oid.clone(),
            parent: commit.parent.clone(),
            message: commit.message.clone(),
        };
        return changed_paths(&WatchedRealGitRunner, &target, &history_commit).await;
    }

    /// What:
    ///  Refuse the first-parent chain read this helper does not supply.
    /// Why:
    ///  The amend expectation never walks intermediate preparation bases.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    async fn first_parent_chain(
        &self,
        _repository: &ScenarioRepository,
        _newest: &str,
        _oldest: &str,
    ) -> Result<Vec<String>, String> {
        return Err(String::from(
            "scenario expectation test reads do not supply first-parent chains",
        ));
    }

    /// What:
    ///  Refuse the three-way merge read this helper does not supply.
    /// Why:
    ///  The amend expectation compares landed bytes directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    async fn merge_onto(
        &self,
        _repository: &ScenarioRepository,
        _current: &[u8],
        _base: &[u8],
        _other: &[u8],
    ) -> Result<MergeOutcome, String> {
        return Err(String::from(
            "scenario expectation test reads do not supply merges",
        ));
    }

    /// What:
    ///  Run one checked real-Git text command through the shared runner.
    /// Why:
    ///  The amend expectation reads log lines and the requested base's parents as checked text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await realGit({ repository, args });
    /// ```
    async fn git_text(
        &self,
        repository: &ScenarioRepository,
        args: Vec<String>,
    ) -> Result<String, String> {
        let target: GitReadTarget = target_of(repository);
        return checked_stdout(
            &WatchedRealGitRunner,
            &target,
            args.as_slice(),
            target.worktree.as_path(),
        )
        .await;
    }

    /// What:
    ///  Refuse the process read this helper does not supply.
    /// Why:
    ///  The amend expectation delegates every process question to the Git read functions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    async fn run_process(
        &self,
        _program: &Path,
        _args: Vec<String>,
        _cwd: &Path,
        _env: &BTreeMap<String, String>,
    ) -> Result<ProcessOutcome, String> {
        return Err(String::from(
            "scenario expectation test reads do not supply processes",
        ));
    }

    /// What:
    ///  Refuse the byte process read this helper does not supply.
    /// Why:
    ///  The amend expectation reaches blobs only through the tree reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    async fn run_bytes(
        &self,
        _program: &Path,
        _args: Vec<String>,
        _cwd: &Path,
        _env: &BTreeMap<String, String>,
    ) -> Result<Vec<u8>, String> {
        return Err(String::from(
            "scenario expectation test reads do not supply byte processes",
        ));
    }

    /// What:
    ///  Refuse the worktree read this helper does not supply.
    /// Why:
    ///  The amend expectation compares landed tree bytes rather than worktree files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    async fn read_worktree(
        &self,
        _repository: &ScenarioRepository,
        _path: &str,
    ) -> Result<Option<Vec<u8>>, String> {
        return Err(String::from(
            "scenario expectation test reads do not supply worktree files",
        ));
    }

    /// What:
    ///  Refuse the common-directory listing this helper does not supply.
    /// Why:
    ///  The amend expectation never classifies administrative leftovers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    async fn read_common_entries(
        &self,
        _common_dir: &Path,
    ) -> Result<Vec<String>, String> {
        return Err(String::from(
            "scenario expectation test reads do not supply common-directory entries",
        ));
    }

    /// What:
    ///  Refuse leftover classification with an explicit panic.
    /// Why:
    ///  A silent empty list would look like a passing check if a test called it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    fn classify_leftovers(
        &self,
        _entries: &[String],
    ) -> Vec<String> {
        panic!("scenario expectation test reads do not classify leftovers");
    }

    /// What:
    ///  Refuse push-rejection classification with an explicit panic.
    /// Why:
    ///  A silent false would look like a passing check if a test called it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    fn rejection_reached_person(
        &self,
        _attempt: &AttemptRecord,
        _attempts: &[AttemptRecord],
        _auxiliaries: &[AuxiliaryRecord],
    ) -> bool {
        panic!("scenario expectation test reads do not classify push rejections");
    }

    /// What:
    ///  Refuse the service settlement read this helper does not supply.
    /// Why:
    ///  The amend expectation runs no wrapper service.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    async fn settle_service_work(
        &self,
        _git_dir: &Path,
    ) -> Result<Vec<String>, String> {
        return Err(String::from(
            "scenario expectation test reads do not settle service work",
        ));
    }

    /// What:
    ///  Refuse showing push notices in this helper.
    /// Why:
    ///  The amend expectation runs no wrapped command that could show a notice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unused')
    /// ```
    async fn show_push_notices(
        &self,
        _repository: &ScenarioRepository,
        _ledger: &mut WorkloadLedger,
    ) -> Result<(), String> {
        return Err(String::from(
            "scenario expectation test reads do not show push notices",
        ));
    }
}
