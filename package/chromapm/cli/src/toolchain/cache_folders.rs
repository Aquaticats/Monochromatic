//! What:
//! The cache,
//! store and build folders of the package managers for one environment and folder.
//! Why:
//! The Git wrapper's worktree guard and the doctor's coverage check ask chromapm for them,
//! so those programs name uv's,
//! Cargo's and pnpm's folders nowhere themselves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folders = cacheFolders(environment, platform, folder);
//! process.stdout.write(renderCacheFolders(folders));
//! ```

/// Imports the owned operating-system text type,
/// whose value keeps bytes that are no UTF-8.
use std::ffi::OsString;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The platform whose conventions a manager follows.
/// Why:
/// uv and pnpm each keep an older macOS folder,
/// and naming the platform lets one control ask for either answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Platform = 'unix' | 'macos';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Platform {
    /// Linux and every other Unix system but macOS.
    Unix,
    /// macOS.
    MacOs,
}

/// What:
/// One folder,
/// its owner and its kind.
/// Why:
/// A program reading the answer compares folders and names which manager owns one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CacheFolder = { owner: string; kind: string; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheFolder {
    /// The package manager that owns the folder (`uv`,
    /// `cargo` or `pnpm`).
    pub owner: &'static str,
    /// What the folder holds (`cache`,
    /// `store`,
    /// `build`,
    /// `build-script-output` or `registry`).
    pub kind: &'static str,
    /// The folder's path as the environment and folder named it.
    pub path: PathBuf,
}

/// What:
/// The lookup of one environment variable,
/// able to return bytes that are no UTF-8.
/// Why:
/// A path in the environment may hold any byte,
/// and `EnvMap` keeps only text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Variable = (name: string) => Buffer | undefined;
/// ```
pub type Variable<'a> = &'a dyn Fn(&str) -> Option<OsString>;

/// What:
/// The folders uv,
/// Cargo and pnpm use for `variable`,
/// `platform` and `folder`.
/// Why:
/// Both callers read one answer,
/// so neither names a manager's folder rule itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cacheFolders(variable: Variable, platform: Platform, folder?: string): CacheFolder[];
/// ```
pub fn cache_folders(
    _variable: Variable,
    _platform: Platform,
    _folder: Option<&Path>,
) -> Vec<CacheFolder> {
    todo!();
}

/// What:
/// The report text:
/// one tab-separated line per folder with its path percent-encoded.
/// Why:
/// A space,
/// a line break or a byte that is no UTF-8 stays unambiguous on the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function renderCacheFolders(folders: CacheFolder[]): string;
/// ```
pub fn render_cache_folders(_folders: &[CacheFolder]) -> String {
    todo!();
}

/// What:
/// The platform this build runs on.
/// Why:
/// The command answers for its own platform while a control asks for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function platformThisBuildRunsOn(): Platform;
/// ```
pub fn platform_this_build_runs_on() -> Platform {
    todo!();
}

/// The controls of the manager rules.
#[cfg(test)]
#[path = "cache_folders_tests.rs"]
mod tests;
