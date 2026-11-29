//! What:
//! The worktrees of the repository,
//! as `git worktree list --porcelain` reports them,
//! the lock file of each,
//! and the locks the toolchain judges what is shared by.
//! Why:
//! The cleanup of unnamed versions reads each worktree's lock,
//! the retirement of a manager install asks whether any of those locks still names it,
//! and the cleanup of old copies reads each worktree's link directories;
//! all three ask git the same question,
//! so the list of known locks is written once here and read by both of the first two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // worktrees.ts
//! export function listedWorktrees(runner: Runner, root: string): { directory: string; prunable: boolean }[]  // throws
//! export function worktreeLockFiles(runner: Runner, root: string): string[]  // throws
//! export function knownLocks(scope: Scope, runner: Runner, extra: string[]): KnownLocks  // throws
//! ```

/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this module uses from `super::runner`.
use super::runner::{
    RunOutcome,
    RunRequest,
    Runner,
};
/// Imports the scope whose kind decides whether the worktrees are read.
use super::scope::{
    Scope,
    ScopeKind,
};

/// One worktree `git worktree list --porcelain` reports.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListedWorktree {
    /// The worktree's directory as git prints it.
    pub directory: PathBuf,
    /// Whether git marks it `prunable` (its directory is gone and `git worktree prune` would drop it).
    pub prunable: bool,
}

/// What:
/// Every worktree of the repository at `root`,
/// as `git worktree list --porcelain` reports them.
/// Why:
/// The cleanup of unnamed versions reads each worktree's lock,
/// and the cleanup of old copies reads each worktree's link directories;
/// both ask git the same question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listedWorktrees(runner: Runner, root: string): { directory: string; prunable: boolean }[]  // throws
/// ```
pub fn listed_worktrees(
    runner: &dyn Runner,
    root: &Path,
) -> Result<Vec<ListedWorktree>, ToolchainError> {
    let request: RunRequest = RunRequest::new(
        "git",
        &[
            "-C",
            &root.to_string_lossy(),
            "worktree",
            "list",
            "--porcelain",
        ],
    );
    let outcome: RunOutcome = runner.run(&request);
    if !outcome.succeeded() {
        return Err(ToolchainError::failure(format!(
            "cannot list the repository's worktrees, so the locks and link directories of the other checkouts cannot be found: {}",
            outcome.failure_text()
        )));
    }
    let mut listed: Vec<ListedWorktree> = Vec::new();
    for block in outcome.stdout.split("\n\n") {
        let mut path: Option<&str> = None;
        let mut prunable: bool = false;
        for line in block.lines() {
            if let Some(found) = line.strip_prefix("worktree ") {
                path = Some(found);
            } else if line == "prunable" || line.starts_with("prunable ") {
                prunable = true;
            }
        }
        if let Some(directory) = path {
            listed.push(ListedWorktree {
                directory: PathBuf::from(directory),
                prunable,
            });
        }
    }
    return Ok(listed);
}

/// The worktree lock files `git worktree list --porcelain` reports for the repository at `root`.
/// A worktree whose directory is gone is skipped only when git marks it `prunable`;
/// otherwise (an unmounted disk,
/// say) the command refuses.
pub fn worktree_lock_files(
    runner: &dyn Runner,
    root: &Path,
) -> Result<Vec<PathBuf>, ToolchainError> {
    let listed: Vec<ListedWorktree> = listed_worktrees(runner, root)?;
    let mut files: Vec<PathBuf> = Vec::new();
    for worktree in listed {
        if !worktree.directory.is_dir() {
            if worktree.prunable {
                continue;
            }
            return Err(ToolchainError::failure(format!(
                "the worktree {} is listed by git but its directory is missing and not marked prunable, \
                 so its lock cannot be read; nothing was deleted. Mount it, run `git worktree prune` if it is gone, \
                 or name its lock with --lock",
                worktree.directory.display()
            )));
        }
        files.push(worktree.directory.join("toolchain.lock.json"));
    }
    return Ok(files);
}

/// What:
/// The locks a decision about what a scope shares with the rest of the machine reads:
/// the locks git reported,
/// and the files a caller named.
/// Why:
/// The two lists differ in what an absent file means.
/// A lock `git worktree list` reported may be gone by the time it is read,
/// so a missing one names none;
/// a lock named with `--lock` may not be missing,
/// because reading it as naming nothing would let a deletion take what it protects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KnownLocks = { discovered: string[]; explicit: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KnownLocks {
    /// This scope's own lock,
    /// then the lock of every worktree git reports.
    pub discovered: Vec<PathBuf>,
    /// Every lock a caller named,
    /// which may not be missing.
    pub explicit: Vec<PathBuf>,
}

/// What:
/// Every lock the toolchain root's cleanup and the retirement of a manager install judge an install by:
/// this scope's own lock,
/// the `toolchain.lock.json` of every worktree `git worktree list --porcelain` reports,
/// and each file given with `--lock`.
/// Why:
/// What a manager installs under its own home is one install for the whole account,
/// used by the machine-wide scope and by every checkout,
/// so only the same list of locks the version cleanup already reads can say whether it is still wanted.
/// A machine-wide scope has no worktrees to ask git about,
/// so only a repository scope reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function knownLocks(scope: Scope, runner: Runner, extra: string[]): KnownLocks  // throws
/// ```
pub fn known_locks(
    scope: &Scope,
    runner: &dyn Runner,
    extra_locks: &[PathBuf],
) -> Result<KnownLocks, ToolchainError> {
    let mut discovered: Vec<PathBuf> = vec![scope.lock_file.clone()];
    if scope.kind == ScopeKind::Repo {
        discovered.extend(worktree_lock_files(runner, &scope.root)?);
    }
    // What: the machine-wide scope's lock, which no `git worktree list` reports.
    // Why: it asks for the same account-wide installs this scope's rows do,
    //  so reading it is the one way a checkout learns that a row it dropped is still wanted;
    //  a lock that is not there names nothing, which is the state before anyone ran `--global`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (scope.otherScopeLock) discovered.push(scope.otherScopeLock);
    // ```
    if let Some(other) = &scope.other_scope_lock {
        discovered.push(other.clone());
    }
    return Ok(KnownLocks {
        discovered,
        explicit: extra_locks.to_vec(),
    });
}
