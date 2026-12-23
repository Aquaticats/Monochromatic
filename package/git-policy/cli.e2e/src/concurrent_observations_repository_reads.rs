//! What:
//!  The repository boundary and typed reads used by the concurrent observation modules.
//! Why:
//!  The observation gatherer reads Git history,
//!  trees,
//!  worktree files,
//!  directory entries and user-visible service messages through one typed seam,
//!  so sibling ports can supply concrete implementations without duplicating them here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import type { ScenarioRepository } from './repository-fixture.ts';
//! import type { HistoryCommit } from './git-read-fixture.ts';
//! ```

/// Import the asynchronous future trait for the read boundary.
/// What:
///     `Future` is the return type of every asynchronous read method.
/// Why:
///     The public observation functions are `async fn` and await each read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<T>
/// ```
use std::future::Future;

/// Import standard map and path types.
/// What:
///     `BTreeMap` stores a complete environment,
///     and `Path` and `PathBuf` name disposable repository locations.
/// Why:
///     The brief fixes these concrete public boundary types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// const env: Record<string, string> = {};
/// ```
use std::{
    collections::BTreeMap,
    path::{
        Path,
        PathBuf,
    },
};

/// Import the serialization traits for boundary records stored in fixtures.
/// What:
///     `Deserialize` builds repository,
///     history and fixture records from JSON,
///     and `Serialize` writes them for comparisons.
/// Why:
///     The captured corpus records these boundary shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import the shared ledger content state and process outcome.
/// What:
///     `ContentState` and `ProcessOutcome` come from the existing ledger model,
///     and `WorkloadLedger` is the mutable ledger.
/// Why:
///     Result data must reuse the existing ledger records instead of duplicating them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContentState, ProcessOutcome } from './ledger-fixture.ts';
/// import type { WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  These five types are the shared ledger records the observation reads compare against:
///  `AttemptRecord` one finished attempt,
///  `AuxiliaryRecord` one finished auxiliary command,
///  `ProcessOutcome` a settled child's exit code,
///  signal,
///  streams and duration,
///  and `ContentState` the ledger's own content state,
///  imported as `LedgerContentState` because this module also names the invariant model's content state.
///  Its sibling `WorkloadLedger` above is the mutable ledger that holds attempts and auxiliaries.
/// Why:
///  the read trait below answers these records,
///  and `observation_content_state` below maps the ledger's content state onto the invariant model's one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord, ContentState, ProcessOutcome } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    ContentState as LedgerContentState,
    ProcessOutcome,
};

/// Import the observation content state and digest conversion helper.
/// What:
///     `ContentState` is the invariant model's content state,
///     and `content_of` computes the shared SHA-256 digest.
/// Why:
///     Observations expose the invariant content shape while digesting through the existing helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { contentOf } from './ledger-fixture.ts';
/// import type { ContentState } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::ContentState as ObservationContentState;
/// What:
///  `content_of` computes a file's SHA-256 digest and presence as one content state,
///  returning the ledger's own `ContentState`.
///  Its sibling `observation_content_state` below maps that state onto the invariant model's content state.
/// Why:
///  `observation_content_of` below digests optional bytes through this one shared helper before converting the result,
///  so observation computes digests exactly as the ledger does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// contentOf(bytes)
/// ```
use crate::concurrent_report_ledger::content_of;

/// What:
///  The repository paths,
///  branch and environments one observation reads.
/// Why:
///  The observation modules never start the wrapper and need only real-Git and service facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioRepository = Readonly<{
///   root: string; worktree: string; commonDir: string; gitDir: string;
///   remote: string; branch: string; realGit: string;
///   realEnv: NodeJS.ProcessEnv; wrapperEnv: NodeJS.ProcessEnv;
/// }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioRepository {
    /// Scenario root directory.
    pub root: PathBuf,
    /// Directory every scenario command runs in.
    pub worktree: PathBuf,
    /// Shared Git common directory.
    pub common_dir: PathBuf,
    /// Own Git directory of the observed worktree.
    pub git_dir: PathBuf,
    /// Local bare remote repository.
    pub remote: PathBuf,
    /// Local branch name.
    pub branch: String,
    /// Real Git executable used by observation.
    pub real_git: PathBuf,
    /// Complete environment without the wrapper on its path.
    pub real_env: BTreeMap<String, String>,
    /// Complete environment with the wrapper on its path.
    pub wrapper_env: BTreeMap<String, String>,
}

/// What:
///  One commit reachable from local branches.
/// Why:
///  Landing checks read its first parent and full message,
///  and the observation tests supply captured history in this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HistoryCommit = Readonly<{ oid: string; parent?: string; message: string }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryCommit {
    /// Commit object name.
    pub oid: String,
    /// First parent,
    /// absent for a root commit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Full commit message.
    pub message: String,
}

/// What:
///  The result of a three-way merge of one path's bytes.
/// Why:
///  The merge reader distinguishes clean bytes from a conflict without a stringly sentinel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer | 'conflict'
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MergeOutcome {
    /// Clean merged bytes.
    Merged {
        /// Exact bytes the three-way merge produced.
        bytes: Vec<u8>,
    },
    /// The three inputs conflicted.
    Conflict,
}

/// What:
///  External reads and user-visible service commands the observation modules need.
/// Why:
///  Sibling Git,
///  process,
///  file and service ports can be supplied independently through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The imported fixture functions: readHistory, treeBytes, isAncestor, changedPaths,
/// // firstParentChain, mergeOnto, realGit, runProcess, runBytes, readWorktree,
/// // settleServiceWork and showPushNotices.
/// ```
pub trait ObservationRepositoryReads {
    /// What:
    ///  Read every commit reachable from local branches.
    /// Why:
    ///  Attempts find their landed commits by token in this history.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readHistory(repository): Promise<readonly HistoryCommit[]>
    /// ```
    fn read_history(
        &self,
        repository: &ScenarioRepository,
    ) -> impl Future<Output = Result<Vec<HistoryCommit>, String>> + Send;

    /// What:
    ///  Read one path's bytes at a commit,
    ///  returning `None` when the tree lacks it.
    /// Why:
    ///  Landed,
    ///  parent and base contents reduce to digests for acceptable content checks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// treeBytes({ repository, commit, path }): Promise<Buffer | 'absent'>
    /// ```
    fn tree_bytes(
        &self,
        repository: &ScenarioRepository,
        commit: &str,
        path: &str,
    ) -> impl Future<Output = Result<Option<Vec<u8>>, String>> + Send;

    /// What:
    ///  Report whether one commit is an ancestor of or equal to a reference.
    /// Why:
    ///  Branch landing,
    ///  remote containment and amend movement are ancestry questions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isAncestor({ repository, gitDir, oid, ref }): Promise<boolean>
    /// ```
    fn is_ancestor(
        &self,
        repository: &ScenarioRepository,
        git_dir: Option<&Path>,
        oid: &str,
        reference: &str,
    ) -> impl Future<Output = Result<bool, String>> + Send;

    /// What:
    ///  List paths one commit changes against its first parent.
    /// Why:
    ///  Landing scope compares changed paths with the attempt's selected paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changedPaths({ repository, commit }): Promise<readonly string[]>
    /// ```
    fn changed_paths(
        &self,
        repository: &ScenarioRepository,
        commit: &HistoryCommit,
    ) -> impl Future<Output = Result<Vec<String>, String>> + Send;

    /// What:
    ///  List the first-parent chain from a newest commit back to an older one.
    /// Why:
    ///  An amended commit moved over intermediate preparation bases.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// firstParentChain({ repository, newest, oldest }): Promise<readonly string[]>
    /// ```
    fn first_parent_chain(
        &self,
        repository: &ScenarioRepository,
        newest: &str,
        oldest: &str,
    ) -> impl Future<Output = Result<Vec<String>, String>> + Send;

    /// What:
    ///  Three-way merge captured bytes onto a landed parent from one base.
    /// Why:
    ///  Acceptable contents include clean merges of the invocation capture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mergeOnto({ repository, current, base, other }): Promise<Buffer | 'conflict'>
    /// ```
    fn merge_onto(
        &self,
        repository: &ScenarioRepository,
        current: &[u8],
        base: &[u8],
        other: &[u8],
    ) -> impl Future<Output = Result<MergeOutcome, String>> + Send;

    /// What:
    ///  Run one real-Git command that must exit zero and return its output text.
    /// Why:
    ///  Leftover references and staged differences use checked Git text reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// realGit({ repository, args }): Promise<string>
    /// ```
    fn git_text(
        &self,
        repository: &ScenarioRepository,
        args: Vec<String>,
    ) -> impl Future<Output = Result<String, String>> + Send;

    /// What:
    ///  Run one process to settlement and return its typed outcome.
    /// Why:
    ///  Signature verification and repository fsck read settled exit status and streams.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runProcess({ command, args, cwd, env }): Promise<ProcessOutcome>
    /// ```
    fn run_process(
        &self,
        program: &Path,
        args: Vec<String>,
        cwd: &Path,
        env: &BTreeMap<String, String>,
    ) -> impl Future<Output = Result<ProcessOutcome, String>> + Send;

    /// What:
    ///  Run one process that must exit zero and return exact standard output bytes.
    /// Why:
    ///  Staged blob reads need exact bytes rather than decoded text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runBytes({ command, args, cwd, env }): Promise<Buffer>
    /// ```
    fn run_bytes(
        &self,
        program: &Path,
        args: Vec<String>,
        cwd: &Path,
        env: &BTreeMap<String, String>,
    ) -> impl Future<Output = Result<Vec<u8>, String>> + Send;

    /// What:
    ///  Read one worktree path,
    ///  returning `None` when it is missing.
    /// Why:
    ///  Final worktree expectations compare tracked harness paths with observation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readWorktree({ repository, path }): Promise<CapturedPath>
    /// ```
    fn read_worktree(
        &self,
        repository: &ScenarioRepository,
        path: &str,
    ) -> impl Future<Output = Result<Option<Vec<u8>>, String>> + Send;

    /// What:
    ///  List every entry under a Git common directory recursively.
    /// Why:
    ///  Leftover checks classify lock files,
    ///  transactions,
    ///  shadows and capture entries relative to that directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readdir(commonDir, { recursive: true }): Promise<string[]>
    /// ```
    fn read_common_entries(
        &self,
        common_dir: &Path,
    ) -> impl Future<Output = Result<Vec<String>, String>> + Send;

    /// What:
    ///  Reduce recursive common-directory entries to sorted distinct leftover roots.
    /// Why:
    ///  The leftover checker's classification is a sibling port supplied through this seam.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// classifyLeftovers(entries): readonly string[]
    /// ```
    fn classify_leftovers(
        &self,
        entries: &[String],
    ) -> Vec<String>;

    /// What:
    ///  Report whether an attempt's push rejection reached the person.
    /// Why:
    ///  Rejection surfacing belongs to the push-rejection sibling port.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rejectionReachedPerson({ attempt, attempts, auxiliaries }): boolean
    /// ```
    fn rejection_reached_person(
        &self,
        attempt: &AttemptRecord,
        attempts: &[AttemptRecord],
        auxiliaries: &[AuxiliaryRecord],
    ) -> bool;

    /// What:
    ///  Wait for a repository's after-commit service work to settle and report leftovers.
    /// Why:
    ///  Observation reads settled push records only after pending work finishes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// settleServiceWork(gitDir): Promise<readonly string[]>
    /// ```
    fn settle_service_work(
        &self,
        git_dir: &Path,
    ) -> impl Future<Output = Result<Vec<String>, String>> + Send;

    /// What:
    ///  Show pending push failure notices to one wrapped command.
    /// Why:
    ///  A refused push may surface only on a later user-visible command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// showPushNotices({ repository, ledger }): Promise<void>
    /// ```
    fn show_push_notices(
        &self,
        repository: &ScenarioRepository,
        ledger: &mut WorkloadLedger,
    ) -> impl Future<Output = Result<(), String>> + Send;
}

/// What:
///  Convert optional bytes to the observation content state.
/// Why:
///  Captured worktree and tree bytes need the invariant checker's content shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateOf(bytes: Buffer | 'absent'): ContentState {
///   return bytes === 'absent' ? { state: 'absent' } : { state: 'present', digest: contentOf(bytes).digest };
/// }
/// ```
pub fn observation_content_of(bytes: Option<&[u8]>) -> ObservationContentState {
    // What: Digest the bytes with the existing ledger helper and convert to the observation shape.
    // Why: Both models serialize the same absent and present fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = contentOf(bytes);
    // ```
    let state: LedgerContentState = content_of(bytes);
    return observation_content_state(&state);
}

/// What:
///  Convert one ledger content state to the observation content state.
/// Why:
///  Worktree expectations start as ledger content states before observation compares them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...content }
/// ```
pub fn observation_content_state(content: &LedgerContentState) -> ObservationContentState {
    // What: Copy the matching variant and digest.
    // Why: Both public models keep the same absent or present digest representation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return content.state === 'absent' ? { state: 'absent' } : { state: 'present', digest: content.digest };
    // ```
    return match content {
        LedgerContentState::Absent => ObservationContentState::Absent,
        LedgerContentState::Present {
            digest,
        } => ObservationContentState::Present {
            digest: digest.clone(),
        },
    };
}

/// What:
///  Convert the ledger model's numeric exit code to the invariant model's integer.
/// Why:
///  Attempt and auxiliary observations expose `i32` exit codes while process outcomes keep JavaScript numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// exitCode
/// ```
pub fn exit_code_as_i32(exit_code: f64) -> i32 {
    // What: Truncate the recorded numeric exit code into the observation integer field.
    // Why: Process settlements carry integers or the negative signal sentinel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return exitCode;
    // ```
    return exit_code as i32;
}

/// What:
///  Trim one stderr stream and keep its last two lines joined by a separator.
/// Why:
///  Auxiliary failure diagnostics report only the tail of standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stderr.trim().split('\n').slice(-2).join(' | ')
/// ```
pub fn stderr_tail(stderr: &str) -> String {
    // What: Trim with JavaScript whitespace rules and split on line feeds.
    // Why: The TypeScript tail keeps the final two lines, or one empty line for empty text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = stderr.trim().split('\n');
    // ```
    let trimmed: &str = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript(stderr);
    let lines: Vec<&str> = trimmed.split('\n').collect();
    let start: usize = lines.len().saturating_sub(2);
    return lines[start..].join(" | ");
}
