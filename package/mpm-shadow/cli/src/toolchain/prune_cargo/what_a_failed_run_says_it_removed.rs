//! What:
//! The words a failed prune leaves behind:
//! the error it stopped at,
//! restated with everything this run had already removed,
//! the directory a recursive removal left partly gone,
//! and the removal of one version directory.
//! Why:
//! The report is the only place a person learns what a failed run deleted,
//! so a failure after a removal must name what is gone and never say that nothing was deleted,
//! and a copy another prune took first is no failure at all.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function afterRemoving(error: ToolchainError, removed: string[]): ToolchainError;
//! function partlyRemoved(directory: string, error: Error, removed: string[]): ToolchainError;
//! function removeAVersionDirectory(path: string, removed: string[]): boolean;
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports the directory types a removal is held in.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// What:
/// `error`,
/// restated with what this run has already removed from the tree.
/// Why:
/// The report is the only place a person learns what a failed run deleted,
/// so a failure after a removal must name what is gone and never say that nothing was deleted.
pub(crate) fn after_removing(
    error: ToolchainError,
    removed: &[PathBuf],
) -> ToolchainError {
    if removed.is_empty() {
        return ToolchainError {
            kind: error.kind,
            message: format!("{}; nothing was deleted", error.message),
        };
    }
    let message: String = format!(
        "{}; already removed: {}",
        error.message,
        paths_named(removed)
    );
    return ToolchainError {
        kind: error.kind,
        message,
    };
}

/// What:
/// The failure of a recursive removal,
/// which may already have unlinked part of the tree,
/// with what else this run removed.
/// Why:
/// `remove_dir_all` unlinks what it can before it stops,
/// and the directory never reaches the list of removed directories,
/// so the report must name it and say that part of it may be gone,
/// whatever that list holds.
pub(super) fn partly_removed(
    directory: &Path,
    error: &std::io::Error,
    removed: &[PathBuf],
) -> ToolchainError {
    let mut message: String = format!(
        "cannot remove {}: {error}; part of it may be gone",
        directory.display()
    );
    if !removed.is_empty() {
        message.push_str(&format!(", and already removed: {}", paths_named(removed)));
    }
    return ToolchainError::failure(message);
}

/// The removed directories as one list of paths,
/// for a report.
fn paths_named(removed: &[PathBuf]) -> String {
    return removed
        .iter()
        .map(|path| return path.display().to_string())
        .collect::<Vec<String>>()
        .join(", ");
}

/// What:
/// Removes the version directory at `path`,
/// answering whether this run unlinked it,
/// and saying what a failed removal left.
/// Why:
/// Two `prune --toolchain` runs read the same locks and plan the same copy,
/// so the second one's removal meets a path the first has taken:
/// that is the outcome both runs wanted,
/// and a run that stopped there would leave its remaining deletions undone and print a failure about a copy that is
/// gone (L-1 of the second-pass read of `0.2.7-alpha.31`).
/// A copy another run took is not counted as this run's deletion,
/// because the report a person reads says what this run did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAVersionDirectory(path: string, removed: string[]): boolean  // throws
/// ```
pub(super) fn remove_a_version_directory(
    path: &Path,
    removed: &[PathBuf],
) -> Result<bool, ToolchainError> {
    return match fs::remove_dir_all(path) {
        Ok(()) => Ok(true),
        // What: the path is gone, which is the state the other run left behind it.
        // Why: nothing is left to delete, so this run's remaining deletions are still its work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return false;
        // ```
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(partly_removed(path, &error, removed)),
    };
}

/// What:
/// What a person does about the copy a `prune --toolchain` moved aside and did not finish removing,
/// as the failure that leaves it and the line that prints it both say.
/// Why:
/// The copy sits under a hidden name,
/// so a person who reads the path cannot tell from the name alone who removes it,
/// and the one sentence keeps every message about that name saying the same thing.
/// Every clause is a fact of the passes beside this file:
/// the pass over hidden names removes a name whose remover has ended,
/// it removes a copy a prune moved aside whatever the known locks say,
/// and it leaves a name whose remover cannot be judged,
/// which is a name from another process namespace or one an earlier shape wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHAT_A_LATER_PRUNE_DOES_WITH_A_COPY_IT_MOVED_ASIDE =
///   'the next prune --toolchain in this process namespace, or after a reboot, removes it, and deleting it by hand loses whatever that name holds';
/// ```
pub(super) const WHAT_A_LATER_PRUNE_DOES_WITH_A_COPY_IT_MOVED_ASIDE: &str = "the next `prune --toolchain` in this process namespace, or after a reboot, removes it, and deleting it by hand loses whatever that name holds";
