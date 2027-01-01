//! What:
//!  Narrow option records the source move apply family hands to its functions.
//! Why:
//!  The shared move model is owned by another port family,
//!  so these records carry only the fields each boundary function reads.
//!  Captured from the option shapes in `native-source-folder-move-types.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type MoveOptions = { crateRoot: string; repositoryRoot: string; sourceFolder: string; ... };
//! ```

/// Import sorted maps for the optional child environment.
use std::collections::BTreeMap;
/// Import owned paths.
use std::path::PathBuf;

/// What:
///  `GitContext` names the repository a Git command runs in and its optional environment.
///  Its sibling the full move options carries many fields these commands never read.
/// Why:
///  Every Git-backed step needs only the repository root and the environment a fixture names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitContext = { repositoryRoot: string; gitEnvironment?: NodeJS.ProcessEnv };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitContext {
    /// What:
    ///  `repository_root` is the folder every Git command runs in.
    ///  Its sibling `Path` borrows a value that may not outlive the call.
    /// Why:
    ///  The commands are started with this working directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// repositoryRoot: string;
    /// ```
    pub repository_root: PathBuf,
    /// What:
    ///  `environment` replaces the child environment when a fixture names one.
    ///  Its sibling an empty map would clear variables the production move inherits.
    /// Why:
    ///  A test fixture supplies its stand-in program search path and no real Git state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gitEnvironment?: Record<string, string>;
    /// ```
    pub environment: Option<BTreeMap<String, String>>,
}

/// What:
///  `ApplyOptions` names the crate root and source folder one plan application reads.
///  Its sibling the full move options carries commit and data fields application ignores.
/// Why:
///  Applying a plan resolves symlinks and emptied folders from these two values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ApplyOptions = { crateRoot: string; sourceFolder: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyOptions {
    /// What:
    ///  `crate_root` is the folder every relative planned path stands under.
    ///  Its sibling `Path` borrows a caller path.
    /// Why:
    ///  The plan paths are joined onto it for every disk operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crateRoot: string;
    /// ```
    pub crate_root: PathBuf,
    /// What:
    ///  `source_folder` is the moved folder's path under `src/`.
    ///  Its sibling `&str` borrows a value the caller keeps.
    /// Why:
    ///  The emptied-folder list adds its own folder and its `uses` child.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sourceFolder: string;
    /// ```
    pub source_folder: String,
}
