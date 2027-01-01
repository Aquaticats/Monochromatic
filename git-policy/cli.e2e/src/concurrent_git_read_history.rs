//! What:
//!  Read-only real-Git queries over tree bytes,
//!  blob bytes,
//!  history,
//!  ancestry,
//!  changed paths and merges.
//! Why:
//!  Observation reduces finished scenario repositories with real Git by absolute path,
//!  and every query keeps the TypeScript flags,
//!  byte semantics and rejection text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { changedPaths, firstParentChain, isAncestor, mergeOnto, readHistory, stateOf, treeBytes } from './git-read-fixture.ts';
//! ```

/// Import the captured bytes newtype and content state model.
/// What:
///     `CapturedBytes` owns exact blob bytes and `ContentState` names absent or digest content.
/// Why:
///     Tree reads preserve raw bytes and callers reduce them to the ledger content state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CapturedBytes, type ContentState } from './concurrent_report_ledger_model.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    CapturedBytes,
    ContentState,
};

/// Import the ledger content digest helper.
/// What:
///     `content_of` turns optional bytes into an absent state or a lowercase SHA-256 digest.
/// Why:
///     `stateOf` delegates to the same captured content rule without a second digest implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { contentOf } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::content_of;

/// Import the target and checked command helpers.
/// What:
///     `GitReadTarget` carries worktree,
/// Git path and environment,
///     while the helpers run text,
/// byte and exit-code reads.
/// Why:
///     Every query runs real Git through the minimal runner trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// import { runBytes, runProcess } from './process-fixture.ts';
/// ```
use crate::concurrent_git_read_target::{
    GitReadTarget,
    RunningRealGit,
    checked_bytes,
    checked_stdout,
    process_outcome,
};

/// Import serialization traits for the history record.
/// What:
///     `Deserialize` and `Serialize` map the record fields to captured JSON names.
/// Why:
///     History expectations are compared through the captured fixture shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(history)
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import the owned path type for temporary merge inputs.
/// What:
///     `Path` borrows the worktree parent and `PathBuf` owns each merge input path.
/// Why:
///     Three-way merges write three temporary files beside the fixture repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the temporary directory builder for three-way merge inputs.
/// What:
///     `tempfile::Builder` creates a uniquely named directory that removes itself when dropped.
/// Why:
///     The TypeScript creates `merge-` beside the repository root and removes it on return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using directory = await mkdtempDisposable(join(repository.root, 'merge-'));
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///  One history commit read from local branches.
/// Why:
///  Observation matches tokens,
///  first parents and changed paths against the same commit records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HistoryCommit = { oid: string; parent?: string; message: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct HistoryCommit {
    /// What:
    ///  Full commit object ID.
    /// Why:
    ///  Landed commits and ancestry checks name this commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// oid: string;
    /// ```
    pub oid: String,
    /// What:
    ///  First parent ID,
    ///  absent for a root commit.
    /// Why:
    ///  Changed paths and three-way merge bases use only the first parent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// parent?: string;
    /// ```
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// What:
    ///  Full commit message.
    /// Why:
    ///  Attempt matching searches the message for a bracketed token.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message: string;
    /// ```
    pub message: String,
}

/// What:
///  Result of a three-way merge:
///  exact clean bytes or conflict.
/// Why:
///  The TypeScript union `Buffer | 'conflict'` keeps conflict as a normal answer,
///  not an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer | 'conflict'
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MergeOutcome {
    /// Clean merge bytes.
    Merged(
        /// The merged file's bytes,
        /// owned because the merge command's own output is gone once it ended.
        Vec<u8>,
    ),
    /// Conflicting changes,
    /// when `git merge-file` exits non-zero.
    Conflict,
}

/// What:
///  Read the bytes of a path in a commit.
/// Why:
///  Landed file bytes are compared exactly,
///  including NUL and invalid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// treeBytes({ repository, commit, path }): Promise<Buffer | 'absent'>
/// ```
pub async fn tree_bytes<R>(
    runner: &R,
    target: &GitReadTarget,
    commit: &str,
    path: &str,
) -> Result<Option<CapturedBytes>, String>
where
    R: RunningRealGit + ?Sized,
{
    let listed_args: Vec<String> = vec![
        String::from("ls-tree"),
        String::from("-z"),
        String::from(commit),
        String::from("--"),
        String::from(path),
    ];
    let listed: String = checked_stdout(
        runner,
        target,
        listed_args.as_slice(),
        target.worktree.as_path(),
    )
    .await?;
    let first_field: &str = listed.split('\t').next().unwrap_or_default();
    let oid_field: Option<&str> = first_field.split(' ').nth(2);
    let Some(oid_text) = oid_field else {
        return Ok(None);
    };
    if listed.is_empty() {
        return Ok(None);
    }
    let blob_args: Vec<String> = vec![
        String::from("cat-file"),
        String::from("blob"),
        String::from(oid_text),
    ];
    let bytes: CapturedBytes = checked_bytes(
        runner,
        target,
        blob_args.as_slice(),
        target.worktree.as_path(),
    )
    .await?;
    return Ok(Some(bytes));
}

/// What:
///  Convert optional tree bytes into the ledger content state.
/// Why:
///  Absent content and present bytes share one representation with the observation model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stateOf(bytes): ContentState
/// ```
pub fn state_of(bytes: Option<&CapturedBytes>) -> ContentState {
    return content_of(bytes.map(CapturedBytes::as_slice));
}

/// What:
///  Read every commit reachable from local branches.
/// Why:
///  Attempt observation scans local branch history for commits carrying attempt tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readHistory(repository): Promise<readonly HistoryCommit[]>
/// ```
pub async fn read_history<R>(
    runner: &R,
    target: &GitReadTarget,
) -> Result<Vec<HistoryCommit>, String>
where
    R: RunningRealGit + ?Sized,
{
    let args: Vec<String> = vec![
        String::from("log"),
        String::from("--branches"),
        String::from("--format=%H%x00%P%x00%B%x1e"),
    ];
    let text: String =
        checked_stdout(runner, target, args.as_slice(), target.worktree.as_path()).await?;
    let mut commits: Vec<HistoryCommit> = Vec::new();
    for record in text.split('\u{001e}') {
        let trimmed: &str = match record.strip_prefix('\n') {
            Some(rest) => rest,
            None => record,
        };
        if trimmed.is_empty() {
            continue;
        }
        let mut fields = trimmed.split('\0');
        let oid: &str = fields.next().unwrap_or("");
        let parents: &str = fields.next().unwrap_or("");
        let message: &str = fields.next().unwrap_or("");
        let first_parent: &str = parents.split(' ').next().unwrap_or("");
        let parent: Option<String> = if first_parent.is_empty() {
            None
        } else {
            Some(first_parent.to_owned())
        };
        commits.push(HistoryCommit {
            oid: oid.to_owned(),
            parent,
            message: message.to_owned(),
        });
    }
    return Ok(commits);
}

/// What:
///  Report whether one commit is an ancestor of,
///  or equal to,
///  a ref.
/// Why:
///  Landed commits,
///  branch membership and remote containment turn the exit code into a boolean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAncestor({ repository, gitDir, oid, ref }): Promise<boolean>
/// ```
pub async fn is_ancestor<R>(
    runner: &R,
    target: &GitReadTarget,
    git_dir: Option<&Path>,
    oid: &str,
    reference: &str,
) -> Result<bool, String>
where
    R: RunningRealGit + ?Sized,
{
    let mut args: Vec<String> = Vec::new();
    if let Some(directory) = git_dir {
        args.push(format!("--git-dir={}", directory.display()));
    }
    args.push(String::from("merge-base"));
    args.push(String::from("--is-ancestor"));
    args.push(String::from(oid));
    args.push(String::from(reference));
    let outcome =
        process_outcome(runner, target, args.as_slice(), target.worktree.as_path()).await?;
    return Ok(outcome.exit_code == 0.0);
}

/// What:
///  List paths a commit changes against its first parent.
/// Why:
///  Landed scope checks compare the selected paths with these changed paths without rename detection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// changedPaths({ repository, commit }): Promise<readonly string[]>
/// ```
pub async fn changed_paths<R>(
    runner: &R,
    target: &GitReadTarget,
    commit: &HistoryCommit,
) -> Result<Vec<String>, String>
where
    R: RunningRealGit + ?Sized,
{
    let mut args: Vec<String> = Vec::new();
    args.push(String::from("diff-tree"));
    if commit.parent.is_none() {
        args.push(String::from("--root"));
    }
    args.push(String::from("--no-commit-id"));
    args.push(String::from("--name-only"));
    args.push(String::from("--no-renames"));
    args.push(String::from("-r"));
    args.push(String::from("-z"));
    if let Some(parent) = commit.parent.as_deref() {
        args.push(parent.to_owned());
    }
    args.push(commit.oid.clone());
    let text: String =
        checked_stdout(runner, target, args.as_slice(), target.worktree.as_path()).await?;
    let mut paths: Vec<String> = Vec::new();
    for path in text.split('\0') {
        if !path.is_empty() {
            paths.push(path.to_owned());
        }
    }
    return Ok(paths);
}

/// What:
///  List the first-parent chain from a newest commit back to an oldest commit,
///  inclusive.
/// Why:
///  Candidate preparation bases on the first-parent line bound merge probing to sixty-four entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// firstParentChain({ repository, newest, oldest }): Promise<readonly string[]>
/// ```
pub async fn first_parent_chain<R>(
    runner: &R,
    target: &GitReadTarget,
    newest: &str,
    oldest: &str,
) -> Result<Vec<String>, String>
where
    R: RunningRealGit + ?Sized,
{
    let args: Vec<String> = vec![
        String::from("rev-list"),
        String::from("--first-parent"),
        String::from("--max-count=64"),
        format!("{oldest}..{newest}"),
    ];
    let text: String =
        checked_stdout(runner, target, args.as_slice(), target.worktree.as_path()).await?;
    let mut chain: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if !line.is_empty() {
            chain.push(line.to_owned());
        }
    }
    chain.push(oldest.to_owned());
    return Ok(chain);
}

/// What:
///  Merge captured bytes onto the landed parent's bytes from one base with real Git.
/// Why:
///  A clean three-way merge is an acceptable landed content,
///  while a conflict is a normal answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mergeOnto({ repository, current, base, other }): Promise<Buffer | 'conflict'>
/// ```
pub async fn merge_onto<R>(
    runner: &R,
    target: &GitReadTarget,
    current: &[u8],
    base: &[u8],
    other: &[u8],
) -> Result<MergeOutcome, String>
where
    R: RunningRealGit + ?Sized,
{
    let parent: &Path = match target.worktree.parent() {
        Some(found) => found,
        None => target.worktree.as_path(),
    };
    let directory: TempDir = match Builder::new().prefix("merge-").tempdir_in(parent) {
        Ok(created) => created,
        Err(error) => return Err(error.to_string()),
    };
    let current_path: PathBuf = directory.path().join("current");
    let base_path: PathBuf = directory.path().join("base");
    let other_path: PathBuf = directory.path().join("other");
    if let Err(error) = std::fs::write(current_path.as_path(), current) {
        return Err(error.to_string());
    }
    if let Err(error) = std::fs::write(base_path.as_path(), base) {
        return Err(error.to_string());
    }
    if let Err(error) = std::fs::write(other_path.as_path(), other) {
        return Err(error.to_string());
    }
    let args: Vec<String> = vec![
        String::from("merge-file"),
        String::from("-p"),
        String::from("--quiet"),
        current_path.to_string_lossy().into_owned(),
        base_path.to_string_lossy().into_owned(),
        other_path.to_string_lossy().into_owned(),
    ];
    let outcome = process_outcome(runner, target, args.as_slice(), directory.path()).await?;
    let bytes: Vec<u8> = outcome.stdout.as_bytes().to_vec();
    if outcome.exit_code == 0.0 {
        return Ok(MergeOutcome::Merged(bytes));
    }
    return Ok(MergeOutcome::Conflict);
}

/// What:
///  Captured-fixture controls for real-Git history and tree reads.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_git_read_history_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_git_read_history_tests.rs"]
mod tests;

/// What:
///  Captured-fixture controls for the content state helper.
/// Why:
///  Keeps the pure state cases in their own sidecar test file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_git_read_state_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_git_read_state_tests.rs"]
mod state_tests;
