//! What:
//! The one place that says what the folders a checkout keeps under `.cache` are called:
//! the exposure folder whose links are a checkout's `PATH` entry,
//! and the launcher folder that holds the per-tree launchers and their records.
//! Why:
//! The folders took the tool's own name (`chromapm-bin` and `chromapm-launchers`),
//! and during the first step of `doc/decision/chromapm-adoption.md` the older names stay as symbolic links to them
//! so shells,
//! agents and services that still name the older folders keep finding every tool.
//! A name written twice drifts,
//! so every path,
//! message and test asks this module for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const EXPOSURE_DIRECTORY_NAME = 'chromapm-bin'
//! export const LAUNCHER_DIRECTORY_NAME = 'chromapm-launchers'
//! export const LEGACY_EXPOSURE_DIRECTORY_NAME = 'toolchain-bin'
//! export const LEGACY_LAUNCHER_DIRECTORY_NAME = 'toolchain-launchers'
//! ```

/// What:
/// The name of the gitignored folder a checkout keeps its tool state in.
/// Why:
/// Both the exposure folder and the launcher folder sit directly under it,
/// and their older names are replaced by links in the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CACHE_DIRECTORY_NAME = '.cache'
/// ```
pub const CACHE_DIRECTORY_NAME: &str = ".cache";

/// What:
/// The name of the folder whose symbolic links are the checkout's exposure farm.
/// Why:
/// The decision of 2026-12-17 names it `chromapm-bin`,
/// and the IDE launcher reads its relative path from `bin --json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPOSURE_DIRECTORY_NAME = 'chromapm-bin'
/// ```
pub const EXPOSURE_DIRECTORY_NAME: &str = "chromapm-bin";

/// What:
/// The name of the folder that holds the per-tree launchers and their launch records.
/// Why:
/// The decision of 2026-12-17 names it `chromapm-launchers`,
/// beside the exposure folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAUNCHER_DIRECTORY_NAME = 'chromapm-launchers'
/// ```
pub const LAUNCHER_DIRECTORY_NAME: &str = "chromapm-launchers";

/// What:
/// The older name of the exposure folder,
/// kept as a symbolic link to `chromapm-bin` during the first step of the decision.
/// Why:
/// A process started before an install still names the older folder,
/// and the decision keeps that name usable until the second step removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEGACY_EXPOSURE_DIRECTORY_NAME = 'toolchain-bin'
/// ```
pub const LEGACY_EXPOSURE_DIRECTORY_NAME: &str = "toolchain-bin";

/// What:
/// The older name of the launcher folder,
/// kept as a symbolic link to `chromapm-launchers` during the first step of the decision.
/// Why:
/// An older checkout's chromapm and a launcher already copied into a worktree still reach the folder by this name,
/// which resolves through the link into the new folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEGACY_LAUNCHER_DIRECTORY_NAME = 'toolchain-launchers'
/// ```
pub const LEGACY_LAUNCHER_DIRECTORY_NAME: &str = "toolchain-launchers";

/// What:
/// The exposure folder's path relative to a checkout,
/// as `bin --json` reports it and the IDE launcher reads it.
/// Why:
/// `bin --json` prints this one spelling,
/// and the repository's mise environment lists the same path on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPOSURE_DIR_RELATIVE = '.cache/chromapm-bin'
/// ```
pub const EXPOSURE_DIR_RELATIVE: &str = ".cache/chromapm-bin";
