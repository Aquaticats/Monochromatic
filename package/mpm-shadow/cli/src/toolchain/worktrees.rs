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

/// Imports `fs` from `std`,
/// which asks a path's own metadata without following a symbolic link.
use std::fs;
/// Imports the error type a read hands back,
/// so the state of a lock that is there can quote it.
use std::io::Error;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// The record of the locks a run of this tool has read,
/// which is the only witness for a lock whose folder it cannot reach.
mod the_locks_this_tool_has_read;
/// What a missing machine-wide lock means,
/// and the line a person reads when the run may not rest on it.
mod the_machine_wide_lock_that_is_not_there;
/// What this process's mount table says is mounted now.
mod the_mounts_this_process_sees;

/// Imports what the machine-wide lock's absence means,
/// so the list of known locks asks its one question in one place.
use self::the_machine_wide_lock_that_is_not_there::{
    TheFolderAbove,
    the_folder_above,
    the_word_for_the_scope,
};
/// Re-exports that this run read the machine-wide lock,
/// which the two verbs that remove write down for a later run.
pub use self::the_machine_wide_lock_that_is_not_there::record_that_this_run_read_the_machine_wide_lock;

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
    /// Whether git marks it `prunable` (the `.git` file the entry points at is gone and `git worktree prune` would
    /// drop it,
    /// unless the entry is locked).
    pub prunable: bool,
    /// Whether the entry is locked,
    /// which is what a managed clone's registration is from its first moment and what a person's worktree is not.
    pub locked: bool,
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
        let mut locked: bool = false;
        for line in block.lines() {
            if let Some(found) = line.strip_prefix("worktree ") {
                path = Some(found);
            } else if line == "prunable" || line.starts_with("prunable ") {
                prunable = true;
            } else if line == "locked" || line.starts_with("locked ") {
                locked = true;
            }
        }
        if let Some(directory) = path {
            listed.push(ListedWorktree {
                directory: PathBuf::from(directory),
                prunable,
                locked,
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
/// A registration git lists as locked whose lock file is not there is that same kind of state:
/// a managed clone that is not mounted is locked from its first moment and its lock is inside the clone,
/// so the slot holds the `.git` file alone.
/// So each of those is carried out as a lock nobody could read,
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
        // What: a lock that is there is handed to the reader, whatever state git reports the entry in.
        // Why: the states below are about a lock the run cannot read; a file that is there can be read and says what
        //  it asks for, and a run that refused it under the words "cannot be read" sent a person to repair a lock
        //  nothing was wrong with (the second-pass read of `0.2.7-alpha.27`, L6). `symlink_metadata` is what "there"
        //  means here: a lock that is a dangling link or a directory is a state for the reader to name, never an
        //  absence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lock.symlinkMetadata().isOk()) { files.push(lock); continue; }
        // ```
        if lock.symlink_metadata().is_ok() {
            files.push(lock);
            continue;
        }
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
            // What: the state, which says what git's own mark means and what the directory may hold.
            // Why: git calls an entry prunable when the `.git` file the registration points at is gone, and that says
            //  nothing about what else the directory holds: a disk that is not mounted leaves an empty one, a person's
            //  worktree keeps its files, and this machine's own prunable entry holds 50 of them. A line that called all
            //  three an empty directory described a state the tool never read (F3 of the second-pass read of
            //  `0.2.7-alpha.29`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = `is behind the worktree ${dir}, which git lists and marks prunable while its directory is still there (the `.git` file the registration points at is gone, which is what a disk that is not mounted and a worktree a person removed the files of both leave), so it cannot be read`;
            // ```
            let state: String = format!(
                "is behind the worktree {}, which git lists and marks prunable while its directory is still there \
                 (the `.git` file the registration points at is gone, which is what a disk that is not mounted and a \
                 worktree a person removed the files of both leave), so it cannot be read",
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
        // What: the locked registration whose directory is there and whose lock file is not.
        // Why: a managed clone that is not mounted is one of the states here: the wrapper registers it locked from
        //  its first moment (`package/git-policy/cli/SPEC.md`, "the design registers a slot locked from its first
        //  moment") and the clone's own `toolchain.lock.json` lives inside the clone, so the slot shows only the
        //  `.git` file git wrote (`SPEC.md`, "while the clone is unmounted"). git marks no locked entry prunable (a
        //  probe of git 2.56.1 printed `locked managed clone` and no `prunable` for every one of those states), so
        //  the prunable branch above never saw it, and the missing lock was read as one that names nothing (the
        //  second-pass read of `0.2.7-alpha.27`, H1). The lock of a managed clone is therefore a lock this run could
        //  not read, and the run keeps what it may name. A worktree a person locked is the same state to git, and
        //  this round tells the two apart by what the slot holds (the second-pass read of `0.2.7-alpha.28`, L2).
        //```ts
        // if (worktree.locked) { ...unreadable...; continue; }
        // ```
        if worktree.locked {
            // What: the names inside the slot, which is what tells a clone that is not mounted from a mount point
            //  whose disk is not there and from a worktree a person locked whose files are all there,
            //  or the reason this run could not list the slot at all.
            // Why: the three listed shapes need three sentences and three remedies, and a slot that cannot be listed
            //  is a fourth state: reading it as an empty folder told a person their locked worktree with all its files
            //  held nothing, and the remedy it printed dropped the registration of a checkout that still had its files
            //  (F3 of the second-pass read of `0.2.7-alpha.29`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const held = readDirNames(dir);  // { kind: 'names', names } or { kind: 'cannot-be-listed', why }
            // const named = held.kind === 'names' ? held.names : [];
            // const onlyGitFile = named.length > 0 && named.every((name) => name === '.git');
            // const empty = named.length === 0;
            // ```
            let held: Result<Vec<std::ffi::OsString>, String> = the_names_in_a_directory(&worktree.directory);
            let named: &[std::ffi::OsString] = match &held {
                Ok(names) => names,
                Err(_) => &[],
            };
            let only_the_git_file: bool = !named.is_empty() && named.iter().all(|name| return name == ".git");
            let empty: bool = named.is_empty();
            // What: the state and the remedy for each of the three shapes a locked slot can have, chosen once.
            // Why: a person reading the line has to know which state their worktree is in, because the command that
            //  works there is the one for that state and each of the others is refused by git (the second-pass read
            //  of `0.2.7-alpha.28`, L1 and L2).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [what, remedy] = onlyGitFile
            //   ? [`the slot holds only the `.git` file git wrote in it, which is what a managed clone that is not mounted keeps`,
            //      `mount that disk if the worktree is on one, or run \`git worktree unlock ${dir}\` and then \`git worktree remove --force ${dir}\` if the clone is not coming back`]
            //   : empty
            //     ? [`the directory is there and holds nothing, which is what an unmounted disk and a worktree a person emptied both leave`,
            //        `mount that disk if the worktree is on one, or run \`git worktree unlock ${dir}\` and then \`git worktree prune\` if it is gone (prune drops the registration and leaves the directory)`]
            //     : [`its files are there and its commit holds no \`toolchain.lock.json\`, which is what a worktree a person locked on an older commit looks like`,
            //        `mount that disk if the worktree is on one, or run \`git worktree unlock ${dir}\`, which ends this keep: a checkout with no lock file names nothing, and that worktree's next install puts back what it wants`];
            // ```
            let (what_the_slot_shows, remedy): (String, String) = if let Err(why) = &held {
                (
                    format!(
                        "the slot is there and this run cannot list it ({why}), so whether a lock is in it cannot be \
                         told"
                    ),
                    format!(
                        "check that this account may list {}, then run the command again",
                        worktree.directory.display()
                    ),
                )
            } else if only_the_git_file {
                (
                    "the slot holds only the `.git` file git wrote in it, which is what a managed clone that is not \
                     mounted keeps"
                        .to_string(),
                    format!(
                        "mount that disk if the worktree is on one, or run `git worktree unlock {}` and then \
                         `git worktree remove --force {}` if the clone is not coming back",
                        worktree.directory.display(),
                        worktree.directory.display()
                    ),
                )
            } else if empty {
                (
                    "the directory is there and holds nothing, which is what an unmounted disk and a worktree a \
                     person emptied both leave"
                        .to_string(),
                    format!(
                        "mount that disk if the worktree is on one, or run `git worktree unlock {}` and then \
                         `git worktree prune` if it is gone (prune drops the registration and leaves the directory)",
                        worktree.directory.display()
                    ),
                )
            } else {
                (
                    "its files are there and its commit holds no `toolchain.lock.json`, which is what a worktree a \
                     person locked on an older commit looks like"
                        .to_string(),
                    format!(
                        "mount that disk if the worktree is on one, or run `git worktree unlock {}`, which ends this \
                         keep: a checkout with no lock file names nothing, and that worktree's next install puts \
                         back what it wants",
                        worktree.directory.display()
                    ),
                )
            };
            let state: String = format!(
                "is behind the worktree {}, which git lists as locked and whose toolchain.lock.json is not there \
                 ({}), so it cannot be read",
                worktree.directory.display(),
                what_the_slot_shows
            );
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
/// The names inside `directory`,
/// or the reason this run could not list it.
/// Why:
/// The names are what tells the slot of a locked registration from a checkout a person locked:
/// a clone that is not mounted keeps the `.git` file git wrote and nothing else,
/// a mount point whose disk is not there holds nothing,
/// and a worktree a person locked holds the files its commit tracks.
/// "It cannot be listed" is a fourth answer and not an empty folder:
/// a slot this run may not see into keeps what the lock may name,
/// and a line that called it empty sent a person to a command that dropped the registration of a live worktree
/// (F3 of the second-pass read of `0.2.7-alpha.29`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNamesInADirectory(directory: string): { kind: 'names'; names: string[] } | { kind: 'cannot-be-listed'; why: string } {
///   try { return { kind: 'names', names: readdirSync(directory) }; } catch (error) { return { kind: 'cannot-be-listed', why: `${error}` }; }
/// }
/// ```
fn the_names_in_a_directory(directory: &Path) -> Result<Vec<std::ffi::OsString>, String> {
    // What: the directory's own entries, or the system's own words for why they are not this run's to read.
    // Why: the two answers are different states, and only one of them is a slot a person sees as empty.
    let listed: fs::ReadDir = match fs::read_dir(directory) {
        Ok(listed) => listed,
        Err(error) => return Err(format!("{error}")),
    };
    let mut names: Vec<std::ffi::OsString> = Vec::new();
    for entry in listed.flatten() {
        names.push(entry.file_name());
    }
    return Ok(names);
}

/// What:
/// The words for a lock path that is there and whose bytes could not be read because the read said "no such file",
/// or nothing when the path itself is not there.
/// Why:
/// Reading through a symbolic link whose target is missing reports "no such file or directory",
/// which is the answer an
/// absent file gives too,
/// and the two states are not the same:
/// a lock that is not there names nothing,
/// while a lock
/// that is there and cannot be read through may name any install,
/// so the run keeps what it may ask for
/// (the second-pass read of `0.2.7-alpha.28`,
/// M1).
/// `symlink_metadata` is what tells them apart,
/// because it asks about the path itself and never follows the link.
/// The same mistake one folder up is the second state named here:
/// a folder above the lock that is a link whose target is gone answers "no such file or directory" for a lock that
/// may name any install,
/// and a person reading the line has to be told where the link points to put its target back
/// (F1 and F4 of the second-pass read of `0.2.7-alpha.29`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStateOfALockThatIsThereAndCannotBeReadThrough(file: string, error: Error): string | undefined {
///   const metadata = lstatSync(file);  // undefined when the path itself is not there
///   if (metadata && metadata.isSymbolicLink()) return `is a symbolic link whose target ${readlink(file)} is not there, so the lock it points at cannot be read`;
///   if (metadata) return `is there and cannot be read (${error.message})`;
///   const above = theFolderAbove(file);  // the deepest folder that is there
///   if (above.kind === 'link-to-nothing') return `is behind ${above.link}, which is a symbolic link whose target ${above.target} is not there, so the lock behind it cannot be read`;
///   return undefined;
/// }
/// ```
pub fn the_state_of_a_lock_that_is_there_and_cannot_be_read_through(
    file: &Path,
    error: &Error,
) -> Option<String> {
    // The path's own metadata, which is an error only when the path itself is not there (or cannot be reached).
    let metadata: fs::Metadata = match fs::symlink_metadata(file) {
        Ok(found) => found,
        // What: the state of a path whose own metadata says it is not there.
        // Why: the answer is not always "absent": a folder above the lock can be a link whose target is gone, which is
        //  the state a disk that is not mounted and a folder a person moved both leave.
        Err(_) => {
            let above: TheFolderAbove = the_folder_above(file);
            return match above {
                TheFolderAbove::LinkToNothing {
                    link,
                    target,
                } => Some(format!(
                    "is behind {}, which is a symbolic link whose target {} is not there, so the lock behind it \
                     cannot be read",
                    link.display(),
                    target.display()
                )),
                _ => None,
            };
        }
    };
    if metadata.file_type().is_symlink() {
        // What: what the link says it points at, so the line tells a person what to put back.
        // Why: "check where the link points" without the target sent its reader to `readlink` to learn what the line
        //  already knew (F4 of the second-pass read of `0.2.7-alpha.29`).
        let target: PathBuf = fs::read_link(file).unwrap_or_else(|_| return file.to_path_buf());
        return Some(format!(
            "is a symbolic link whose target {} is not there, so the lock it points at cannot be read",
            target.display()
        ));
    }
    return Some(format!("is there and cannot be read ({error})"));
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
    //  That second sentence is true only of a lock that is really not there:
    //  the folder above it can be a link to nothing, a folder this account cannot list, or a mount point whose file
    //  system is away, and each answers the same absence for a lock that may name any install,
    //  so the absence is asked about before it is read as naming nothing
    //  (F1 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (scope.otherScopeLock) {
    //   discovered.push(scope.otherScopeLock);
    //   if (!symlinkMetadataOk(scope.otherScopeLock)) { const word = theWordForTheScope(scope); if (word) unreadable.push(word); }
    // }
    // ```
    if let Some(other) = &scope.other_scope_lock {
        discovered.push(other.clone());
        // What: whether that path can be reached at all, without following a link.
        // Why: a path whose own metadata fails is the one state this rule decides, and a path the reader names (a link,
        //  a folder this account may not search) is left to the reader so one state does not earn two lines.
        if other.symlink_metadata().is_err()
            && let Some(word) = the_word_for_the_scope(scope)
        {
            unreadable.push(word);
        }
    }
    return Ok(KnownLocks {
        discovered,
        explicit: extra_locks.to_vec(),
        unreadable,
    });
}
