//! What:
//!  The source files the code that runs as root can reach,
//!  and the other crates that code names.
//! Why:
//!  Replacing root's copy of the program needs a touch of a security key,
//!  so the release asks whether any source file root's modes reach changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const reach = reachOf(crateTree);
//! ```

/// Import the ordered map and set types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const files = new Map<string, string>();
/// // const reached = new Set<string>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// The repository path prefix of this crate's source folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sourcePrefix = 'package/git-policy/cli/src/';
/// ```
pub const SOURCE_PATH_PREFIX: &str = "package/git-policy/cli/src/";

/// The folder of this crate that holds the code root's modes start in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootFolder = 'removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins';
/// ```
pub const ROOT_HANDLER_FOLDER: &str = "removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins";

/// One commit's Cargo manifest and source files of this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateTree = { manifest: string; files: Map<string, string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateTree {
    /// The crate's `Cargo.toml` text.
    pub manifest: String,
    /// Every `.rs` file below the source folder,
    /// keyed by its slash-separated path under it.
    pub files: BTreeMap<String, String>,
}

/// What root's code can reach in one crate tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reach = { files: Set<string>; otherCrates: Set<string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    /// Every source file root's code can reach,
    /// as a path under the source folder.
    pub files: BTreeSet<String>,
    /// Every other project crate root's code names.
    pub other_crates: BTreeSet<String>,
}

/// The repository path of one source file under this crate's `src` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryPathOf = (sourceFile: string) => `package/git-policy/cli/src/${sourceFile}`;
/// ```
pub fn repository_path_of(source_file: &str) -> String {
    return format!("{SOURCE_PATH_PREFIX}{source_file}");
}

/// The source files root's code reaches in one crate tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reachOf(tree: CrateTree): Reach
/// ```
pub fn reach_of(_tree: &CrateTree) -> Result<Reach, String> {
    // What: the reach left out returns no files, so the first test sees nothing found.
    // Why:  the test-first step shows the reach test red before the walk is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { files: new Set(), otherCrates: new Set() };
    // ```
    return Ok(Reach {
        files: BTreeSet::new(),
        other_crates: BTreeSet::new(),
    });
}
