//! What:
//! The downloads that sit directly inside `<toolchain root>/downloads`,
//! which is the flat layout,
//! and the removal of every one of them that no install is writing and no process holds.
//! Why:
//! The flat names are what an earlier release wrote,
//! `<tool id>-<version>-<file>` directly inside that folder instead of under
//! `<toolchain root>/downloads/<tool>/<version>/`
//! (`published_archive.rs` says so where it removes a version's own downloads),
//! and this build still writes two downloads there:
//! the wheel the `uv` route installs `mpm` from (`install_managers.rs`) and the Android command-line tools archive
//! (`install_rust_android.rs`).
//! Nothing reads a flat name a second time:
//! the wheel goes to `uv tool install` in the same step that downloads it,
//! the Android archive is unpacked in the same step,
//! and both are downloaded again by the next install of that version,
//! so a finished one costs its bytes for ever.
//! The owner answered "Delete flat downloads (Recommended)"
//! (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 49 and 50),
//! and set no size bound and no age floor for it:
//! what goes is decided by fact alone,
//! whether anything shows an install is still writing the file
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! lines 8214 to 8221).
//! Three facts therefore keep a file:
//! a name an install writes before it renames (the `.download` suffix),
//! a descriptor a running process holds on it,
//! and a folder,
//! which is a version's own downloads and is judged with that version.
//! Every other entry that is a regular file goes,
//! and each path this pass removes is named by the command's own report,
//! because the removal answers with the paths it took.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-flat-downloads-a-finished-install-left.ts
//! export function pruneFlatDownloads(toolchainRoot: string, dryRun: boolean, removed: string[], running: WhatTheRunningProcessesHold): void;  // throws
//! function theNameIsAnInstallsTemporaryName(path: string): boolean;
//! ```

/// Imports `fs` from `std`,
/// whose two calls here list the folder and remove one file.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a folder or a file that is not there apart from one this run may not read.
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`:
/// the borrowed toolchain root a pass names,
/// and the owned paths the listing is gathered in and the report is answered with.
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
/// Imports `file_name_text` from `super::super::util`,
/// which is the name a path ends with as owned text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fileNameText } from '../util.ts';
/// ```
use super::super::util::file_name_text;
/// Imports the restatement of a failure that follows a removal,
/// which says what this run had already removed.
use super::what_a_failed_run_says_it_removed::after_removing;
/// Imports the one read of this account's processes,
/// which keeps a file a running process holds.
use super::what_the_running_processes_hold::WhatTheRunningProcessesHold;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The folder directly under the toolchain root that holds downloads,
/// which is the same folder `layout/install_directories.rs` builds a version's own downloads in.
/// Why:
/// The flat files sit directly inside it,
/// so the removal has to name this one folder and not the per-version folders below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DOWNLOADS_DIRECTORY_NAME = 'downloads';
/// ```
const THE_DOWNLOADS_DIRECTORY_NAME: &str = "downloads";

/// What:
/// The text an install appends to a download's final name while it is still writing that download,
/// and the text it renames away before the install goes on.
/// Why:
/// A file whose name ends with this is a download an install may still be writing,
/// so the removal keeps it whatever else it sees:
/// `install_support/the_download_a_lock_checks.rs` writes `<file>.download`,
/// hashes what streams in,
/// and renames it into place only on a match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SUFFIX_AN_INSTALL_WRITES_BEFORE_IT_RENAMES = '.download';
/// ```
const THE_SUFFIX_AN_INSTALL_WRITES_BEFORE_IT_RENAMES: &str = ".download";

/// What:
/// Whether the file at `path` carries the name an install writes its download under before it renames it,
/// which is the proof that an install may still be writing it.
/// Why:
/// The suffix is the only record an install leaves beside the file it is writing,
/// and the removal must keep such a file without asking the file system anything else,
/// because the install is about to rename it into the place the next install reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNameIsAnInstallsTemporaryName(path: string): boolean {
///   return fileNameText(path).endsWith(THE_SUFFIX_AN_INSTALL_WRITES_BEFORE_IT_RENAMES);
/// }
/// ```
fn the_name_is_an_installs_temporary_name(path: &Path) -> bool {
    // What: the text of the path's own last component, owned so the comparison below can use it.
    // Why: only the name carries the suffix, and the folders above it say nothing about an install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = fileNameText(path);
    // ```
    let name: String = file_name_text(path);
    // What: whether that name ends with the text an install appends while it downloads.
    // Why: a name that ends with it is a download an install may still be writing, and this pass keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return name.endsWith(THE_SUFFIX_AN_INSTALL_WRITES_BEFORE_IT_RENAMES);
    // ```
    return name.ends_with(THE_SUFFIX_AN_INSTALL_WRITES_BEFORE_IT_RENAMES);
}

/// What:
/// Removes (or,
/// with `dry_run`,
/// lists) every flat download under `toolchain_root` that nothing shows an install is still writing or reading,
/// and adds each path it took to `removed`.
/// Why:
/// This is the removal the owner asked for,
/// and it runs as a step of the pass a person already starts,
/// so one `prune --toolchain` takes every one of them and a `--dry-run` names them without touching one.
/// A folder directly inside `downloads` is a version's own downloads,
/// which go with their version and are never this step's;
/// a file a process holds is one a program is reading right now;
/// and a name ending in the suffix an install writes before it renames belongs to that install.
/// A listing this run cannot read is a failure and names the folder,
/// because a pass that removed nothing and said nothing would read as a folder with no flat download in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pruneFlatDownloads(toolchainRoot: string, dryRun: boolean, removed: string[], running: WhatTheRunningProcessesHold): void  // throws
/// ```
pub(super) fn prune_flat_downloads(
    toolchain_root: &Path,
    dry_run: bool,
    removed: &mut Vec<PathBuf>,
    running: &WhatTheRunningProcessesHold,
) -> Result<(), ToolchainError> {
    // What: the folder the flat downloads sit in, `<toolchain root>/downloads`.
    // Why: the listing below reads exactly one level of it, so this is the one path the step is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const downloads = join(toolchainRoot, THE_DOWNLOADS_DIRECTORY_NAME);
    // ```
    let downloads: PathBuf = toolchain_root.join(THE_DOWNLOADS_DIRECTORY_NAME);
    // What: the folder's own entries, or the file system's refusal to list it.
    // Why: a machine whose first install has not run holds no such folder and nothing to remove,
    //  while a folder this run may not read is a failure it has to say rather than a folder it read as empty.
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
    // What: the flat downloads to remove, gathered before one of them is taken.
    // Why: the questions below read one entry each,
    //  and a file taken while the listing is still being read would be a removal this run cannot report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flat: string[] = [];
    // ```
    let mut flat: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        // What: the entry's own path, which is the path the removal takes and the report names.
        // Why: `downloads` is one folder deep, so an entry's path is a flat download's path and nothing else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = entry.path;
        // ```
        let path: PathBuf = entry.path();
        // What: whether the entry is a regular file, asked of the entry itself and not of what a link names.
        // Why: a folder is a version's own downloads and a symbolic link is another install's business,
        //  so only a regular file is a flat download this step may judge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isARegularFile = lstatSync(path).isFile();
        // ```
        let is_a_regular_file: bool = entry
            .file_type()
            .map(|kind| return kind.is_file())
            .unwrap_or(false);
        if !is_a_regular_file {
            continue;
        }
        // What: whether the name is the one an install writes its download under before it renames it.
        // Why: such a file belongs to an install that is still writing it, and this pass keeps it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (theNameIsAnInstallsTemporaryName(path)) continue;
        // ```
        if the_name_is_an_installs_temporary_name(&path) {
            continue;
        }
        // What: whether a running process holds this file, as the one read of the process table answered it.
        // Why: a program reading a download right now is the install or the unpacking that file is for,
        //  and a removal would unlink it under that program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (running.keeps(path)) continue;
        // ```
        if running.keeps(&path) {
            continue;
        }
        flat.push(path);
    }
    flat.sort();
    for path in flat {
        if !dry_run {
            // What: the removal of one flat download, whose answer decides whether the report names it.
            // Why: a file another run took first is no failure and no deletion of this run,
            //  and any other failure has to name the file and what this run already removed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { unlinkSync(path); } catch (error) { if (error.code === 'ENOENT') continue; throw error; }
            // ```
            match fs::remove_file(&path) {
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
