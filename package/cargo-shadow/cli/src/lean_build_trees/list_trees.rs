//! What:
//! The trees of a host Cargo build base,
//! listed in both of the layouts it holds,
//! and the folders of the base this pass could not list.
//! Why:
//! A folder under the base that is there and cannot be listed hides the trees inside it,
//! and a pass that read the failed listing as an empty folder left those trees out of its counts,
//! with no line at all:
//! a base whose second shard could not be listed read `build folders: 1 of 1 judged`
//! where the same base with a listable folder says two,
//! and nothing said a tree was never judged
//! (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
//! So the listing answers the folders it could not read beside the trees it found,
//! and the build-folder step prints them.
//! A directory below a shard of the base that holds nothing of Cargo's is not a build tree,
//! and the listing answers it beside the trees as one the pass leaves alone,
//! which the pass names and neither judges nor removes.
//! It sits in a file of its own because `src/lean_build_trees.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function listTrees(base: string): Tree[]
//! export function listTreesWithTheFoldersNotListed(base: string): TreeListing
//! ```

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// A base is read as a borrowed path and every folder it answers is owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The walk that also answers the directories whose metadata shapes it.
use super::profile_dirs_of_keyed;
/// What:
/// `use crate::lean_identity::Deadline;` imports the run's deadline.
/// Why:
/// A listing of a loaded base is a directory per shard and one per shard's children,
/// and the deadline has to reach between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from '../lean_identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// What:
/// `use crate::lean_keyed_folder::KEYED_DIRECTORY;` imports the name of the folder a toolchain's keyed trees are under.
/// Why:
/// The two-character shard folders beside it are Cargo's own layout,
/// and the two layouts are told apart by that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEYED_DIRECTORY } from '../lean_keyed_folder.ts'
/// ```
use crate::lean_keyed_folder::KEYED_DIRECTORY;
/// What:
/// `use crate::lean_text::{all_hex, name_of};` imports the two tests a shard folder's name is read with.
/// Why:
/// A shard folder is exactly two hexadecimal digits,
/// and the trash folder and anything else beside them is not a tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allHex, nameOf } from '../lean_text.ts'
/// ```
use crate::lean_text::{
    all_hex,
    name_of,
};
/// The listing memory that saves a second walk of an unchanged tree.
use crate::lean_units_listings::{
    ListingsMemory,
    listing_still_holds,
    remember_listing,
};

/// What:
/// `use super::{NotRead, Tree, TreeKind, directories_read};` imports the tree and its kind,
/// the answer a folder this pass could not list gives,
/// and the listing that answers it.
/// Why:
/// The listing here builds the two kinds of tree and keeps every folder it could not list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotRead, Tree, TreeKind, directoriesRead } from '../lean_build_trees.ts'
/// ```
use super::{
    NotABuildTree,
    NotRead,
    Tree,
    TreeKind,
    WalkUnknown,
    directories_read,
    not_a_build_tree,
};

/// What:
/// `pub struct TreeListing` is what one read of a build base found:
/// the trees in it,
/// and the folders of it this pass could not list.
/// Why:
/// A count of trees that silently leaves out the trees behind an unlistable folder is a count a person reads as complete,
/// so the folder is answered with the trees rather than dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeListing = { trees: Tree[]; foldersNotListed: NotRead[] }
/// ```
#[derive(Debug)]
pub struct TreeListing {
    /// Every tree of the base that was found.
    pub trees: Vec<Tree>,
    /// Every tree's profile directories,
    /// from the same walk that decided it is a tree,
    /// so the units pass does not walk every tree a second time.
    pub tree_profiles: Vec<(PathBuf, Vec<PathBuf>)>,
    /// Every folder of the base that could not be listed,
    /// with why,
    /// in the order the listing reached them.
    pub folders_not_listed: Vec<NotRead>,
    /// Every directory below a shard of the base that holds nothing of Cargo's,
    /// with why,
    /// in the order the listing reached them.
    /// Why it is kept:
    /// such a directory is not a build tree and is not judged,
    /// so the only record a person has of it is the line the pass prints from this list.
    pub directories_left_alone: Vec<NotABuildTree>,
}

/// What:
/// `pub fn list_trees(base: &Path, deadline: &Deadline) -> Option<Vec<Tree>>` lists every tree under a build base in both layouts,
/// and answers nothing when the deadline passed before the listing finished.
/// Why:
/// The shard directories (two characters) and the keyed directory are the only children it reads;
/// the trash directory and anything else is not a tree.
/// A folder it could not list answers no tree and no line here;
/// `list_trees_with_the_folders_not_listed` is the reading that answers both.
/// A listing the deadline cut is no listing at all:
/// a pass given a bound must say that it spent the bound finding out what it would have judged,
/// rather than judge a part of a base and report it as the base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listTrees(base: string, deadline: Deadline): Tree[] | undefined { return listTreesWithTheFoldersNotListed(base, deadline)?.trees; }
/// ```
pub fn list_trees(
    base: &Path,
    deadline: &Deadline,
) -> Option<Vec<Tree>> {
    return match list_trees_with_the_folders_not_listed(base, deadline) {
        Some(listing) => Some(listing.trees),
        None => None,
    };
}

/// What:
/// `pub fn list_trees_with_the_folders_not_listed(base: &Path, deadline: &Deadline) -> Option<TreeListing>` lists every tree under a build base
/// in both layouts,
/// and every folder of it that could not be listed,
/// and answers nothing when the deadline passed before the listing finished.
/// Why:
/// A folder that is there and denies a listing hides its trees,
/// and the pass must be able to say which folder it never read rather than count the base as whole
/// (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
/// Only the file system's own absence is an empty answer,
/// because a folder that is gone holds no tree that was missed.
/// Every level of both layouts asks the deadline,
/// so a pass over a base of fifty thousand trees stops where its bound ends rather than at the end of the base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listTreesWithTheFoldersNotListed(base: string, deadline: Deadline): TreeListing | undefined { const trees: Tree[] = []; const foldersNotListed: NotRead[] = []; for (const child of listed(base, foldersNotListed, deadline) ?? []) { ... } return { trees, foldersNotListed }; }
/// ```
pub fn list_trees_with_the_folders_not_listed(
    base: &Path,
    deadline: &Deadline,
) -> Option<TreeListing> {
    let mut memory: ListingsMemory = ListingsMemory::default();
    return list_trees_with_memory(base, deadline, &mut memory);
}

/// What:
/// `pub fn list_trees_with_memory(base, deadline, memory) -> Option<TreeListing>` is the base listing with tree walks remembered in `memory`.
/// Why:
/// An unchanged build tree then costs one stat per directory the walk visited instead of reading every directory again.
pub fn list_trees_with_memory(
    base: &Path,
    deadline: &Deadline,
    memory: &mut ListingsMemory,
) -> Option<TreeListing> {
    return list_trees_with_memory_and_roots(base, deadline, memory).map(|(listing, _roots)| {
        return listing;
    });
}

/// What:
/// `pub fn list_trees_with_memory_and_roots(base, deadline, memory) -> Option<(TreeListing, Vec<PathBuf>)>` is the remembered base listing and the roots it kept.
/// Why:
/// A complete units pass drops listings whose roots the base no longer names.
pub fn list_trees_with_memory_and_roots(
    base: &Path,
    deadline: &Deadline,
    memory: &mut ListingsMemory,
) -> Option<(TreeListing, Vec<PathBuf>)> {
    let mut trees: Vec<Tree> = Vec::new();
    let mut tree_profiles: Vec<(PathBuf, Vec<PathBuf>)> = Vec::new();
    let mut folders_not_listed: Vec<NotRead> = Vec::new();
    let mut directories_left_alone: Vec<NotABuildTree> = Vec::new();
    let mut roots: Vec<PathBuf> = Vec::new();
    // What: `listed(base, &mut folders_not_listed, deadline)` is the base's own children, and every level below reads through it the
    // same way, so a folder that could not be listed is kept in one place and a cut leaves the whole listing.
    // Why: the four levels of the two layouts fail for the same reason and are answered the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const child of listed(base, foldersNotListed, deadline) ?? []) { const name = nameOf(child); if (name === KEYED_DIRECTORY) { ... } else if (name.length === 2 && allHex(name)) { ... } }
    // ```
    for child in listed(base, &mut folders_not_listed, deadline)? {
        let name: String = name_of(&child);
        if name == KEYED_DIRECTORY {
            for toolchain in listed(&child, &mut folders_not_listed, deadline)? {
                let toolchain_name: String = name_of(&toolchain);
                for shard in listed(&toolchain, &mut folders_not_listed, deadline)? {
                    for candidate in listed(&shard, &mut folders_not_listed, deadline)? {
                        tree_or_a_directory_left_alone(
                            candidate,
                            TreeKind::Keyed(toolchain_name.clone()),
                            &mut trees,
                            &mut tree_profiles,
                            &mut directories_left_alone,
                            memory,
                            &mut roots,
                            deadline,
                        )?;
                    }
                }
            }
        } else if name.len() == 2 && all_hex(&name) {
            for candidate in listed(&child, &mut folders_not_listed, deadline)? {
                tree_or_a_directory_left_alone(
                    candidate,
                    TreeKind::Legacy,
                    &mut trees,
                    &mut tree_profiles,
                    &mut directories_left_alone,
                    memory,
                    &mut roots,
                    deadline,
                )?;
            }
        }
    }
    return Some((
        TreeListing {
            trees,
            tree_profiles,
            folders_not_listed,
            directories_left_alone,
        },
        roots,
    ));
}

/// What:
/// `fn tree_or_a_directory_left_alone(path, kind, trees, directories_left_alone, deadline) -> Option<()>` adds the directory below a shard to
/// the trees it found when it holds anything of Cargo's,
/// and to the directories the pass leaves alone when it holds nothing of Cargo's,
/// and answers nothing when the deadline stopped the question it asks.
/// Why:
/// Both layouts reach their trees through this one question,
/// so a directory of a person's in either place is answered the same way,
/// and every directory that is a build tree is still listed as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treeOrADirectoryLeftAlone = (path: string, kind: TreeKind, trees: Tree[], leftAlone: NotABuildTree[], deadline: Deadline): boolean | undefined => { const left = notABuildTree(path, deadline); if (left !== undefined) { leftAlone.push(left); return; } trees.push({ path, kind }); };
/// ```
fn tree_or_a_directory_left_alone(
    path: PathBuf,
    kind: TreeKind,
    trees: &mut Vec<Tree>,
    tree_profiles: &mut Vec<(PathBuf, Vec<PathBuf>)>,
    directories_left_alone: &mut Vec<NotABuildTree>,
    memory: &mut ListingsMemory,
    roots: &mut Vec<PathBuf>,
    deadline: &Deadline,
) -> Option<()> {
    // What: `profile_dirs_of(&path, deadline)` is every profile directory of the tree, asked once so both the tree question and the
    // units pass share the walk.
    // Why: walking every tree twice opened and listed every tree directory twice on every pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = profileDirsOf(path, deadline);
    // ```
    let cached: Option<Vec<PathBuf>> = listing_still_holds(memory, &path).filter(|profiles| {
        return !profiles.is_empty();
    });
    if cached.is_some() {
        roots.push(path.clone());
    }
    let walked: Result<Vec<PathBuf>, WalkUnknown> = match cached {
        Some(profiles) => Ok(profiles),
        None => match profile_dirs_of_keyed(&path, deadline) {
            Ok((profiles, visited)) => {
                if !profiles.is_empty() {
                    remember_listing(memory, &path, profiles.clone(), visited);
                    roots.push(path.clone());
                }
                Ok(profiles)
            }
            Err(error) => Err(error),
        },
    };
    match walked {
        // What: `Ok(found) if !found.is_empty()` answers the tree and keeps its profile directories for the units pass.
        // Why: one walk decides that the directory is a build tree and names the directories it holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found.length > 0) { trees.push({ path, kind }); treeProfiles.push([path, found]); }
        // ```
        Ok(found) if !found.is_empty() => {
            trees.push(Tree {
                path: path.clone(),
                kind,
            });
            tree_profiles.push((path, found));
        }
        // What: `Ok(_)` asks the marks of a directory that holds no profile directory.
        // Why: a directory holding only Cargo's top files or a ledger is a tree and one holding nothing of Cargo's is left alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else { const left = notABuildTreeByMarks(path); if (left) directoriesLeftAlone.push(left); else trees.push({ path, kind }); }
        // ```
        Ok(_) => match not_a_build_tree(&path, deadline) {
            Some(left) => directories_left_alone.push(left),
            None => trees.push(Tree {
                path,
                kind,
            }),
        },
        // What: `Err(DeadlinePassed)` answers no listing at all.
        // Why: a cut leaves the whole listing for the next pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.kind === 'deadline-passed') return undefined;
        // ```
        Err(WalkUnknown::DeadlinePassed) => return None,
        // What: `Err(FolderNotRead(_))` keeps the tree, as before; the units pass skips a tree whose walk did not finish.
        // Why: the folder step still judges it by its fixed paths while the units pass leaves it uncounted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else trees.push({ path, kind });
        // ```
        Err(WalkUnknown::FolderNotRead(_)) => trees.push(Tree {
            path,
            kind,
        }),
    }
    // What: the deadline is asked again after the question, so a listing that spent its bound inside it answers no listing at all.
    // Why: the last directory of the base is a tree of the base like any other, and a pass that says it listed the base must have asked
    // about every one of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (deadline.passed()) return undefined;
    // ```
    if deadline.passed() {
        return None;
    }
    return Some(());
}

/// What:
/// `fn listed(directory: &Path, folders_not_listed: &mut Vec<NotRead>, deadline: &Deadline) -> Option<Vec<PathBuf>>` lists the subfolders of one
/// folder of the base,
/// keeps the answer of a folder it could not list,
/// and answers nothing when the deadline passed.
/// Why:
/// A listing that failed is not a folder that holds nothing,
/// and one place keeps the failure so every level of both layouts answers it the same way.
/// A folder of a loaded disk takes long enough to list that the bound has to reach between two of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed = (directory: string, foldersNotListed: NotRead[], deadline: Deadline): string[] | undefined => { if (deadline.passed()) return undefined; const read = directoriesRead(directory); if (read.kind !== 'read') { foldersNotListed.push(read.notRead); return []; } return read.directories; };
/// ```
fn listed(
    directory: &Path,
    folders_not_listed: &mut Vec<NotRead>,
    deadline: &Deadline,
) -> Option<Vec<PathBuf>> {
    // What: `deadline.passed()` answers no list, which the caller reads as a cut of the whole listing.
    // Why: a folder listed after the bound is a folder the pass was not given time to read, and the next pass lists the base again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (deadline.passed()) return undefined;
    // ```
    if deadline.passed() {
        return None;
    }
    // What: `directories_read(directory)` answers the subfolders, or the folder and why it could not be listed.
    // Why: `directories_of` answers an empty list for a failure, which is the reading this fix removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = directoriesRead(directory);
    // ```
    return match directories_read(directory) {
        Ok(found) => Some(found),
        // What: the folder and its reason are kept, and an empty list is answered so the walk goes on with the folders it could read.
        // Why: one unlistable shard must not stop the pass from judging the rest of the base.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err: foldersNotListed.push(notRead); return [];
        // ```
        Err(not_read) => {
            folders_not_listed.push(not_read);
            Some(Vec::new())
        }
    };
}

/// The controls of the listing of both layouts of a base and of the deadline that stops it.
#[cfg(test)]
#[path = "list_trees_tests.rs"]
mod list_trees_tests;
