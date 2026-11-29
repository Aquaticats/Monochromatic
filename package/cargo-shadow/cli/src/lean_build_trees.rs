//! What:
//! The trees of a host Cargo build base:
//! how to list them in both layouts,
//! find the profile directories inside one,
//! tell when anything in one was last written,
//! and tell which workspace it was built for.
//! Why:
//! Mechanism C collects whole trees whose workspace is gone and that have been idle,
//! and each of those facts comes from here.
//! A folder this pass could not list is answered as a folder it did not read,
//! never as a folder that holds no files:
//! a removal is decided by the leads every file of a tree was read for,
//! and a listing that failed leaves files nobody weighed
//! (Medium 1 of the alpha.22 read).
//! A tree has a ledger file when the shadow keyed it (`lean_keyed_folder.rs`).
//! A tree from before that has none,
//! so a lead is read from the prerequisites the rules of its dependency-information files list
//! that name a source outside the tree,
//! the build base,
//! the registry,
//! git and toolchain directories:
//! a rule's head names an output the build wrote and never a source a tree was built from,
//! a prerequisite under the build base is another build output and not a source either,
//! a lead is not ownership,
//! and such a tree is judged on idleness as well.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function listTrees(base: string): Tree[]
//! ```

/// Files and directories.
use std::{
    fs,
    io,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
};

/// The deadline of walks and the lock file name.
use crate::lean_identity::{
    Deadline,
    missing,
};
/// The ledger and the keyed directory name.
use crate::lean_keyed_folder::{
    KEYED_DIRECTORY,
    read_ledger,
    workspace_key,
};
/// Imports the names this file uses from `crate::lean_lock_probe`.
use crate::lean_lock_probe::LOCK_FILE_NAMES;
/// Named reads of paths and text.
use crate::lean_text::{
    all_hex,
    is_directory,
    name_of,
};

/// The dependency information a lead is read from.
mod dependency_information;
/// The source scopes a lead is read with.
mod source_scopes;

/// Re-exports the size of the read a lead is taken from.
pub use self::dependency_information::DEPENDENCY_FILE_BYTES;
/// Imports the two readers a tree's workspace is found with.
use self::dependency_information::{
    lead_files,
    leads_in,
};
/// Re-exports where a tree's sources can lie.
pub use self::source_scopes::SourceScopes;

/// Directory names inside a profile directory,
/// never entered when looking for profile directories.
const INSIDE_PROFILE: [&str; 5] = ["build", "deps", "incremental", ".fingerprint", "examples"];

/// How deep below a tree its profile directories can be (`<triple>/debug`,
/// `dylint/debug`).
const PROFILE_DEPTH: usize = 3;

/// Which layout a tree is in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TreeKind {
    /// `<base>/<xx>/<hex>`,
    /// made by Cargo's own template.
    Legacy,
    /// `<base>/toolchain/<toolchain>/<xx>/<hex>`,
    /// made by the shadow.
    Keyed(
        /// The toolchain name.
        String,
    ),
}

/// One tree of the base.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tree {
    /// Where it is.
    pub path: PathBuf,
    /// Its layout.
    pub kind: TreeKind,
}

/// The workspace a tree was built for,
/// as far as is known.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Workspace {
    /// Named by the ledger the shadow left.
    Known(
        /// The workspace root.
        PathBuf,
    ),
    /// A source file a rule of the tree's dependency information lists as a prerequisite,
    /// which is a lead and not proof.
    Lead {
        /// The source file the rule lists.
        source: PathBuf,
        /// The file whose rule lists it,
        /// which names the tree it was copied from when the tree was copied.
        file: PathBuf,
        /// Whether the files that were read list a prerequisite as a path that is not absolute.
        /// Why it is carried:
        /// the reader cannot resolve such a path, so it names no lead,
        /// and a tree removed on a gone absolute lead while its own sources sit behind these is the asymmetry an owner has to weigh.
        lists_relative_prerequisites: bool,
    },
    /// Nothing identifies it.
    Unidentified,
    /// Its dependency information could not be read whole,
    /// so no lead of it was weighed.
    Unread {
        /// The file that was not read.
        file: PathBuf,
        /// Why it was not read.
        why: String,
    },
    /// A folder of it could not be listed,
    /// so the files it holds were never weighed.
    UnreadFolder {
        /// The folder that was not listed.
        folder: PathBuf,
        /// Why it was not listed.
        why: String,
    },
}

/// A folder this pass could not list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NotRead {
    /// The folder that was not listed.
    pub folder: PathBuf,
    /// Why it was not listed.
    pub why: String,
}

/// What:
/// `pub(super) fn directories_of(path: &Path) -> Vec<PathBuf>` lists the subdirectories of a directory,
/// sorted.
/// Why:
/// The listing of both layouts uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directoriesOf = (path: string): string[] => readdirSync(path, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => join(path, e.name)).sort();
/// ```
pub(super) fn directories_of(path: &Path) -> Vec<PathBuf> {
    return directories_read(path).unwrap_or_default();
}

/// What:
/// `pub(super) fn entries_of(directory: &Path) -> Result<Vec<fs::DirEntry>, NotRead>` lists one directory,
/// and answers a folder it could not list rather than an empty one.
/// Why:
/// A listing that fails is not a directory that holds nothing:
/// the files this pass never saw are exactly the files whose leads were never weighed,
/// and a folder this user may not read,
/// a read error,
/// and a listing that fails part of the way all leave files behind the failure.
/// Only the file system's own `NotFound` is an empty answer,
/// because a folder that is gone holds no files whose lead could keep the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entriesOf = (directory: string): DirEntry[] => { try { return [...readdirSync(directory, { withFileTypes: true })]; } catch (error) { if (error.code === 'ENOENT') return []; throw error; } };
/// ```
pub(super) fn entries_of(directory: &Path) -> Result<Vec<fs::DirEntry>, NotRead> {
    let entries: fs::ReadDir = match fs::read_dir(directory) {
        Ok(found) => found,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(NotRead {
                folder: directory.to_path_buf(),
                why: format!("it could not be listed: {error}"),
            });
        }
    };
    // What: `crate::failpoints::listing_that_fails_at(directory)` is the entry a control armed as the one this listing refuses.
    // Why: a listing that fails part of the way cannot be produced from outside a test build, and a control has to know which files
    // were read before the failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = listingThatFailsAt(directory);
    // ```
    #[cfg(test)]
    let refused: Option<std::ffi::OsString> = crate::failpoints::listing_that_fails_at(directory);
    #[cfg(not(test))]
    let refused: Option<std::ffi::OsString> = None;
    let mut found: Vec<fs::DirEntry> = Vec::new();
    for entry in entries {
        let entry: fs::DirEntry = match entry {
            Ok(read) => read,
            Err(error) => {
                return Err(NotRead {
                    folder: directory.to_path_buf(),
                    why: format!(
                        "listing it failed after {} entr(ies): {error}",
                        found.len()
                    ),
                });
            }
        };
        if let Some(name) = &refused
            && entry.file_name() == *name
        {
            return Err(NotRead {
                folder: directory.to_path_buf(),
                why: format!(
                    "listing it failed at {}: the entries after it were never read",
                    name.to_string_lossy()
                ),
            });
        }
        found.push(entry);
    }
    return Ok(found);
}

/// What:
/// `fn directories_read(directory: &Path) -> Result<Vec<PathBuf>, NotRead>` lists the subdirectories of a directory,
/// sorted,
/// and answers a folder it could not list.
/// Why:
/// Both layouts and the profile walk read subdirectories,
/// and a folder one of them could not list must keep the tree rather than read as empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directoriesRead = (directory: string): string[] => entriesOf(directory).filter((e) => e.isDirectory()).map((e) => join(directory, e.name)).sort();
/// ```
pub(super) fn directories_read(directory: &Path) -> Result<Vec<PathBuf>, NotRead> {
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in entries_of(directory)? {
        if is_directory(&entry) {
            found.push(entry.path());
        }
    }
    found.sort();
    return Ok(found);
}

/// What:
/// `pub fn list_trees(base: &Path) -> Vec<Tree>` lists every tree under a build base in both layouts.
/// Why:
/// The shard directories (two characters) and the keyed directory are the only children it reads;
/// the trash directory and anything else is not a tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listTrees(base: string): Tree[]
/// ```
pub fn list_trees(base: &Path) -> Vec<Tree> {
    let mut trees: Vec<Tree> = Vec::new();
    for child in directories_of(base) {
        let name: String = name_of(&child);
        if name == KEYED_DIRECTORY {
            for toolchain in directories_of(&child) {
                let toolchain_name: String = name_of(&toolchain);
                for shard in directories_of(&toolchain) {
                    for tree in directories_of(&shard) {
                        trees.push(Tree {
                            path: tree,
                            kind: TreeKind::Keyed(toolchain_name.clone()),
                        });
                    }
                }
            }
        } else if name.len() == 2 && all_hex(&name) {
            for tree in directories_of(&child) {
                trees.push(Tree {
                    path: tree,
                    kind: TreeKind::Legacy,
                });
            }
        }
    }
    return trees;
}

/// What:
/// `fn holds_a_profile_marker(directory: &Path) -> bool` says whether a directory holds one of the directories Cargo writes inside
/// a profile directory.
/// Why:
/// A profile directory is found by its lock file, and one whose lock file is not there was invisible to the lock, to the idle figure
/// and to the process scan, so a build writing into it could be removed
/// (Low 4 of the alpha.21 read).
/// `build`, `deps`, `incremental`, `.fingerprint` and `examples` are the five directories `cargo` makes in a profile directory and in
/// nothing above one, so their presence is what a profile directory is even when its lock file is not there
/// (Low 1 of the alpha.22 read, where this said four and left `examples` without a control).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAProfileMarker = (directory: string): boolean => ['build', 'deps', 'incremental', '.fingerprint', 'examples'].some((name) => isDirectory(join(directory, name)));
/// ```
fn holds_a_profile_marker(directory: &Path) -> bool {
    for name in INSIDE_PROFILE {
        if directory.join(name).is_dir() {
            return true;
        }
    }
    return false;
}

/// What:
/// `pub fn profile_dirs_of(tree: &Path) -> Vec<PathBuf>` finds the profile directories of a tree:
/// the directories that hold a Cargo lock file or one of the directories Cargo writes inside a profile directory.
/// Why:
/// They are what the locks are taken on and where idleness is read.
/// A directory with no lock file is still a profile directory, and the guard answers that it cannot be shown quiescent
/// (`LockOutcome::NoLockFile`), so the tree is kept rather than removed under a running build,
/// and a dry run says the same sentence (`profile_without_a_lock_file`).
/// The walk stops at a profile directory and never enters its working directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function profileDirsOf(tree: string): string[]
/// ```
pub fn profile_dirs_of(tree: &Path) -> Vec<PathBuf> {
    return profile_dirs_read(tree).unwrap_or_default();
}

/// What:
/// `pub fn profile_dirs_read(tree: &Path) -> Result<Vec<PathBuf>, NotRead>` finds the profile directories of a tree,
/// and answers a folder it could not list or a profile directory below the depth the walk enters.
/// Why:
/// A profile directory whose folder cannot be listed holds files no one weighed,
/// and one below `PROFILE_DEPTH` is never entered at all,
/// so a tree with either is a tree this pass did not read whole
/// (Medium 1 of the alpha.22 read).
/// The walk asks the child directories of every directory it stops at,
/// so a profile directory one level below the bound is found and named rather than missed.
/// A profile directory more than one level below the bound is still not seen,
/// and nothing on this account's base has one:
/// Cargo writes a profile directory one or two levels under the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function profileDirsRead(tree: string): string[] | NotRead
/// ```
pub fn profile_dirs_read(tree: &Path) -> Result<Vec<PathBuf>, NotRead> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut at_the_bound: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = vec![(tree.to_path_buf(), 0)];
    while let Some((directory, depth)) = stack.pop() {
        if depth > 0 && (has_a_lock_file(&directory) || holds_a_profile_marker(&directory)) {
            found.push(directory);
            continue;
        }
        if depth >= PROFILE_DEPTH {
            at_the_bound.push(directory);
            continue;
        }
        for child in directories_read(&directory)? {
            let name: String = name_of(&child);
            if depth > 0 && INSIDE_PROFILE.contains(&name.as_str()) {
                continue;
            }
            stack.push((child, depth + 1));
        }
    }
    // What: a directory one level below the bound that holds a lock file or a profile marker is a profile directory this walk
    // never entered, and the tree is answered as a folder it did not read.
    // Why: the tree would otherwise be judged on the leads of the profile directories it did find, and this one's files were never
    // weighed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of atTheBound) { for (const child of directoriesRead(directory) ?? []) { if (holdsALock(child) || holdsAProfileMarker(child)) return { notRead: { folder: child, why: 'it is a profile directory deeper than the walk enters' } }; } }
    // ```
    for directory in at_the_bound {
        for child in directories_read(&directory)? {
            if has_a_lock_file(&child) || holds_a_profile_marker(&child) {
                return Err(NotRead {
                    folder: child.clone(),
                    why: format!(
                        "it is a profile directory deeper than the {PROFILE_DEPTH} levels this walk enters, so the files in it were never read"
                    ),
                });
            }
        }
    }
    found.sort();
    return Ok(found);
}

/// What:
/// `pub fn profile_without_a_lock_file(tree: &Path) -> Option<PathBuf>` is a profile directory of the tree that holds no Cargo lock
/// file,
/// and nothing when every one of them does.
/// Why:
/// Such a directory cannot be locked, so no real pass removes the tree it belongs to,
/// and a dry run that listed the tree as one it would remove disagreed with every real pass
/// (Low 1 of the alpha.22 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const profileWithoutALockFile = (tree: string): string | undefined => profileDirsOf(tree).find((profile) => !hasALockFile(profile));
/// ```
pub fn profile_without_a_lock_file(tree: &Path) -> Option<PathBuf> {
    return profile_dirs_of(tree)
        .into_iter()
        .find(|profile| return !has_a_lock_file(profile));
}

/// What:
/// `fn has_a_lock_file(directory: &Path) -> bool` says whether a directory holds one of Cargo's build lock files.
/// Why:
/// It is what makes a directory a profile directory,
/// and the walk reads it in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasALockFile = (directory: string): boolean => LOCK_FILE_NAMES.some((name) => existsSync(join(directory, name)));
/// ```
fn has_a_lock_file(directory: &Path) -> bool {
    for lock_name in LOCK_FILE_NAMES {
        if directory.join(lock_name).exists() {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn newest_in(directory: &Path, newest: &mut i64)` raises `newest` to the modification time of the directory and of every
/// entry one level down.
/// Why:
/// A unit's `invoked.timestamp` and a new unit's directory carry the time of the last build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newestIn(directory: string, newest: { value: number }): void
/// ```
fn newest_in(
    directory: &Path,
    newest: &mut i64,
) {
    if let Ok(metadata) = fs::symlink_metadata(directory) {
        *newest = (*newest).max(metadata.mtime());
    }
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            if let Ok(metadata) = entry.metadata() {
                *newest = (*newest).max(metadata.mtime());
            }
        }
    }
}

/// Why a tree's idleness was not read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ActivityUnknown {
    /// The pass's deadline passed before the answer was known.
    DeadlinePassed,
    /// A folder of the tree could not be listed,
    /// so a write in it could not be seen.
    FolderNotRead(
        /// The folder and why it was not listed.
        NotRead,
    ),
}

/// What:
/// `pub fn last_activity(tree: &Path, deadline: &Deadline) -> Result<i64, ActivityUnknown>` is the newest write time found in the
/// tree:
/// its directories,
/// its profile directories' working directories,
/// and the `invoked.timestamp` of every unit.
/// Why:
/// Idleness is "no write in any profile directory",
/// and a folder this pass could not list may hold the newest write of all,
/// so a tree with one is not read rather than read as idle
/// (Medium 1 of the alpha.22 read).
/// A tree the deadline stopped is a different answer,
/// because the pass continues from it rather than keeping it for this reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function lastActivity(tree: string, deadline: Deadline): number | ActivityUnknown
/// ```
pub fn last_activity(
    tree: &Path,
    deadline: &Deadline,
) -> Result<i64, ActivityUnknown> {
    let mut newest: i64 = 0;
    newest_in(tree, &mut newest);
    let profiles: Vec<PathBuf> = profile_dirs_read(tree).map_err(ActivityUnknown::FolderNotRead)?;
    for profile in profiles {
        newest_in(&profile, &mut newest);
        for name in INSIDE_PROFILE {
            newest_in(&profile.join(name), &mut newest);
        }
        for fingerprints in [profile.join(".fingerprint")] {
            for unit in directories_read(&fingerprints).map_err(ActivityUnknown::FolderNotRead)? {
                if deadline.passed() {
                    return Err(ActivityUnknown::DeadlinePassed);
                }
                newest_in(&unit, &mut newest);
            }
        }
        for package in directories_read(&profile.join("build")).map_err(ActivityUnknown::FolderNotRead)?
        {
            if deadline.passed() {
                return Err(ActivityUnknown::DeadlinePassed);
            }
            for unit in directories_read(&package).map_err(ActivityUnknown::FolderNotRead)? {
                newest_in(&unit.join("fingerprint"), &mut newest);
            }
        }
    }
    return Ok(newest);
}

/// What:
/// `fn ledger_of(tree: &Tree) -> Option<PathBuf>` is the workspace root the ledger names,
/// when the ledger is this tree's own record.
/// Why:
/// A keyed folder's own name is the key of the workspace it was made for
/// (`workspace_key`),
/// so a ledger whose root hashes to another key was written for another workspace and says nothing about this folder
/// (Low 3 of the alpha.20 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledgerOf = (tree: Tree): string | undefined => {
///   const root = readLedger(tree.path);
///   if (root === undefined) return undefined;
///   if (tree.kind.layout !== 'keyed') return root;
///   const [shard, key] = workspaceKey(root);
///   return basename(dirname(tree.path)) === key && basename(dirname(dirname(tree.path))) === shard ? root : undefined;
/// };
/// ```
fn ledger_of(tree: &Tree) -> Option<PathBuf> {
    let root: PathBuf = read_ledger(&tree.path)?;
    match &tree.kind {
        TreeKind::Legacy => {
            // What: A tree of Cargo's own template is named by a hash of a configuration, never by a workspace key.
            // Why: A ledger in one is the record of whatever wrote it, and there is nothing in the name to check it against.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return root;
            // ```
            return Some(root);
        }
        TreeKind::Keyed(_) => {
            let (shard, key) = workspace_key(&root);
            // What: `tree.path` is `<base>/toolchain/<toolchain>/<shard>/<key>`, so the folder itself carries the key and its parent
            // carries the shard.
            // Why: Those two names are what the shadow computed from the workspace root, and a ledger of another workspace cannot
            // match them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sharded = dirname(tree.path);
            // ```
            let sharded: &Path = tree.path.parent()?;
            return if name_of(&tree.path) == key && name_of(sharded) == shard {
                Some(root)
            } else {
                None
            };
        }
    }
}

/// What:
/// `pub fn workspace_of(tree: &Tree, scopes: &SourceScopes, deadline: &Deadline) -> Workspace` says which workspace a tree was built
/// for.
/// Why:
/// The ledger is authoritative;
/// the dependency information is a lead;
/// otherwise nothing identifies the tree.
/// Every dependency-information file of every profile directory is read,
/// and one lead that exists keeps the tree,
/// because a tree whose first file lists a source that is gone and whose second lists one that is there is a live tree
/// (Medium 3 of the alpha.20 read),
/// and because a file the reader never reached is what removed a live tree the read replayed
/// (Medium 1 of the alpha.21 read).
/// A file that could not be read whole, or a read the pass's deadline stopped, answers `Unread`:
/// the tree is kept, and the line that keeps it names the file and the reason,
/// because the leads of a tree are read to decide a removal and a partial read may not decide one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function workspaceOf(tree: Tree, scopes: SourceScopes, deadline: Deadline): Workspace
/// ```
pub fn workspace_of(
    tree: &Tree,
    scopes: &SourceScopes,
    deadline: &Deadline,
) -> Workspace {
    if let Some(root) = ledger_of(tree) {
        return Workspace::Known(root);
    }
    // What: `lead_files` answers a folder it could not list, and that answer keeps the tree.
    // Why: the files behind a listing that failed are files no lead of this tree was read for, and a removal is decided only by
    // leads every file of the tree was read for (Medium 1 of the alpha.22 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = leadFiles(tree.path);
    // if ('notRead' in files) return { unreadFolder: files.notRead };
    // ```
    let files: Vec<PathBuf> = match lead_files(&tree.path) {
        Ok(found) => found,
        Err(not_read) => {
            return Workspace::UnreadFolder {
                folder: not_read.folder,
                why: not_read.why,
            };
        }
    };
    let mut unheld: Option<(PathBuf, PathBuf)> = None;
    let mut lists_relative_prerequisites: bool = false;
    for file in files {
        // What: `deadline.passed()` stops the read and keeps the tree, rather than judging it on the files read so far.
        // Why: The pass's deadline is the read's bound on time; a read the bound stopped has weighed some of the tree's leads and
        // not the rest, and a tree is removed on its leads only when every file was read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (deadline.passed()) return { unread: { file, why: 'the pass deadline passed while its dependency information was read' } };
        // ```
        if deadline.passed() {
            return Workspace::Unread {
                file,
                why: String::from(
                    "the pass's deadline passed while its dependency information was read",
                ),
            };
        }
        // What: `leads_in` answers the reason a file could not be read whole, and that answer keeps the tree.
        // Why: A file that is longer than the read's bound, or that cannot be opened, may hold the one existing lead that makes this
        // a live tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = leadsIn(tree.path, scopes, file);
        // if ('unread' in found) return { unread: { file, why: found.unread } };
        // ```
        let found: Vec<PathBuf> = match leads_in(&tree.path, scopes, &file) {
            Ok(read) => {
                lists_relative_prerequisites |= read.lists_relative_prerequisites;
                read.leads
            }
            Err(why) => {
                return Workspace::Unread {
                    file,
                    why,
                };
            }
        };
        for source in found {
            // What: `!missing(&source)` keeps the tree for a source that is there or cannot be shown to be gone.
            // Why: A lead is the only evidence a tree from before the ledger has, and a live source read as gone removes a tree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!missing(source)) return { lead: { source, file } };
            // if (unheld === undefined) unheld = { source, file };
            // ```
            if !missing(&source) {
                return Workspace::Lead {
                    source,
                    file,
                    lists_relative_prerequisites,
                };
            }
            if unheld.is_none() {
                unheld = Some((source, file.clone()));
            }
        }
    }
    return match unheld {
        Some((source, file)) => Workspace::Lead {
            source,
            file,
            lists_relative_prerequisites,
        },
        None => Workspace::Unidentified,
    };
}

/// The tests of what a tree's dependency information names.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_build_trees_tests.rs"]
mod lean_build_trees_tests;
