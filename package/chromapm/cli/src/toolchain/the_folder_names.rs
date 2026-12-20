//! What:
//! The one place that says what the folders a checkout keeps under `.cache` are called:
//! the exposure folder whose links are a checkout's `PATH` entry,
//! and the launcher folder that holds the per-tree launchers and their records.
//! Why:
//! The folders carry the tool's own name (`chromapm-bin` and `chromapm-launchers`) after the decision of 2026-12-17
//! retired the older names in its second step.
//! A name written twice drifts,
//! so every path,
//! message and test asks this module for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const EXPOSURE_DIRECTORY_NAME = 'chromapm-bin'
//! export const LAUNCHER_DIRECTORY_NAME = 'chromapm-launchers'
//! ```

/// What:
/// The name of the gitignored folder a checkout keeps its tool state in.
/// Why:
/// Both the exposure folder and the launcher folder sit directly under it.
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
