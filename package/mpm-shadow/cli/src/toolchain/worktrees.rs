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
//! A lock this run cannot read is not an error:
//! it is a lock that says nothing either way,
//! so it is carried out with the words a person needs and nothing that depended on it is removed
//! (the second-pass read of `0.2.7-alpha.25`,
//! F1).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // worktrees.ts
//! export function listedWorktrees(runner: Runner, root: string): { directory: string; prunable: boolean }[]  // throws
//! export function worktreeLockFiles(runner: Runner, root: string): { files: string[]; unreadable: UnreadableLock[] }  // throws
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
/// One known lock a run could not read,
/// with what is wrong with it and what a person does about it.
/// Why:
/// A lock that cannot be read names nothing,
/// and a lock read as naming nothing is a lock that protects nothing:
/// so a run that meets one keeps every install the lock might have asked for,
/// and the sentence about each has to name the file,
/// the state and a remedy that works for that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnreadableLock = { file: string; state: string; remedy: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnreadableLock {
    /// The lock the run could not read,
    /// or the checkout whose lock it could not even name.
    pub file: PathBuf,
    /// What is wrong with it,
    /// as a clause that reads after the file's path
    /// (`is not JSON: expected value at line 1 column 1`).
    pub state: String,
    /// What a person does about it,
    /// as a clause that names a command or an edit that works for this state.
    pub remedy: String,
}

/// The methods of `UnreadableLock`.
impl UnreadableLock {
    /// What:
    /// The whole thing in one line,
    /// for a command that refuses rather than carries on.
    /// Why:
    /// `prune --toolchain` deletes version directories and keeps its refusal,
    /// so it needs the same words with the outcome it had.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refusal(): string
    /// ```
    pub fn refusal(&self) -> String {
        return format!(
            "the lock {} {}, so nothing was deleted; {}",
            self.file.display(),
            self.state,
            self.remedy
        );
    }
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

/// What:
/// The worktree lock files `git worktree list --porcelain` reports for the repository at `root`,
/// and the entries whose lock the run could not even name.
/// Why:
/// A lock behind a directory that is there is read by whoever needs it and refused there if it is not a lock;
/// a worktree whose directory is gone cannot be read at all,
/// and whether git would prune that entry decides nothing about whether the checkout still wants what its lock asks for:
/// an unmounted disk looks exactly like a deleted folder to `git worktree list`.
/// So the entry is carried out as a lock nobody could read,
/// and the run keeps what it might have asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function worktreeLockFiles(runner, root): { files: string[]; unreadable: UnreadableLock[] }  // throws
/// ```
pub fn worktree_lock_files(
    runner: &dyn Runner,
    root: &Path,
) -> Result<(Vec<PathBuf>, Vec<UnreadableLock>), ToolchainError> {
    let listed: Vec<ListedWorktree> = listed_worktrees(runner, root)?;
    let mut files: Vec<PathBuf> = Vec::new();
    let mut unreadable: Vec<UnreadableLock> = Vec::new();
    for worktree in listed {
        let lock: PathBuf = worktree.directory.join("toolchain.lock.json");
        // What: the entry of a worktree git marks prunable while its directory is still there.
        // Why: git calls an entry prunable when the `.git` file the entry points at is gone, and that is exactly what
        //  an unmounted disk (a ZFS clone whose disk is not mounted, on this machine) and a directory a person
        //  emptied leave behind; reading the missing lock there as a lock that declares nothing removed the installs
        //  only that worktree's lock names (the second-pass read of `0.2.7-alpha.26`, M3). The two states cannot be
        //  told apart from here, so both keep what the lock may name and the line says which two they are.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (worktree.directory.isDir() && worktree.prunable) { ...unreadable...; continue; }
        // ```
        if worktree.directory.is_dir() && worktree.prunable {
            // What: the state, which says the directory is there and is not a checkout any more.
            // Why: a person reading it has to see that the disk may simply not be mounted, or that the worktree was
            //  emptied, and that this run kept everything either way.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = `is behind the worktree ${dir}, which git lists and marks prunable while its directory is still there (an empty directory is what an unmounted disk and a worktree a person emptied both leave), so it cannot be read`;
            // ```
            let state: String = format!(
                "is behind the worktree {}, which git lists and marks prunable while its directory is still there \
                 (an empty directory is what an unmounted disk and a worktree a person emptied both leave), so it \
                 cannot be read",
                worktree.directory.display()
            );
            unreadable.push(UnreadableLock {
                file: lock,
                state,
                remedy: "mount that disk if the worktree is on one, or run `git worktree prune` if it is gone"
                    .to_string(),
            });
            continue;
        }
        if !worktree.directory.is_dir() {
            // What: the entry git reports whose directory is not there, in one of the two states git knows.
            // Why: a locked entry is waiting for a disk to come back, and `git worktree prune` leaves it alone;
            //  an unlocked one is a checkout git would prune, and it could equally be on a disk that is not mounted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = worktree.prunable
            //   ? 'is in a worktree git would prune, whose directory is missing, so it cannot be read'
            //   : 'is in a worktree git lists and its directory is missing, so it cannot be read';
            // ```
            let state: String = if worktree.prunable {
                format!(
                    "is behind the worktree {}, whose directory is missing (git marks the entry prunable)",
                    worktree.directory.display()
                )
            } else {
                format!(
                    "is behind the worktree {}, which git lists, is locked and whose directory is missing",
                    worktree.directory.display()
                )
            };
            // What: the remedy for each of the two states, which are not the same command.
            // Why: `git worktree prune` does nothing to a locked entry, so naming it there would send a person in a circle;
            //  a prunable entry is cleared by prune, and a missing directory that is locked is cleared by unlock and remove.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const remedy = worktree.prunable
            //   ? `mount that disk if the worktree is on one, or run \`git worktree prune\` if it is gone`
            //   : `mount that disk if the worktree is on one, or run \`git worktree unlock ${dir}\` and then \`git worktree remove ${dir}\` if it is gone`;
            // ```
            let remedy: String = if worktree.prunable {
                "mount that disk if the worktree is on one, or run `git worktree prune` if it is gone".to_string()
            } else {
                format!(
                    "mount that disk if the worktree is on one, or run `git worktree unlock {}` and then \
                     `git worktree remove {}` if it is gone",
                    worktree.directory.display(),
                    worktree.directory.display()
                )
            };
            unreadable.push(UnreadableLock {
                file: lock,
                state,
                remedy,
            });
            continue;
        }
        files.push(lock);
    }
    return Ok((files, unreadable));
}

/// What:
/// The locks a decision about what a scope shares with the rest of the machine reads:
/// the locks git reported,
/// the files a caller named,
/// and the ones the run could not name at all.
/// Why:
/// The lists differ in what an absent file means.
/// A lock `git worktree list` reported may be gone by the time it is read,
/// so a missing one names none;
/// a lock named with `--lock` may not be missing,
/// because reading it as naming nothing would let a deletion take what it protects.
/// A lock behind a directory that is gone names nothing either way,
/// which is why it travels in `unreadable` and not in `discovered`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KnownLocks = { discovered: string[]; explicit: string[]; unreadable: UnreadableLock[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KnownLocks {
    /// This scope's own lock,
    /// then the lock of every worktree git reports.
    pub discovered: Vec<PathBuf>,
    /// Every lock a caller named,
    /// which may not be missing.
    pub explicit: Vec<PathBuf>,
    /// Every lock the run could not even name,
    /// with the words about it.
    pub unreadable: Vec<UnreadableLock>,
}

/// What:
/// Every lock the toolchain root's cleanup and the retirement of a manager install judge an install by:
/// this scope's own lock,
/// the `toolchain.lock.json` of every worktree `git worktree list --porcelain` reports,
/// each file given with `--lock`,
/// and the ones the run could not name.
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
    let mut unreadable: Vec<UnreadableLock> = Vec::new();
    if scope.kind == ScopeKind::Repo {
        match worktree_lock_files(runner, &scope.root) {
            Ok((files, could_not_name)) => {
                discovered.extend(files);
                unreadable.extend(could_not_name);
            }
            // What: a `git` that cannot list the worktrees leaves every other checkout's lock unnamed.
            // Why: the checkouts exist and this run cannot see them,
            //  so what it would otherwise remove on their silence stays, and the words say which command to run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Err(error) => unreadable.push({ file: scope.root, state: `is no checkout git can list (${error.message})`, remedy: '...' });
            // ```
            Err(error) => unreadable.push(UnreadableLock {
                file: scope.root.clone(),
                // What: git's own words with their line breaks collapsed, because the sentence is one line.
                // Why: git writes a second line about the filesystem boundary, and a report line that breaks in the
                //  middle reads as a fault in the tool.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const said = error.message.split(/\s+/).filter(Boolean).join(' ');
                // ```
                state: format!(
                    "names no checkout whose worktrees git can list: it said {:?}",
                    error.message.split_whitespace().collect::<Vec<&str>>().join(" ")
                ),
                remedy: "run `git -C <the checkout> worktree list --porcelain` and fix what it reports".to_string(),
            }),
        }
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
        unreadable,
    });
}
