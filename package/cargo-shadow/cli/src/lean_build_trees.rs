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
//! A directory below a shard of the base that holds no profile directory,
//! none of the files Cargo writes at a build directory's top and no ledger is not a build tree:
//! the listing answers it as one the pass leaves alone,
//! so no pass judges it and no pass removes it.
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
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
};

/// The deadline of walks and the lock file name.
use crate::lean_identity::Deadline;
/// The ledger and the answer it gives that tells a folder with no record from one whose record could not be read.
use crate::lean_keyed_folder::{
    Ledger,
    read_ledger_answer,
    workspace_key,
};
/// The question whether a lead's absence is one a removal may rest on.
use crate::lean_mounts::confirmed_gone;
/// The final component of a path as text.
use crate::lean_text::name_of;

/// The dependency information a lead is read from.
mod dependency_information;
/// The listing of one directory,
/// and the answer a folder this pass could not list gives.
mod directory_listing;
/// The trees of both layouts of the base,
/// and the folders of it this pass could not list.
mod list_trees;
/// Which directories of a tree are profile directories.
mod profile_directories;
/// The newest write among a tree's own directories,
/// which orders a pass by age without walking what each tree holds.
mod recent_write;
/// The source scopes a lead is read with.
mod source_scopes;
/// The tokens one prerequisite is written as and the ways its bytes can be read.
mod token_readings;
/// The question whether a directory of the base is a build tree,
/// and the answer for one that is not.
mod what_a_build_tree_holds;

/// Re-exports the directory listing,
/// the listing that answers a folder it could not list,
/// that answer itself,
/// and why a walk of one tree did not finish.
pub use self::directory_listing::{
    NotRead,
    WalkUnknown,
    directories_of,
    directories_read,
    entries_of,
};
/// Re-exports the trees of both layouts and the folders of the base this pass could not list.
pub use self::list_trees::{
    TreeListing,
    list_trees,
    list_trees_with_the_folders_not_listed,
};
/// Re-exports the profile directories of a tree.
pub use self::profile_directories::{
    INSIDE_PROFILE,
    profile_dirs_of,
    profile_without_a_lock_file,
};
/// Re-exports the newest write among a tree's own directories,
/// which orders a pass without walking what each tree holds.
pub use self::recent_write::recent_write_hint;
/// Re-exports the question whether a directory of the base is a build tree,
/// the answer for one that is not,
/// and the names of the files Cargo writes at a build directory's top.
pub use self::what_a_build_tree_holds::{
    CACHE_DIRECTORY_TAG_FILE,
    NotABuildTree,
    RUSTC_INFORMATION_FILE,
    not_a_build_tree,
};

/// Re-exports the size of the read a lead is taken from.
pub use self::dependency_information::DEPENDENCY_FILE_BYTES;
/// Imports the two readers a tree's workspace is found with.
use self::dependency_information::{
    lead_files,
    leads_in,
};
/// Re-exports where a tree's sources can lie.
pub use self::source_scopes::SourceScopes;

/// The names of the directories Cargo writes inside a profile directory,
/// re-exported for the idle figure and the list of files a lead is read from.
pub use self::profile_directories::PROFILE_DEPTH;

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
        /// the reader cannot resolve such a path,
        /// so it names no lead,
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
    /// A keyed folder whose ledger is there and could not be read,
    /// so nothing says which workspace it was made for.
    /// Why it is kept:
    /// the folder's own name proves it was made for some workspace,
    /// and a ledger nothing could read is no evidence that the workspace is gone
    /// (Medium 4 of the alpha.23 read).
    UnreadLedger {
        /// The ledger file that was not read.
        file: PathBuf,
        /// Why it was not read.
        why: String,
    },
}

/// What:
/// `fn newest_in(directory: &Path, newest: &mut i64) -> Result<(), NotRead>` raises `newest` to the modification time of the
/// directory and of every entry one level down,
/// and answers a folder it could not list.
/// Why:
/// A unit's `invoked.timestamp` and a new unit's directory carry the time of the last build,
/// and a folder this pass cannot list may hold the newest write of all:
/// reading it as a folder that holds nothing timed the tree on the folder's own old time and removed it
/// (Medium 3 of the alpha.23 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newestIn(directory: string, newest: { value: number }): void  // throws when the folder cannot be listed
/// ```
fn newest_in(
    directory: &Path,
    newest: &mut i64,
) -> Result<(), NotRead> {
    if let Ok(metadata) = fs::symlink_metadata(directory) {
        *newest = (*newest).max(metadata.mtime());
    }
    // What: `entries_of(directory)?` answers a folder this pass could not list, and that answer keeps the tree.
    // Why: the writes behind a listing that failed are writes nobody saw, so nothing shows the tree idle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entriesOf(directory)) { newest.value = Math.max(newest.value, entryMtime(entry)); }
    // ```
    for entry in entries_of(directory)? {
        if let Ok(metadata) = entry.metadata() {
            *newest = (*newest).max(metadata.mtime());
        }
    }
    // What: `Ok(())` because every entry was read.
    // Why: the caller adds the answer to the newest time it holds and has nothing else to do with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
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
    newest_in(tree, &mut newest).map_err(ActivityUnknown::FolderNotRead)?;
    // What: `profile_dirs_of(tree, deadline)` answers why the walk did not finish, and the two answers stay apart.
    // Why: a folder nothing could list keeps the tree for that reason, and a walk the deadline stopped is a tree the next pass
    // judges first, which is the difference the pass's position rests on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const profile of profileDirsOf(tree, deadline) ?? []) { ... }
    // ```
    let profiles: Vec<PathBuf> = match profile_dirs_of(tree, deadline) {
        Ok(found) => found,
        Err(WalkUnknown::DeadlinePassed) => return Err(ActivityUnknown::DeadlinePassed),
        Err(WalkUnknown::FolderNotRead(not_read)) => {
            return Err(ActivityUnknown::FolderNotRead(not_read));
        }
    };
    for profile in profiles {
        // What: every listing in this loop answers a folder it could not list, and so does the tree's own folder above.
        // Why: `deps`, `incremental` and `examples` were listed by a call that dropped the error, so a fresh write in one of them
        // was invisible and the tree was timed on older evidence
        // (Medium 3 of the alpha.23 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // newestIn(profile, newest); for (const name of INSIDE_PROFILE) newestIn(join(profile, name), newest);
        // ```
        newest_in(&profile, &mut newest).map_err(ActivityUnknown::FolderNotRead)?;
        for name in INSIDE_PROFILE {
            newest_in(&profile.join(name), &mut newest).map_err(ActivityUnknown::FolderNotRead)?;
        }
        for fingerprints in [profile.join(".fingerprint")] {
            for unit in directories_read(&fingerprints).map_err(ActivityUnknown::FolderNotRead)? {
                if deadline.passed() {
                    return Err(ActivityUnknown::DeadlinePassed);
                }
                newest_in(&unit, &mut newest).map_err(ActivityUnknown::FolderNotRead)?;
            }
        }
        for package in
            directories_read(&profile.join("build")).map_err(ActivityUnknown::FolderNotRead)?
        {
            if deadline.passed() {
                return Err(ActivityUnknown::DeadlinePassed);
            }
            for unit in directories_read(&package).map_err(ActivityUnknown::FolderNotRead)? {
                newest_in(&unit.join("fingerprint"), &mut newest)
                    .map_err(ActivityUnknown::FolderNotRead)?;
            }
        }
    }
    return Ok(newest);
}

/// What:
/// `fn ledger_of(tree: &Tree) -> Result<Option<PathBuf>, Workspace>` is the workspace root the ledger names,
/// when the ledger is this tree's own record,
/// and the workspace a ledger the pass could not read leaves unknown.
/// Why:
/// A keyed folder's own name is the key of the workspace it was made for
/// (`workspace_key`),
/// so a ledger whose root hashes to another key was written for another workspace and says nothing about this folder
/// (Low 3 of the alpha.20 read),
/// while a ledger that is there and cannot be read leaves a tree nothing names
/// (Medium 4 of the alpha.23 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledgerOf = (tree: Tree): string | { unreadLedger: { file: string; why: string } } | undefined => {
///   const answer = readLedgerAnswer(tree.path);
///   if ('unread' in answer) return { unreadLedger: answer.unread };
///   if ('absent' in answer) return undefined;
///   const root = answer.named;
///   if (tree.kind.layout !== 'keyed') return root;
///   const [shard, key] = workspaceKey(root);
///   return basename(dirname(tree.path)) === key && basename(dirname(dirname(tree.path))) === shard ? root : undefined;
/// };
/// ```
fn ledger_of(tree: &Tree) -> Result<Option<PathBuf>, Workspace> {
    // What: `read_ledger_answer` tells a folder with no ledger from one whose ledger could not be read.
    // Why: only the second is a tree this pass could not judge, and the first is the tree from before the ledger whose dependency
    // information decides it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = readLedgerAnswer(tree.path);
    // ```
    let answer: Ledger = read_ledger_answer(&tree.path);
    let root: PathBuf = match answer {
        Ledger::Named(named) => named,
        Ledger::Absent => return Ok(None),
        Ledger::Unread {
            file,
            why,
        } => {
            return Err(Workspace::UnreadLedger {
                file,
                why,
            });
        }
    };
    match &tree.kind {
        TreeKind::Legacy => {
            // What: A tree of Cargo's own template is named by a hash of a configuration, never by a workspace key.
            // Why: A ledger in one is the record of whatever wrote it, and there is nothing in the name to check it against.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return root;
            // ```
            return Ok(Some(root));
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
            let Some(sharded) = tree.path.parent() else {
                return Ok(None);
            };
            return if name_of(&tree.path) == key && name_of(sharded) == shard {
                Ok(Some(root))
            } else {
                Ok(None)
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
/// A file that could not be read whole,
/// or a read the pass's deadline stopped,
/// answers `Unread`:
/// the tree is kept,
/// and the line that keeps it names the file and the reason,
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
    // What: `ledger_of` answers the workspace a readable ledger names, and the ledger a keyed folder's unreadable one leaves unknown.
    // Why: a tree whose only record was not read is kept before its dependency information is read at all, because a gone lead
    // there would decide the removal of a tree the pass could not judge
    // (Medium 4 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const known = ledgerOf(tree); if (known !== undefined && 'unreadLedger' in known) return known; if (known !== undefined) return { known };
    // ```
    match ledger_of(tree) {
        Ok(Some(root)) => return Workspace::Known(root),
        Ok(None) => {}
        Err(unread) => return unread,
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
    let files: Vec<PathBuf> = match lead_files(&tree.path, deadline) {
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
            // What: `!confirmed_gone(&source)` keeps the tree for a source that is there, that cannot be shown to be gone, or
            // whose file system may be one that is not mounted.
            // Why: A lead is the only evidence a tree from before the ledger has, and a live source read as gone removes a tree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!confirmedGone(source)) return { lead: { source, file } };
            // if (unheld === undefined) unheld = { source, file };
            // ```
            if !confirmed_gone(&source) {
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
