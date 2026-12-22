//! What:
//!     Listing the files in a folder and all its subfolders,
//!     returning both the path as found and the real path links resolve to,
//!     skipping what cannot be read and following links without looping.
//! Why:
//!     A folder rule covers every program under a folder,
//!     Windows compares firewall rules with real paths rather than link paths,
//!     and one unreadable directory must not stop the rest of the walk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FoundFile = { foundPath: string; realPath: string };
//! export function programFilesInFolder(folder: string): FoundFile[]
//! export function filesWithExtensionInFolder(folder: string, extension: string): FoundFile[]
//! ```

/// What:
///     `std::collections::HashSet` is a set of values with fast membership checks.
///     Its sibling `Vec` would make each lookup scan every earlier folder.
/// Why:
///     The walk records each real folder it already entered to stop link loops.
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
///     `FoundFile` is one file found by a folder search in both path forms.
///     `found_path` is where the search found it,
///     judged against folder rules;
///     `real_path` has links resolved,
///     which Windows Firewall needs in a rule.
/// Why:
///     Windows compares a rule with a program's real path,
///     so a rule naming a junction or symbolic link path does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoundFile = { foundPath: string; realPath: string };
/// ```
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FoundFile {
    /// The path as found under the searched folder.
    pub found_path: PathBuf,
    /// The real path links resolved,
    /// used in a Windows firewall rule.
    pub real_path: PathBuf,
}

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
///     `program_files_in_folder` lists every `.exe` file under `folder` and its subfolders,
///     with both the path as found and its real path.
///     It returns entries sorted by found path in text order;
///     its sibling returns all files of any extension.
/// Why:
///     A folder rule needs every program under the folder,
///     and Windows needs each one's real path in its rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFilesInFolder(folder: string): FoundFile[]
/// ```
pub fn program_files_in_folder(folder: &Path) -> Result<Vec<FoundFile>, AccessError> {
    return files_with_extension_in_folder(folder, PROGRAM_FILE_EXTENSION);
}

/// What:
///     `files_with_extension_in_folder` lists every file with the given extension under `folder` and its subfolders,
///     returning the found path and real path of each.
///     Unreadable entries and looping links are skipped,
///     while a folder that itself cannot be read returns an error.
/// Why:
///     Program files and Start menu shortcuts both need the same safe walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesWithExtensionInFolder(folder: string, extension: string): FoundFile[]
/// ```
pub fn files_with_extension_in_folder(
    folder: &Path,
    extension: &str,
) -> Result<Vec<FoundFile>, AccessError> {
    // `Vec::new()` starts an empty work stack of found and real folder pairs still needing reading.
    let mut pending: Vec<(PathBuf, PathBuf)> = Vec::new();
    // `HashSet::new()` starts an empty set of real folders already entered.
    let mut entered: HashSet<PathBuf> = HashSet::new();
    // `Vec::new()` starts an empty owned list of found files.
    let mut found: Vec<FoundFile> = Vec::new();
    let root_found: PathBuf = found_path_of(folder);
    let root_io: PathBuf = io_path(root_found.as_path());
    // Reading the caller's own folder reports a failure; every later entry is skipped instead.
    let root_entries = std::fs::read_dir(root_io.as_path()).map_err(folder_error)?;
    // The root is canonicalized once; every child folder inherits its parent's real path without asking Windows.
    let root_real: PathBuf = canonical_real(root_found.as_path()).unwrap_or(root_found.clone());
    let _root_remembered: bool = entered.insert(root_real.clone());
    collect_entries(
        root_entries,
        &root_real,
        extension,
        &mut entered,
        &mut pending,
        &mut found,
    );
    while let Some((current_found, current_real)) = pending.pop() {
        let current_io: PathBuf = io_path(current_found.as_path());
        let Ok(entries) = std::fs::read_dir(current_io.as_path()) else {
            continue;
        };
        collect_entries(
            entries,
            &current_real,
            extension,
            &mut entered,
            &mut pending,
            &mut found,
        );
    }
    found.sort_by(compare_found_paths);
    return Ok(found);
}

/// What:
///     `compare_found_paths` orders two found files by their found path text.
/// Why:
///     Stable text order makes folder checks repeat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareFoundPaths(left: FoundFile, right: FoundFile): number
/// ```
fn compare_found_paths(
    left: &FoundFile,
    right: &FoundFile,
) -> std::cmp::Ordering {
    return left.found_path.cmp(&right.found_path);
}

/// What:
///     `collect_entries` inspects one directory listing,
///     appending matching files to `found` and subfolders to `pending` with their real paths.
/// Why:
///     The walk reads the root separately so its failure is an error while nested failures are skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectEntries(entries: DirEntries, parentReal: string, extension: string,
///   entered: Set<string>, pending: [string, string][], found: FoundFile[]): void
/// ```
fn collect_entries(
    entries: std::fs::ReadDir,
    parent_real: &Path,
    extension: &str,
    entered: &mut HashSet<PathBuf>,
    pending: &mut Vec<(PathBuf, PathBuf)>,
    found: &mut Vec<FoundFile>,
) {
    for item in entries {
        let Ok(entry) = item else {
            continue;
        };
        let entry_io: PathBuf = entry.path();
        let found_path: PathBuf = output_path(entry_io.as_path());
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let is_link: bool = file_type.is_symlink() || is_reparse_point(&entry);
        let target_is_dir: bool = if is_link {
            // `metadata` on the found path follows the link; a broken or unreadable link is skipped.
            let Ok(metadata) = std::fs::metadata(io_path(found_path.as_path())) else {
                continue;
            };
            metadata.is_dir()
        } else {
            file_type.is_dir()
        };
        let Some(file_name) = found_path.file_name() else {
            continue;
        };
        if target_is_dir {
            let real: PathBuf = if is_link {
                // Only a link asks Windows for the real path; its canonical target is compared against entered folders.
                let Some(canonical) = canonical_real(found_path.as_path()) else {
                    continue;
                };
                canonical
            } else {
                parent_real.join(file_name)
            };
            // A link into a folder already entered would walk forever, so skip it.
            if !entered.insert(real.clone()) {
                continue;
            }
            pending.push((found_path, real));
            continue;
        }
        if !file_type.is_file() && !is_link {
            continue;
        }
        if !has_extension(found_path.as_path(), extension) {
            continue;
        }
        // A link whose target is not a file is not a program or shortcut file.
        if is_link
            && !matches!(std::fs::metadata(io_path(found_path.as_path())), Ok(metadata) if metadata.is_file())
        {
            continue;
        }
        let real_path: PathBuf = if is_link {
            // Only a link asks Windows for the real path of a file.
            let Some(canonical) = canonical_real(found_path.as_path()) else {
                continue;
            };
            canonical
        } else {
            parent_real.join(file_name)
        };
        found.push(FoundFile {
            found_path,
            real_path,
        });
    }
}

/// What:
///     `canonical_real` returns the plain real path links resolve to,
///     or `None` when Windows cannot resolve it.
/// Why:
///     Only the root folder and links need the real path asked from Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function canonicalReal(path: string): string | undefined
/// ```
fn canonical_real(path: &Path) -> Option<PathBuf> {
    let io: PathBuf = io_path(path);
    // `canonicalize` resolves links; a failure means the path cannot be entered or read.
    let canonical = std::fs::canonicalize(io.as_path()).ok()?;
    return Some(output_path(canonical.as_path()));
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
///     `found_path_of` turns the caller's folder argument into the plain found-path spelling.
/// Why:
///     A caller may pass a verbatim path,
///     while found paths stay plain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foundPathOf(path: string): string { return plainPathText(path); }
/// ```
fn found_path_of(path: &Path) -> PathBuf {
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
