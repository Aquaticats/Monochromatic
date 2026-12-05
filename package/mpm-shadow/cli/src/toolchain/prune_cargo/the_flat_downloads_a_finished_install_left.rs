//! What:
//! The downloads that sit directly inside `<toolchain root>/downloads`,
//! which is the flat layout,
//! and the removal of every one of them.
//! Why:
//! The owner answered "Delete flat downloads (Recommended)"
//! (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 49 and 50).
//! This is the red half of the round:
//! it deletes every entry of that folder,
//! so the three controls of what stays fail against it and hold the guards this file has yet to gain.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-flat-downloads-a-finished-install-left.ts
//! export function pruneFlatDownloads(toolchainRoot: string, dryRun: boolean, removed: string[]): void;  // throws
//! ```

/// Imports `fs` from `std`,
/// whose two calls here list the folder and remove one entry.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a folder that is not there apart from one this run may not read.
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`:
/// the borrowed toolchain root a pass names,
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
/// Imports the restatement of a failure that follows a removal,
/// which says what this run had already removed.
use super::what_a_failed_run_says_it_removed::after_removing;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Removes (or,
/// with `dry_run`,
/// lists) every entry directly inside `<toolchain root>/downloads`,
/// and adds each path it took to `removed`.
/// Why:
/// This is the removal the round is about,
/// and it runs as a step of the pass a person already starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pruneFlatDownloads(toolchainRoot: string, dryRun: boolean, removed: string[]): void  // throws
/// ```
pub(super) fn prune_flat_downloads(
    toolchain_root: &Path,
    dry_run: bool,
    removed: &mut Vec<PathBuf>,
) -> Result<(), ToolchainError> {
    // What: the folder the flat downloads sit in, `<toolchain root>/downloads`.
    // Why: the listing below reads exactly one level of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const downloads = join(toolchainRoot, 'downloads');
    // ```
    let downloads: PathBuf = toolchain_root.join("downloads");
    // What: the folder's own entries, or the file system's refusal to list it.
    // Why: a machine whose first install has not run holds no such folder and nothing to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readDirSync(downloads); // throws unless the folder is absent
    // ```
    let entries = match fs::read_dir(&downloads) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(after_removing(
                ToolchainError::failure(format!(
                    "cannot list {} for the downloads an earlier release left there: {error}",
                    shown_in_a_sentence(&downloads)
                )),
                removed,
            ));
        }
    };
    for entry in entries.flatten() {
        // What: the entry's own path, which is the path the removal takes and the report names.
        // Why: `downloads` is one folder deep, so an entry's path is a flat download's path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = entry.path;
        // ```
        let path: PathBuf = entry.path();
        // What: whether the entry is a folder, which decides which removal call takes it.
        // Why: a folder has to be removed with everything in it and a file on its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isADirectory = lstatSync(path).isDirectory();
        // ```
        let is_a_directory: bool = entry
            .file_type()
            .map(|kind| return kind.is_dir())
            .unwrap_or(false);
        if !dry_run {
            // What: the removal of one entry, whose answer decides whether the report names it.
            // Why: an entry that is gone is no failure, and any other failure has to name the file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { isADirectory ? rmSync(path, { recursive: true }) : unlinkSync(path); } catch (error) { throw error; }
            // ```
            let result: std::io::Result<()> = if is_a_directory {
                fs::remove_dir_all(&path)
            } else {
                fs::remove_file(&path)
            };
            match result {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(after_removing(
                        ToolchainError::failure(format!(
                            "cannot remove the download {} a finished install left: {error}",
                            shown_in_a_sentence(&path)
                        )),
                        removed,
                    ));
                }
            }
        }
        removed.push(path);
    }
    return Ok(());
}
