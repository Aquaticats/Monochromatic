//! What:
//!  The live observation reader over real Git,
//!  process,
//!  filesystem and notice components.
//! Why:
//!  `observe_run` needs an `ObservationRepositoryReads` value that reads a finished scenario repository
//!  without re-entering the wrapper or duplicating Git logic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // observation-fixture.ts reads through readHistory, treeBytes, runProcess, showPushNotices and siblings.
//! ```

/// Import the future and pinned box types for the injected settlement function.
/// What:
///     `Future` is an awaitable value and `Pin<Box<...>>` owns one future on the heap.
/// Why:
///     The settlement function returns a future without owning the caller's path borrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (gitDir: string) => Promise<readonly string[]>
/// ```
use std::future::Future;

/// Import the pinned pointer type for the boxed settlement future.
/// What:
///     `Pin<Box<dyn Future<...>>>` keeps a trait-object future in one fixed heap position.
/// Why:
///     The typed function parameter returns one boxed future so its concrete type stays private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<readonly string[]>
/// ```
use std::pin::Pin;

/// Import the borrowed path type.
/// What:
///     `Path` borrows the Git directory whose after-commit work must settle.
/// Why:
///     The injected settlement function receives the same borrowed path the trait method receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitDir: string
/// ```
use std::path::Path;

/// Import the reference counter for the shared settlement closure.
/// What:
///     `Arc` lets one closure be shared by every observation call without copying it.
/// Why:
///     The reader stores the settlement function behind a typed shared pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settleServiceWork = (gitDir: string) => ...;
/// ```
use std::sync::Arc;

/// Import the existing observation read trait and its boundary records.
/// What:
///     `ObservationRepositoryReads`,
///     `HistoryCommit`,
///     `MergeOutcome` and `ScenarioRepository` form the observation repository boundary.
/// Why:
///     The live reader implements that trait so `observe_run` accepts it unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    ScenarioRepository as ObservationScenarioRepository,
};

/// Import the live scenario repository model.
/// What:
///     `ScenarioRepository` is the ready repository record scenario creation returns.
/// Why:
///     The public `From` conversion projects its shared fields for observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository as LiveScenarioRepository;

/// Import the converter functions used by the trait implementation.
/// What:
///     The helper module builds real-Git targets,
///     converts records and reads filesystem entries.
/// Why:
///     This file keeps the trait method bodies focused on their boundary calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // helper functions in the same module
/// ```
use crate::scenario_live_observations_conversions::{
    WrapperCommandRecorder,
    git_read_target,
    node_filesystem_error_text,
    observation_merge_outcome,
    read_relative_entries,
    real_git_history_commit,
};

/// Import the real-Git runner used by existing history and tree reads.
/// What:
///     `WatchedRealGitRunner` runs real Git through the shared watched-child library.
/// Why:
///     The live reader must not add another process wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // realGit fixture process
/// ```
use crate::concurrent_git_read_target::WatchedRealGitRunner;

/// Import the command record type used by process runs.
/// What:
///     `CommandSpec` holds one executable,
///     argument vector,
///     directory and complete environment.
/// Why:
///     Existing process helpers run and capture exact commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandSpec = { command: string; args: readonly string[]; cwd: string; env: NodeJS.ProcessEnv };
/// ```
use crate::concurrent_process::CommandSpec;

/// Import the mutable ledger the notice display appends to.
/// What:
///     `WorkloadLedger` records the auxiliary wrapper command.
/// Why:
///     Showing a push failure notice runs one wrapped command that belongs in the ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ledger.addAuxiliary(record);
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;

/// Import the ledger records used by the trait methods.
/// What:
///     `AttemptRecord`,
///     `AuxiliaryRecord` and `ProcessOutcome` are shared ledger model records.
/// Why:
///     The trait methods receive and return those exact model types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    ProcessOutcome,
};

/// Import the observation trait so this module can implement it.
/// What:
///     `ObservationRepositoryReads` declares every typed repository read.
/// Why:
///     Implementing it lets `observe_run` read a real repository through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the observation read functions
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit,
    MergeOutcome,
    ObservationRepositoryReads,
};

/// What:
///  The boxed future the injected settlement function returns.
/// Why:
///  Naming the future lets the reader accept a closure over the separate settlement module
///  without duplicating its waiting logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettleServiceWorkFuture = Promise<readonly string[]>;
/// ```
pub type SettleServiceWorkFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Vec<String>, String>> + Send + 'a>>;

/// What:
///  The typed function parameter used for service settlement.
/// Why:
///  A caller supplies `settle_service_work` from the scenario claim settlement module,
///  and the reader only forwards the Git directory and its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettleServiceWork = (gitDir: string) => Promise<readonly string[]>;
/// ```
pub type SettleServiceWorkFn = Arc<
    dyn for<'a> Fn(&'a Path) -> SettleServiceWorkFuture<'a> + Send + Sync,
>;

/// What:
///  The live reader that performs every observation read on a real repository.
/// Why:
///  `observe_run` takes any `ObservationRepositoryReads`,
///  and this implementation delegates to the existing Git,
///  process,
///  leftover and notice components.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LiveObservationReads {}
/// ```
pub struct ScenarioLiveObservationReads {
    /// Injected wait for the after-commit service work of one Git directory.
    settle_service_work: SettleServiceWorkFn,
}

/// Methods that create the live observation reader.
impl ScenarioLiveObservationReads {
    /// What:
    ///  Create a live reader over the caller's service settlement function.
    /// Why:
    ///  Settlement belongs to the scenario claim settlement module,
    ///  so the reader takes it as a typed function parameter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new LiveObservationReads(settleServiceWork)
    /// ```
    pub fn new<S>(settle_service_work: S) -> ScenarioLiveObservationReads
    where
        S: for<'a> Fn(&'a Path) -> SettleServiceWorkFuture<'a> + Send + Sync + 'static,
    {
        return ScenarioLiveObservationReads {
            settle_service_work: Arc::new(settle_service_work),
        };
    }
}

/// What:
///  Project a ready scenario repository into the observation repository record.
/// Why:
///  Live scenario runners hold `concurrent_repository_model::ScenarioRepository`
///  and pass the converted record to `observe_run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// {
///   root, worktree, commonDir, gitDir, remote, branch, realGit, realEnv, wrapperEnv
/// }
/// ```
impl From<&LiveScenarioRepository> for ObservationScenarioRepository {
    /// What:
    ///  Copy the nine observation fields from the live repository.
    /// Why:
    ///  Observation reads only these fields and must not need the setup-only fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { root: repository.root, ... };
    /// ```
    fn from(repository: &LiveScenarioRepository) -> ObservationScenarioRepository {
        return ObservationScenarioRepository {
            root: repository.root.clone(),
            worktree: repository.worktree.clone(),
            common_dir: repository.common_dir.clone(),
            git_dir: repository.git_dir.clone(),
            remote: repository.remote.clone(),
            branch: repository.branch.clone(),
            real_git: repository.real_git.clone(),
            real_env: repository.real_env.clone(),
            wrapper_env: repository.wrapper_env.clone(),
        };
    }
}

/// The live implementation of every observation repository read.
impl ObservationRepositoryReads for ScenarioLiveObservationReads {
    /// What:
    ///  Read local-branch history through the existing real-Git read module.
    /// Why:
    ///  Attempt landings and replaced contents come from these commits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readHistory(repository)
    /// ```
    async fn read_history(
        &self,
        repository: &ObservationScenarioRepository,
    ) -> Result<Vec<HistoryCommit>, String> {
        let target = git_read_target(repository);
        let commits = crate::concurrent_git_read_history::read_history(
            &WatchedRealGitRunner,
            &target,
        )
        .await?;
        let mut converted: Vec<HistoryCommit> = Vec::new();
        for commit in commits {
            converted.push(HistoryCommit {
                oid: commit.oid,
                parent: commit.parent,
                message: commit.message,
            });
        }
        return Ok(converted);
    }

    /// What:
    ///  Read one commit path's bytes through the existing tree read.
    /// Why:
    ///  Landed,
    ///  parent and base contents reduce to digests for content checks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await treeBytes({ repository, commit, path })
    /// ```
    async fn tree_bytes(
        &self,
        repository: &ObservationScenarioRepository,
        commit: &str,
        path: &str,
    ) -> Result<Option<Vec<u8>>, String> {
        let target = git_read_target(repository);
        let read = crate::concurrent_git_read_history::tree_bytes(
            &WatchedRealGitRunner,
            &target,
            commit,
            path,
        )
        .await?;
        return Ok(read.map(|captured| return captured.0));
    }

    /// What:
    ///  Ask whether one commit reaches a reference through the existing ancestry read.
    /// Why:
    ///  Branch landing,
    ///  remote containment and amend movement are ancestry questions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await isAncestor({ repository, gitDir, oid, ref })
    /// ```
    async fn is_ancestor(
        &self,
        repository: &ObservationScenarioRepository,
        git_dir: Option<&Path>,
        oid: &str,
        reference: &str,
    ) -> Result<bool, String> {
        let target = git_read_target(repository);
        return crate::concurrent_git_read_history::is_ancestor(
            &WatchedRealGitRunner,
            &target,
            git_dir,
            oid,
            reference,
        )
        .await;
    }

    /// What:
    ///  List one commit's changed paths through the existing real-Git read.
    /// Why:
    ///  Landing scope compares these paths with the attempt's selection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await changedPaths({ repository, commit })
    /// ```
    async fn changed_paths(
        &self,
        repository: &ObservationScenarioRepository,
        commit: &HistoryCommit,
    ) -> Result<Vec<String>, String> {
        let target = git_read_target(repository);
        let git_commit = real_git_history_commit(commit);
        return crate::concurrent_git_read_history::changed_paths(
            &WatchedRealGitRunner,
            &target,
            &git_commit,
        )
        .await;
    }

    /// What:
    ///  Read a first-parent chain through the existing real-Git read.
    /// Why:
    ///  Merge probing walks preparation bases along that chain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await firstParentChain({ repository, newest, oldest })
    /// ```
    async fn first_parent_chain(
        &self,
        repository: &ObservationScenarioRepository,
        newest: &str,
        oldest: &str,
    ) -> Result<Vec<String>, String> {
        let target = git_read_target(repository);
        return crate::concurrent_git_read_history::first_parent_chain(
            &WatchedRealGitRunner,
            &target,
            newest,
            oldest,
        )
        .await;
    }

    /// What:
    ///  Three-way merge captured bytes through the existing merge read.
    /// Why:
    ///  Acceptable contents include clean merges of captured bytes onto the landed parent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await mergeOnto({ repository, current, base, other })
    /// ```
    async fn merge_onto(
        &self,
        repository: &ObservationScenarioRepository,
        current: &[u8],
        base: &[u8],
        other: &[u8],
    ) -> Result<MergeOutcome, String> {
        let target = git_read_target(repository);
        let outcome = crate::concurrent_git_read_history::merge_onto(
            &WatchedRealGitRunner,
            &target,
            current,
            base,
            other,
        )
        .await?;
        return Ok(observation_merge_outcome(outcome));
    }

    /// What:
    ///  Run one checked real-Git command through the existing process helper.
    /// Why:
    ///  Leftover references and staged paths use checked Git output reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await realGit({ repository, args })
    /// ```
    async fn git_text(
        &self,
        repository: &ObservationScenarioRepository,
        args: Vec<String>,
    ) -> Result<String, String> {
        let spec = CommandSpec {
            command: repository.real_git.clone(),
            args,
            cwd: repository.worktree.clone(),
            env: repository.real_env.clone(),
            input: None,
        };
        return crate::concurrent_process::run_checked(spec).await;
    }

    /// What:
    ///  Run one process to settlement through the existing process helper.
    /// Why:
    ///  Repository fsck and signature checks read settled exit status and streams.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runProcess({ command, args, cwd, env })
    /// ```
    async fn run_process(
        &self,
        program: &Path,
        args: Vec<String>,
        cwd: &Path,
        env: &std::collections::BTreeMap<String, String>,
    ) -> Result<ProcessOutcome, String> {
        let spec = CommandSpec {
            command: program.to_path_buf(),
            args,
            cwd: cwd.to_path_buf(),
            env: env.clone(),
            input: None,
        };
        return crate::concurrent_process::run_process(spec).await;
    }

    /// What:
    ///  Run one checked process that returns exact output bytes.
    /// Why:
    ///  Staged blob reads need exact bytes rather than decoded text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runBytes({ command, args, cwd, env })
    /// ```
    async fn run_bytes(
        &self,
        program: &Path,
        args: Vec<String>,
        cwd: &Path,
        env: &std::collections::BTreeMap<String, String>,
    ) -> Result<Vec<u8>, String> {
        let spec = CommandSpec {
            command: program.to_path_buf(),
            args,
            cwd: cwd.to_path_buf(),
            env: env.clone(),
            input: None,
        };
        return crate::concurrent_process::run_bytes(spec).await;
    }

    /// What:
    ///  Read one worktree path,
    ///  treating a missing path as absent.
    /// Why:
    ///  Final worktree expectations compare tracked harness paths with observation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readWorktree({ repository, path })
    /// ```
    async fn read_worktree(
        &self,
        repository: &ObservationScenarioRepository,
        path: &str,
    ) -> Result<Option<Vec<u8>>, String> {
        let file_path = repository.worktree.join(path);
        return match std::fs::read(file_path.as_path()) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(node_filesystem_error_text(
                &error,
                "open",
                file_path.as_path(),
            )),
        };
    }

    /// What:
    ///  List every entry under a Git common directory recursively.
    /// Why:
    ///  Leftover checks classify lock files,
    ///  transaction directories,
    ///  shadows and capture entries from these relative paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readdir(commonDir, { recursive: true })
    /// ```
    async fn read_common_entries(&self, common_dir: &Path) -> Result<Vec<String>, String> {
        return read_relative_entries(common_dir);
    }

    /// What:
    ///  Reduce recursive entries to sorted distinct leftover roots.
    /// Why:
    ///  The existing leftover module owns the classification rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// classifyLeftovers(entries)
    /// ```
    fn classify_leftovers(&self, entries: &[String]) -> Vec<String> {
        return crate::concurrent_leftovers::classify_leftovers(entries);
    }

    /// What:
    ///  Decide whether an attempt's push rejection reached the person.
    /// Why:
    ///  The existing push rejection module owns that predicate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rejectionReachedPerson({ attempt, attempts, auxiliaries })
    /// ```
    fn rejection_reached_person(
        &self,
        attempt: &AttemptRecord,
        attempts: &[AttemptRecord],
        auxiliaries: &[AuxiliaryRecord],
    ) -> bool {
        return crate::concurrent_git_read_push_rejection::rejection_reached_person(
            attempt,
            attempts,
            auxiliaries,
        );
    }

    /// What:
    ///  Forward the Git directory to the injected service settlement function.
    /// Why:
    ///  Settlement waiting belongs to the separate scenario claim settlement module.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await settleServiceWork(repository.gitDir)
    /// ```
    async fn settle_service_work(&self, git_dir: &Path) -> Result<Vec<String>, String> {
        let future = (self.settle_service_work)(git_dir);
        return future.await;
    }

    /// What:
    ///  Run one wrapped command when a push failure notice exists and record it.
    /// Why:
    ///  A refused push's notice reaches the person on the next wrapped command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await showPushNotices({ repository, ledger })
    /// ```
    async fn show_push_notices(
        &self,
        repository: &ObservationScenarioRepository,
        ledger: &mut WorkloadLedger,
    ) -> Result<(), String> {
        let recorder = WrapperCommandRecorder::new(repository);
        crate::concurrent_git_read_push_notice::show_push_notices(
            repository.git_dir.as_path(),
            &recorder,
        )
        .await?;
        if let Some(record) = recorder.take_recorded() {
            ledger.add_auxiliary(record);
        }
        return Ok(());
    }
}

/// What:
///  Unit controls for the live observation reader against the committed TypeScript oracle.
/// Why:
///  Keeps test functions in sidecar files as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_live_observations_reader_cases_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_live_observations_reader_cases_tests.rs"]
mod cases_tests;

/// What:
///  Contract controls for the live reader conversion and settlement function parameter.
/// Why:
///  The fixture suite covers reads and these controls pin the public integration seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_live_observations_reader_contract_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_live_observations_reader_contract_tests.rs"]
mod contract_tests;
