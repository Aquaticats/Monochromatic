//! What:
//! The two removals of a crate's directory tree that are not a version directory:
//! its `current` link when it would dangle,
//! and its own directory once every version is gone.
//! Why:
//! A link left naming a version this run deletes would dangle once the deletions run,
//! and removing the link first leaves a run killed at any later point with no link rather than a dangling one.
//! A crate directory is removed only when it is empty,
//! so a version another run installed after the scan that decided this crate holds none stays.
//! They sit in a file of their own because the prune next to them is longer than a person reads at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-current-link-and-the-empty-crate-directory.ts
//! export function removeCurrentLink(toolchainRoot: string, crateName: string, removals: [string, string, string][], unlinked: string[]): void;
//! export function removeCrateDirectory(crateDir: string): void;
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`.
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the link that names the version that runs,
/// and the version that link names now.
use super::super::super::cargo_installs::{
    current_link,
    running_version,
};
/// Imports `ToolchainError` from `super::super::super::error`.
use super::super::super::error::ToolchainError;
/// Imports what a failed run says it removed.
use super::super::what_a_failed_run_says_it_removed::after_removing;
/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Removes a crate's `current` link when it names a version this run deletes or one that is already gone,
/// and records the link in `unlinked`.
/// Why:
/// When no version of the crate remains,
/// the link would name a directory this run deletes;
/// removing it first leaves a run killed at any later point with no link rather than a dangling one.
/// A link that names a version which still exists and is not one of the deletions belongs to another
/// command's install,
/// so it is left alone.
/// The check is one `read_link` and one `metadata`:
/// no lock,
/// no wait,
/// and the instant between the check and the unlink is the one window left.
/// This pass runs before any version directory is removed,
/// so `unlinked` is everything the run has deleted
/// when a later crate's link cannot be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeCurrentLink(toolchainRoot: string, crateName: string, removals: [string, string, string][], unlinked: string[]): void  // throws
/// ```
pub(super) fn remove_current_link(
    toolchain_root: &Path,
    crate_name: &str,
    removals: &[(String, String, PathBuf)],
    unlinked: &mut Vec<PathBuf>,
) -> Result<(), ToolchainError> {
    let link: PathBuf = current_link(toolchain_root, crate_name);
    let named: String = match running_version(toolchain_root, crate_name) {
        Some(named) => named,
        // No link to read, or one whose name this run cannot take: nothing here is this run's to remove.
        None => return Ok(()),
    };
    let mut going: bool = false;
    for (crate_of_removal, version, _directory) in removals {
        if crate_of_removal == crate_name && version == &named {
            going = true;
            break;
        }
    }
    if !going && fs::metadata(&link).is_ok() {
        return Ok(());
    }
    return match fs::remove_file(&link) {
        Ok(()) => {
            unlinked.push(link);
            Ok(())
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(after_removing(
            ToolchainError::failure(format!(
                "cannot remove {}: {error}",
                shown_in_a_sentence(&link)
            )),
            unlinked,
        )),
    };
}

/// What:
/// Removes a crate directory when it is empty.
/// Why:
/// `remove_dir_all` would carry away a version another run installed after the scan that decided this crate
/// holds none,
/// and that version may be one a lock names.
/// A directory that is no longer empty is another run's work,
/// so it stays and this is not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeCrateDirectory(crateDir: string): void  // throws
/// ```
pub(super) fn remove_crate_directory(crate_dir: &Path) -> Result<(), ToolchainError> {
    return match fs::remove_dir(crate_dir) {
        Ok(()) => Ok(()),
        // `ENOTEMPTY`: something arrived after the scan, and the directory is not this run's to remove.
        Err(error) if error.kind() == ErrorKind::DirectoryNotEmpty => Ok(()),
        // Already gone, so there is nothing left to remove.
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot remove {}: {error}",
            shown_in_a_sentence(crate_dir)
        ))),
    };
}
