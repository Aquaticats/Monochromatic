//! What:
//!     Listing the program files in a folder and all its subfolders,
//!     skipping what cannot be read and following links without looping.
//! Why:
//!     A folder rule covers every program under a folder,
//!     and one unreadable directory must not stop the rest of the walk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function programFilesInFolder(folder: string): string[]
//! export function filesWithExtensionInFolder(folder: string, extension: string): string[]
//! ```

/// What:
///     `std::collections::HashSet` is a set of values with fast membership checks.
///     Its sibling `Vec` would make each lookup scan every earlier folder.
/// Why:
///     The walk records each canonical folder it already entered to stop link loops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::HashSet;
/// What:
///     `std::path::{ Path, PathBuf }` are a borrowed filesystem path and an owned one.
///     Its sibling `PathBuf` is what `Path` borrows from.
/// Why:
///     The walk takes one folder path and returns owned paths of the files it found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `crate::error::AccessError` is this crate's error value.
/// Why:
///     A folder that cannot be opened even once is reported with the system's message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::path_text::{ plain_path_text, verbatim_path_text }` convert between path spellings.
/// Why:
///     Filesystem calls use the verbatim form on Windows,
///     while results use plain paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plainPathText, verbatimPathText } from './path_text.ts';
/// ```
use crate::path_text::{
    plain_path_text,
    verbatim_path_text,
};

/// What:
///     `PROGRAM_FILE_EXTENSION` is the extension of a Windows program file,
///     without the dot.
/// Why:
///     Folder rules and lookups deal in `.exe` program files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_FILE_EXTENSION = "exe";
/// ```
pub const PROGRAM_FILE_EXTENSION: &str = "exe";

/// What:
///     `folder_error` turns one folder read failure into the crate's error value.
/// Why:
///     Reading the caller's root folder reports the Windows message on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderError(error: Error): AccessError { return accessErrorIo('reading a folder', error); }
/// ```
fn folder_error(error: std::io::Error) -> AccessError {
    return AccessError::io("reading a folder", &error);
}

/// What:
///     `program_files_in_folder` lists every `.exe` file under `folder` and its subfolders.
///     It returns owned paths sorted in text order;
///     its sibling returns all files of any extension.
/// Why:
///     A folder rule needs every program under the folder,
///     and stable order makes checks repeat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFilesInFolder(folder: string): string[]
/// ```
pub fn program_files_in_folder(folder: &Path) -> Result<Vec<PathBuf>, AccessError> {
    return files_with_extension_in_folder(folder, PROGRAM_FILE_EXTENSION);
}

/// What:
///     `files_with_extension_in_folder` lists every file with the given extension under `folder` and its subfolders.
///     Unreadable entries and looping links are skipped,
///     while a folder that itself cannot be read returns an error.
/// Why:
///     Program files and Start menu shortcuts both need the same safe walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesWithExtensionInFolder(folder: string, extension: string): string[]
/// ```
pub fn files_with_extension_in_folder(
    folder: &Path,
    extension: &str,
) -> Result<Vec<PathBuf>, AccessError> {
    // `Vec::new()` starts an empty work stack of folders whose entries still need reading.
    let mut pending: Vec<PathBuf> = Vec::new();
    // `HashSet::new()` starts an empty set of canonical folders already entered.
    let mut entered: HashSet<PathBuf> = HashSet::new();
    // `Vec::new()` starts an empty owned list of found files.
    let mut found: Vec<PathBuf> = Vec::new();
    let root_io: PathBuf = io_path(folder);
    // Reading the caller's own folder reports a failure; every later entry is skipped instead.
    let root_entries = std::fs::read_dir(root_io.as_path()).map_err(folder_error)?;
    // Record the root's real identity before descending so a link back to it is skipped.
    let _root_remembered: bool = remember_folder(folder, &mut entered);
    collect_entries(
        root_entries,
        extension,
        &mut entered,
        &mut pending,
        &mut found,
    );
    while let Some(current) = pending.pop() {
        let current_io: PathBuf = io_path(&current);
        let Ok(entries) = std::fs::read_dir(current_io.as_path()) else {
            continue;
        };
        collect_entries(entries, extension, &mut entered, &mut pending, &mut found);
    }
    found.sort();
    return Ok(found);
}

/// What:
///     `collect_entries` inspects one directory listing,
///     appending matching files to `found` and subfolders to `pending`.
/// Why:
///     The walk reads the root separately so its failure is an error while nested failures are skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectEntries(entries: DirEntries, extension: string, entered: Set<string>, pending: string[], found: string[]): void
/// ```
fn collect_entries(
    entries: std::fs::ReadDir,
    extension: &str,
    entered: &mut HashSet<PathBuf>,
    pending: &mut Vec<PathBuf>,
    found: &mut Vec<PathBuf>,
) {
    for item in entries {
        let Ok(entry) = item else {
            continue;
        };
        let entry_io: PathBuf = entry.path();
        let plain: PathBuf = output_path(entry_io.as_path());
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let is_link: bool = file_type.is_symlink() || is_reparse_point(&entry);
        let target_is_dir: bool = if is_link {
            // `metadata` on the plain path follows the link; a broken or unreadable link is skipped.
            let Ok(metadata) = std::fs::metadata(io_path(plain.as_path())) else {
                continue;
            };
            metadata.is_dir()
        } else {
            file_type.is_dir()
        };
        if target_is_dir {
            // A link into a folder already entered would walk forever, so skip it.
            if is_link && !remember_folder(plain.as_path(), entered) {
                continue;
            }
            if !is_link {
                let _remembered: bool = remember_folder(plain.as_path(), entered);
            }
            pending.push(plain);
            continue;
        }
        if !file_type.is_file() && !is_link {
            continue;
        }
        if !has_extension(plain.as_path(), extension) {
            continue;
        }
        // A link whose target is not a file is not a program or shortcut file.
        if is_link
            && !matches!(std::fs::metadata(io_path(plain.as_path())), Ok(metadata) if metadata.is_file())
        {
            continue;
        }
        found.push(plain);
    }
}

/// What:
///     `remember_folder` records a folder's canonical path in `entered`,
///     returning true when this is the first time it was seen.
///     `HashSet<PathBuf>` owns the recorded paths because they outlive each iteration.
/// Why:
///     Two routes to one folder,
///     such as a link back to its ancestor,
///     must walk its files once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberFolder(path: string, entered: Set<string>): boolean
/// ```
fn remember_folder(
    folder: &Path,
    entered: &mut HashSet<PathBuf>,
) -> bool {
    let io: PathBuf = io_path(folder);
    // `canonicalize` resolves links; a failure means the folder cannot be entered anyway.
    let Ok(real) = std::fs::canonicalize(io.as_path()) else {
        return false;
    };
    return entered.insert(real);
}

/// What:
///     `has_extension` says whether the last part of `path` ends with `.` and `extension`,
///     ignoring ASCII letter case.
///     `bool` names the answer directly;
///     its sibling `Option<bool>` would need a reason for absence.
/// Why:
///     Windows file names are case-insensitive,
///     so `.EXE` is the same as `.exe`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasExtension(path: string, extension: string): boolean
/// ```
fn has_extension(
    path: &Path,
    extension: &str,
) -> bool {
    let Some(found) = path.extension() else {
        return false;
    };
    return found.to_string_lossy().eq_ignore_ascii_case(extension);
}

/// What:
///     `io_path` returns the path spelling filesystem calls use on this platform:
///     verbatim on Windows so long paths work,
///     unchanged elsewhere.
/// Why:
///     `read_dir` and `metadata` must reach paths past the 260-character limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ioPath(path: string): string
/// ```
fn io_path(path: &Path) -> PathBuf {
    let text: String = path.to_string_lossy().into_owned();
    return PathBuf::from(verbatim_path_text(text.as_str()));
}

/// What:
///     `output_path` returns the plain path spelling a rule or list shows.
/// Why:
///     A firewall rule naming a `\\?\` path is accepted and never matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputPath(path: string): string
/// ```
fn output_path(path: &Path) -> PathBuf {
    let text: String = path.to_string_lossy().into_owned();
    return PathBuf::from(plain_path_text(text.as_str()));
}

/// What:
///     `is_reparse_point` reports whether a Windows directory entry is a junction or symlink.
///     `bool` names the answer;
///     its sibling `Option<bool>` would not say whether a metadata failure is a link.
/// Why:
///     A Windows junction reports a file attribute rather than a symlink file type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isReparsePoint(entry: DirEntry): boolean
/// ```
#[cfg(windows)]
fn is_reparse_point(entry: &std::fs::DirEntry) -> bool {
    /// What:
    ///     `std::os::windows::fs::MetadataExt` gives Rust metadata the Windows file-attribute bits.
    /// Why:
    ///     The reparse-point bit is not exposed as a file type by the standard library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Node has no direct attribute-bit API; this is an OS-specific call.
    /// ```
    use std::os::windows::fs::MetadataExt;
    /// What:
    ///     `FILE_ATTRIBUTE_REPARSE_POINT` is the Windows attribute bit for a junction or symlink.
    ///     `u32` matches the attribute mask;
    ///     its siblings `u8` and `u64` would not match the Windows DWORD width.
    /// Why:
    ///     Comparing this bit catches junctions that `is_symlink` misses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const FILE_ATTRIBUTE_REPARSE_POINT = 0x400;
    /// ```
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    return entry
        .metadata()
        .map(|metadata| return metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
        .unwrap_or(false);
}

/// What:
///     `is_reparse_point` on other systems reports whether the entry is a symbolic link.
/// Why:
///     The same walker runs in Linux tests with ordinary symbolic links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isReparsePoint(entry: DirEntry): boolean { return entry.isSymbolicLink(); }
/// ```
#[cfg(not(windows))]
fn is_reparse_point(entry: &std::fs::DirEntry) -> bool {
    return matches!(entry.file_type(), Ok(file_type) if file_type.is_symlink());
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the controls in a separate file and out of the shipped library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `folder_walk_tests.rs` beside `folder_walk.rs`.
/// ```
#[cfg(test)]
#[path = "folder_walk_tests.rs"]
mod tests;
