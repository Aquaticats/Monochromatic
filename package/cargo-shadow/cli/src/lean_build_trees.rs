//! What:
//! The trees of a host Cargo build base:
//! how to list them in both layouts,
//! find the profile directories inside one,
//! and tell a directory that holds nothing of Cargo's from a build tree.
//! Why:
//! The whole-folder step lists the host build base in both layouts
//! (`~/.cargo/build/<xx>/<key>` and `~/.cargo/build/toolchain/<name>/<xx>/<key>`),
//! and the units pass reads the same trees.
//! A directory below a shard of the base that holds no profile directory,
//! none of the files Cargo writes at a build directory's top and no ledger is not a build tree:
//! the listing answers it as one the pass leaves alone,
//! so no pass judges it and no pass removes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function listTrees(base: string): Tree[]
//! ```

/// The deadline of walks.
use crate::lean_identity::Deadline;

/// The listing of one directory,
/// and the answer a folder this pass could not list gives.
mod directory_listing;
/// The trees of both layouts of the base,
/// and the folders of it this pass could not list.
mod list_trees;
/// Which directories of a tree are profile directories.
mod profile_directories;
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
    list_trees_with_memory,
    list_trees_with_memory_and_roots,
    list_trees_with_the_folders_not_listed,
};
/// Re-exports the profile directories of a tree.
pub use self::profile_directories::{
    INSIDE_PROFILE,
    PROFILE_DEPTH,
    profile_dirs_of,
    profile_dirs_of_keyed,
    profile_without_a_lock_file,
};
/// Re-exports the question whether a directory of the base is a build tree,
/// the answer for one that is not,
/// and the names of the files Cargo writes at a build directory's top.
pub use self::what_a_build_tree_holds::{
    CACHE_DIRECTORY_TAG_FILE,
    NotABuildTree,
    RUSTC_INFORMATION_FILE,
    not_a_build_tree,
};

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
    pub path: std::path::PathBuf,
    /// Its layout.
    pub kind: TreeKind,
}

/// What:
/// `pub fn profile_dirs_at(tree: &Path, deadline: &Deadline)` is `profile_dirs_of`,
/// exported under one name for callers that only need profile paths.
/// Why:
/// Keeping the one implementation here avoids a second walk over the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const profileDirsAt = profileDirsOf
/// ```
pub fn profile_dirs_at(
    tree: &std::path::Path,
    deadline: &Deadline,
) -> Result<Vec<std::path::PathBuf>, WalkUnknown> {
    return profile_dirs_of(tree, deadline);
}
