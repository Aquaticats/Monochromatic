//! What:
//!     Builds the plain message when no crate matched a bare package name.
//! Why:
//!     Rule `DGT` asks the message to name the input,
//!     every place searched,
//!     every skipped repository path,
//!     and every way to choose a crate directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function packageNotFoundError(name: string, cwd: string, absence: WorkspaceAbsence, repository: RepositoryLookup): CliError
//! ```

/// What:
///     `CliError` carries the lookup failure message for standard error.
/// Why:
///     The entry point prints one tool error with the program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `SkippedRepositoryEntry` is one repository path the scan could not read or parse.
/// Why:
///     The not-found message names each skipped path and its problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SkippedRepositoryEntry } from './repository_crate_search.ts';
/// ```
use crate::repository_crate_search::SkippedRepositoryEntry;
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
/// Why:
///     The message receives borrowed paths and stores owned workspace and repository roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     The reason the current workspace had no match for a bare package name.
/// Why:
///     The not-found message names whether a Cargo workspace was absent
///     or existed at a root and held no package of that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkspaceAbsence =
///   | { kind: 'no-manifest'; currentDirectory: string }
///   | { kind: 'no-package'; workspaceRoot: string };
/// ```
pub(crate) enum WorkspaceAbsence {
    /// No `Cargo.toml` stands at or above the start folder.
    NoManifest {
        /// Folder where the upward manifest walk started.
        current_directory: PathBuf,
    },
    /// Cargo metadata ran and its workspace held no package with that name.
    NoPackage {
        /// Root folder of the Cargo workspace Cargo read.
        workspace_root: PathBuf,
    },
}

/// What:
///     The repository search facts passed back to the not-found message.
/// Why:
///     The caller needs the repository root and skipped entries only when no match or folder was found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositorySearchInfo = {
///   repositoryRoot: string | undefined;
///   skipped: SkippedRepositoryEntry[];
/// };
/// ```
pub(crate) struct RepositorySearchInfo {
    /// Nearest repository root found above the current folder,
    /// when one exists.
    pub(crate) repository_root: Option<PathBuf>,
    /// Repository folders and manifests skipped during the scan.
    pub(crate) skipped: Vec<SkippedRepositoryEntry>,
}

/// What:
///     `package_not_found_error` builds the plain message naming every place looked and every skipped path.
/// Why:
///     Rule `DGT` asks a failed lookup to name the input,
///     explain what was searched,
///     and give every way to choose a crate directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageNotFoundError(name: string, cwd: string, absence: WorkspaceAbsence, repo: RepositorySearchInfo): CliError {
///   // list the workspace look, repository location, skipped entries, and path hint
/// }
/// ```
pub(crate) fn package_not_found_error(
    name: &str,
    current_directory: &Path,
    workspace_absence: &WorkspaceAbsence,
    repository_lookup: &RepositorySearchInfo,
) -> CliError {
    let workspace_place: String = match workspace_absence {
        WorkspaceAbsence::NoManifest {
            current_directory: start,
        } => format!(
            "none found: no Cargo.toml at or above {}, so the current folder is not in a readable Cargo workspace",
            start.display()
        ),
        WorkspaceAbsence::NoPackage {
            workspace_root,
        } => format!(
            "the Cargo workspace at {}, where no package named {name:?} exists",
            workspace_root.display()
        ),
    };
    let repository_place: String = match &repository_lookup.repository_root {
        Some(root) => format!(
            "the repository at {}, package/*/*/Cargo.toml",
            root.display()
        ),
        None => format!(
            "no repository root was found at or above {} (no mise.toml with [monorepo])",
            current_directory.display()
        ),
    };
    let skipped_text: String = if repository_lookup.skipped.is_empty() {
        String::from("no repository manifests were skipped")
    } else {
        let mut entries: Vec<String> = Vec::new();
        for entry in &repository_lookup.skipped {
            entries.push(format!(
                "{} ({})",
                entry.path.display(),
                entry.problem.replace('\n', " ")
            ));
        }
        format!(
            "skipped unreadable or unparsable repository entries: {}",
            entries.join("; ")
        )
    };
    return CliError::new(format!(
        "no package named {name:?}: searched the current Cargo workspace ({workspace_place}) and the repository ({repository_place}); {skipped_text}; pass a path to the crate folder or its Cargo.toml, which always works"
    ));
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "crate_lookup_message_tests.rs"]
mod tests;
