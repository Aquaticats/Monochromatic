//! What:
//! The downloaded archives kept under `<toolchain root>/downloads/<tool>/<version>/`,
//! and the removal of every one of them that no install is still writing
//! and no readable process record names.
//! Why:
//! An archive that was downloaded and unpacked is no copy a program can be using:
//! the unpacked copy in the version directory is what programs run and map,
//! while the archive is only stored bytes kept for a possible reuse,
//! so the owner decided on 2026-12-23 that such an archive goes with the next pass.
//! A directory holding a file whose name ends `.download` stays,
//! the name an install writes while it is still downloading and before it renames the file into place,
//! and a directory a readable process record names stays,
//! which keeps an archive an install is unpacking while that install's process reads it.
//! A dry run lists the directories it would take and removes none.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-version-downloads-a-finished-install-left.ts
//! export function pruneVersionDownloads(toolchainRoot: string, dryRun: boolean, removed: string[]): void;  // throws
//! ```

/// Imports `fs` from `std`,
/// whose calls list `downloads` and remove one version's archive directory.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a download directory that is gone apart from one this run may not remove.
use std::io::ErrorKind;
/// Imports the borrowed toolchain root a pass names,
/// and the owned paths the report is answered with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the segment check a version directory name must pass,
/// so a crafted name never makes a removal reach outside `downloads`.
use super::super::segment::check_version;
/// Imports `file_name_text` from `super::super::util`,
/// which is the name a path ends with as owned text.
use super::super::util::file_name_text;
/// Imports the restatement of a failure that follows a removal,
/// which says what this run had already removed.
use super::what_a_failed_run_says_it_removed::after_removing;
/// Imports the read of this account's processes,
/// which keeps an archive a readable process record names.
use super::what_the_running_processes_hold::WhatTheRunningProcessesHold;
/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The text an install appends to a download's final name while it is still writing that download.
/// Why:
/// A directory holding a file with this suffix belongs to an install that is still writing it,
/// so this pass keeps the whole directory rather than take the file under that install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SUFFIX_AN_INSTALL_WRITES_BEFORE_IT_RENAMES = '.download';
/// ```
const THE_SUFFIX_AN_INSTALL_WRITES_BEFORE_IT_RENAMES: &str = ".download";

/// What:
/// Removes (or,
/// with `dry_run`,
/// lists) every version's directory of downloaded archives under `toolchain_root/downloads`
/// that holds no file an install is still writing and no readable process record names.
/// Why:
/// An archive that was downloaded and unpacked is no copy a program can be using,
/// and the installed version directory is the copy programs run and map.
/// The pass looks at every direct child of `downloads` as a tool directory,
/// and every direct child of that as a version directory whose name must be a plain version segment,
/// so a removal cannot reach outside the downloads directory.
/// A directory holding a file whose name ends `.download` is kept whole:
/// an install is still writing that file and will rename it when its digest matches.
/// A listing failure names the folder and stops the run,
/// because a pass that silently skipped a folder it could not read would leave bytes a person expects reclaimed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pruneVersionDownloads(toolchainRoot: string, dryRun: boolean, removed: string[], running: WhatTheRunningProcessesHold): void  // throws
/// ```
pub(super) fn prune_version_downloads(
    toolchain_root: &Path,
    dry_run: bool,
    removed: &mut Vec<PathBuf>,
    running: &WhatTheRunningProcessesHold,
) -> Result<(), ToolchainError> {
    // What: the folder the per-version downloads are kept in, `<toolchain root>/downloads`.
    // Why: the two listings below read exactly its tool and version children.
    let downloads: PathBuf = toolchain_root.join("downloads");
    // What: the tool directories inside `downloads`, or nothing when there are no downloads yet.
    // Why: a store whose first install has not downloaded anything has no such folder.
    let tools = match fs::read_dir(&downloads) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(after_removing(
                ToolchainError::failure(format!(
                    "cannot list {} for the downloaded archives a finished install left there: {error}",
                    shown_in_a_sentence(&downloads)
                )),
                removed,
            ));
        }
    };
    let mut candidates: Vec<PathBuf> = Vec::new();
    for tool in tools.flatten() {
        // What: the tool directory's path, which holds one directory per version.
        // Why: the version directories are its direct children.
        let tool_path: PathBuf = tool.path();
        let is_a_directory: bool = match tool.file_type() {
            Ok(kind) => kind.is_dir(),
            Err(_) => false,
        };
        if !is_a_directory {
            continue;
        }
        // What: the version directories inside this tool's downloads, or nothing when this run cannot list them.
        // Why: a tool directory this run cannot list is named as a failure rather than skipped silently.
        let versions = match fs::read_dir(&tool_path) {
            Ok(found) => found,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(after_removing(
                    ToolchainError::failure(format!(
                        "cannot list {} for the downloaded archives a finished install left there: {error}",
                        shown_in_a_sentence(&tool_path)
                    )),
                    removed,
                ));
            }
        };
        for version in versions.flatten() {
            // What: the version directory's path, which is the path the report names if it goes.
            // Why: one directory holds one version's downloaded archives and nothing else.
            let version_path: PathBuf = version.path();
            let is_a_version_directory: bool = match version.file_type() {
                Ok(kind) => kind.is_dir(),
                Err(_) => false,
            };
            if !is_a_version_directory {
                continue;
            }
            // What: the directory's own name as text, checked before the path is judged.
            // Why: a name that is not a plain version segment is no directory this build wrote.
            let name: String = file_name_text(&version_path);
            if check_version(&name).is_err() {
                continue;
            }
            // What: whether any file directly inside is a download an install is still writing.
            // Why: such a file belongs to an install between its first byte and its rename,
            //  so the whole directory stays until that install finishes.
            if holds_a_download_still_being_written(&version_path) {
                continue;
            }
            // What: whether a readable process record names a file inside this version's downloads.
            // Why: an install unpacking the archive holds or names it, while an archive no process shows is free to go.
            if running.keeps(&version_path) {
                continue;
            }
            candidates.push(version_path);
        }
    }
    candidates.sort();
    for version_path in candidates {
        if !dry_run {
            match fs::remove_dir_all(&version_path) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(after_removing(
                        ToolchainError::failure(format!(
                            "cannot remove the downloaded archives {} a finished install left: {error}",
                            shown_in_a_sentence(&version_path)
                        )),
                        removed,
                    ));
                }
            }
        }
        removed.push(version_path);
    }
    return Ok(());
}

/// What:
/// Whether the directory at `directory` holds a file whose name ends with the suffix an install writes while
/// downloading.
/// Why:
/// A live install writes `<file>.download` in the version's download directory and renames it only on a match,
/// so the directory is not this pass's to remove while that file is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsADownloadStillBeingWritten(directory: string): boolean {
///   let entries = []; try { entries = readdirSync(directory); } catch { return true; }
///   return entries.some((name) => name.endsWith('.download'));
/// }
/// ```
fn holds_a_download_still_being_written(directory: &Path) -> bool {
    // What: the entries of the version's download directory, or a state treated as still written when unreadable.
    // Why: a directory this pass may not read is no directory it can prove finished, so it stays.
    let entries = match fs::read_dir(directory) {
        Ok(found) => found,
        Err(_) => return true,
    };
    for entry in entries.flatten() {
        // What: the entry's name as text, which carries the suffix an install writes.
        // Why: only the file name tells a half-written download from a completed archive.
        let name: String = file_name_text(&entry.path());
        if name.ends_with(THE_SUFFIX_AN_INSTALL_WRITES_BEFORE_IT_RENAMES) {
            return true;
        }
    }
    return false;
}

/// The unit tests of this removal,
/// on a disposable folder's own download directories.
#[cfg(test)]
#[path = "the_version_downloads_a_finished_install_left_tests.rs"]
mod tests;
