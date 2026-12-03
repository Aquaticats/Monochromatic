//! What:
//! The trees of a host Cargo build base,
//! listed in both of the layouts it holds,
//! and the folders of the base this pass could not list.
//! Why:
//! A folder under the base that is there and cannot be listed hides the trees inside it,
//! and a pass that read the failed listing as an empty folder left those trees out of its counts,
//! with no line at all:
//! a base whose second shard could not be listed read `idle trees: 1 of 1 trees judged`
//! where the same base with a listable folder says two,
//! and nothing said a tree was never judged
//! (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
//! So the listing answers the folders it could not read beside the trees it found,
//! and the trees pass prints them.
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
pub struct TreeListing {
    /// Every tree of the base that was found.
    pub trees: Vec<Tree>,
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
/// `pub fn list_trees(base: &Path) -> Vec<Tree>` lists every tree under a build base in both layouts.
/// Why:
/// The shard directories (two characters) and the keyed directory are the only children it reads;
/// the trash directory and anything else is not a tree.
/// A folder it could not list answers no tree and no line here;
/// `list_trees_with_the_folders_not_listed` is the reading that answers both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listTrees(base: string): Tree[] { return listTreesWithTheFoldersNotListed(base).trees; }
/// ```
pub fn list_trees(base: &Path) -> Vec<Tree> {
    return list_trees_with_the_folders_not_listed(base).trees;
}

/// What:
/// `pub fn list_trees_with_the_folders_not_listed(base: &Path) -> TreeListing` lists every tree under a build base in both layouts,
/// and every folder of it that could not be listed.
/// Why:
/// A folder that is there and denies a listing hides its trees,
/// and the pass must be able to say which folder it never read rather than count the base as whole
/// (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
/// Only the file system's own absence is an empty answer,
/// because a folder that is gone holds no tree that was missed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listTreesWithTheFoldersNotListed(base: string): TreeListing { const trees: Tree[] = []; const foldersNotListed: NotRead[] = []; for (const child of listed(base, foldersNotListed)) { ... } return { trees, foldersNotListed }; }
/// ```
pub fn list_trees_with_the_folders_not_listed(base: &Path) -> TreeListing {
    let mut trees: Vec<Tree> = Vec::new();
    let mut folders_not_listed: Vec<NotRead> = Vec::new();
    let mut directories_left_alone: Vec<NotABuildTree> = Vec::new();
    // What: `listed(base, &mut folders_not_listed)` is the base's own children, and every level below reads through it the same
    // way, so a folder that could not be listed is kept in one place.
    // Why: the four levels of the two layouts fail for the same reason and are answered the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const child of listed(base, foldersNotListed)) { const name = nameOf(child); if (name === KEYED_DIRECTORY) { ... } else if (name.length === 2 && allHex(name)) { ... } }
    // ```
    for child in listed(base, &mut folders_not_listed) {
        let name: String = name_of(&child);
        if name == KEYED_DIRECTORY {
            for toolchain in listed(&child, &mut folders_not_listed) {
                let toolchain_name: String = name_of(&toolchain);
                for shard in listed(&toolchain, &mut folders_not_listed) {
                    for candidate in listed(&shard, &mut folders_not_listed) {
                        tree_or_a_directory_left_alone(
                            candidate,
                            TreeKind::Keyed(toolchain_name.clone()),
                            &mut trees,
                            &mut directories_left_alone,
                        );
                    }
                }
            }
        } else if name.len() == 2 && all_hex(&name) {
            for candidate in listed(&child, &mut folders_not_listed) {
                tree_or_a_directory_left_alone(
                    candidate,
                    TreeKind::Legacy,
                    &mut trees,
                    &mut directories_left_alone,
                );
            }
        }
    }
    return TreeListing {
        trees,
        folders_not_listed,
        directories_left_alone,
    };
}

/// What:
/// `fn tree_or_a_directory_left_alone(path, kind, trees, directories_left_alone)` adds the directory below a shard to the trees it found
/// when it holds anything of Cargo's,
/// and to the directories the pass leaves alone when it holds nothing of Cargo's.
/// Why:
/// Both layouts reach their trees through this one question,
/// so a directory of a person's in either place is answered the same way,
/// and every directory that is a build tree is still listed as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treeOrADirectoryLeftAlone = (path: string, kind: TreeKind, trees: Tree[], leftAlone: NotABuildTree[]): void => { const left = notABuildTree(path); if (left !== undefined) { leftAlone.push(left); return; } trees.push({ path, kind }); };
/// ```
fn tree_or_a_directory_left_alone(
    path: PathBuf,
    kind: TreeKind,
    trees: &mut Vec<Tree>,
    directories_left_alone: &mut Vec<NotABuildTree>,
) {
    // What: `not_a_build_tree(&path)` is the directory as one this pass leaves alone, or nothing when it holds anything Cargo writes.
    // Why: the question is asked once for both layouts, and it never answers a directory a build wrote into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = notABuildTree(path);
    // ```
    match not_a_build_tree(&path) {
        // What: `Some(left)` keeps the directory in the list the pass names, and adds no tree.
        // Why: such a directory is never judged and never removed, and the list is what the pass says about it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (left !== undefined) { directoriesLeftAlone.push(left); return; }
        // ```
        Some(left) => directories_left_alone.push(left),
        // What: `None` answers the tree, as the listing answered every directory below a shard before this question existed.
        // Why: the pass judges and may remove it exactly as it did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // trees.push({ path, kind });
        // ```
        None => trees.push(Tree {
            path,
            kind,
        }),
    }
}

/// What:
/// `fn listed(directory: &Path, folders_not_listed: &mut Vec<NotRead>) -> Vec<PathBuf>` lists the subfolders of one folder of the
/// base,
/// and keeps the answer of a folder it could not list.
/// Why:
/// A listing that failed is not a folder that holds nothing,
/// and one place keeps the failure so every level of both layouts answers it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed = (directory: string, foldersNotListed: NotRead[]): string[] => { const read = directoriesRead(directory); if ('notRead' in read) { foldersNotListed.push(read.notRead); return []; } return read.directories; };
/// ```
fn listed(
    directory: &Path,
    folders_not_listed: &mut Vec<NotRead>,
) -> Vec<PathBuf> {
    // What: `directories_read(directory)` answers the subfolders, or the folder and why it could not be listed.
    // Why: `directories_of` answers an empty list for a failure, which is the reading this fix removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = directoriesRead(directory);
    // ```
    return match directories_read(directory) {
        Ok(found) => found,
        // What: the folder and its reason are kept, and an empty list is answered so the walk goes on with the folders it could read.
        // Why: one unlistable shard must not stop the pass from judging the rest of the base.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err: foldersNotListed.push(notRead); return [];
        // ```
        Err(not_read) => {
            folders_not_listed.push(not_read);
            Vec::new()
        }
    };
}
