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
///     `crate::links_a_folder_search_follows::{ FollowedLinks, windows_folder }` decide about one link
///     and find the folder of Windows.
/// Why:
///     The walk goes through links,
///     but not into the folder of Windows or a whole drive that nobody decided on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FollowedLinks, goesThrough, windowsFolder } from './links_a_folder_search_follows.ts';
/// ```
use crate::links_a_folder_search_follows::{
    FollowedLinks,
    windows_folder,
};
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
///     `FolderWalk` is the files one search found and the subfolders it could not read.
/// Why:
///     An unreadable subfolder keeps the rules already known below it while the rest of the folder updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWalk = { files: FoundFile[]; unreadable: string[]; cancelled: boolean };
/// ```
pub struct FolderWalk {
    /// The matching files found,
    /// sorted by found path.
    pub files: Vec<FoundFile>,
    /// The subfolders that could not be read.
    pub unreadable: Vec<PathBuf>,
    /// Whether the caller's cancellation stopped the walk early.
    pub cancelled: bool,
}

/// What:
///     `program_files_in_folder_report` lists every `.exe` file under a folder with progress,
///     cancellation and unreadable subfolder reports.
/// Why:
///     The service needs one search with progress and must keep rules below unreadable parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFilesInFolderReport(folder: string, onProgress: (found: number) => void, cancelled: () => boolean): FolderWalk
/// ```
pub fn program_files_in_folder_report(
    folder: &Path,
    on_progress: impl FnMut(u32),
    cancelled: &dyn Fn() -> bool,
) -> Result<FolderWalk, AccessError> {
    return walk_files_with_extension(folder, PROGRAM_FILE_EXTENSION, on_progress, cancelled);
}

/// What:
///     `walk_files_with_extension` is the one folder search with extension,
///     progress,
///     cancellation and unreadable subfolders.
/// Why:
///     One search serves folder answers,
///     folder rules and Start menu shortcuts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walkFilesWithExtension(folder: string, extension: string, onProgress: (found: number) => void, cancelled: () => boolean): FolderWalk
/// ```
pub fn walk_files_with_extension(
    folder: &Path,
    extension: &str,
    mut on_progress: impl FnMut(u32),
    cancelled: &dyn Fn() -> bool,
) -> Result<FolderWalk, AccessError> {
    let mut pending: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut entered: HashSet<PathBuf> = HashSet::new();
    let mut found: Vec<FoundFile> = Vec::new();
    let mut unreadable: Vec<PathBuf> = Vec::new();
    let mut stopped: bool = false;
    let root_found: PathBuf = found_path_of(folder);
    let root_io: PathBuf = io_path(root_found.as_path());
    let root_entries = std::fs::read_dir(root_io.as_path()).map_err(folder_error)?;
    let root_real: PathBuf = canonical_real(root_found.as_path()).unwrap_or(root_found.clone());
    let _root_remembered: bool = entered.insert(root_real.clone());
    // Both folders are real paths, because the targets of links are.
    let links: FollowedLinks = FollowedLinks {
        searched_folder: root_real.clone(),
        windows_folder: windows_folder()
            .map(|windows| return canonical_real(windows.as_path()).unwrap_or(windows)),
    };
    on_progress(0);
    collect_entries_report(
        root_entries,
        root_found.as_path(),
        &root_real,
        extension,
        &links,
        &mut entered,
        &mut pending,
        &mut found,
        &mut unreadable,
        &mut on_progress,
        cancelled,
        &mut stopped,
    );
    while let Some((current_found, current_real)) = pending.pop() {
        if stopped || cancelled() {
            stopped = true;
            break;
        }
        let current_io: PathBuf = io_path(current_found.as_path());
        let entries = match std::fs::read_dir(current_io.as_path()) {
            Ok(entries) => entries,
            Err(_) => {
                unreadable.push(current_found);
                continue;
            }
        };
        collect_entries_report(
            entries,
            current_found.as_path(),
            &current_real,
            extension,
            &links,
            &mut entered,
            &mut pending,
            &mut found,
            &mut unreadable,
            &mut on_progress,
            cancelled,
            &mut stopped,
        );
    }
    if !stopped {
        found.sort_by(compare_found_paths);
    }
    return Ok(FolderWalk {
        files: found,
        unreadable,
        cancelled: stopped,
    });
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
    let report: FolderWalk =
        walk_files_with_extension(folder, extension, |_found| {}, &|| return false)?;
    return Ok(report.files);
}

/// What:
///     `note_entry_failure` marks the folder whose directory entry could not be read.
/// Why:
///     Losing one entry means the rest of that folder cannot be trusted as gone,
///     so the folder itself is unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteEntryFailure(folder: string, unreadable: string[]): boolean
/// ```
pub fn note_entry_failure(
    current_folder: &Path,
    unreadable: &mut Vec<PathBuf>,
) -> bool {
    unreadable.push(current_folder.to_path_buf());
    return true;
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
/// What:
///     `collect_entries_report` inspects one directory listing,
///     appending matching files and subfolders while reporting found count and unreadable links.
/// Why:
///     One walk serves progress,
///     cancellation and unreadable subfolder reporting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectEntriesReport(entries, parentReal, extension, links, entered, pending, found, unreadable, onProgress, cancelled, stopped): void
/// ```
#[allow(clippy::too_many_arguments)]
fn collect_entries_report(
    entries: std::fs::ReadDir,
    current_folder: &Path,
    parent_real: &Path,
    extension: &str,
    links: &FollowedLinks,
    entered: &mut HashSet<PathBuf>,
    pending: &mut Vec<(PathBuf, PathBuf)>,
    found: &mut Vec<FoundFile>,
    unreadable: &mut Vec<PathBuf>,
    on_progress: &mut impl FnMut(u32),
    cancelled: &dyn Fn() -> bool,
    stopped: &mut bool,
) {
    for item in entries {
        if *stopped || cancelled() {
            *stopped = true;
            return;
        }
        let Ok(entry) = item else {
            note_entry_failure(current_folder, unreadable);
            return;
        };
        let entry_io: PathBuf = entry.path();
        let found_path: PathBuf = output_path(entry_io.as_path());
        let Ok(file_type) = entry.file_type() else {
            note_entry_failure(current_folder, unreadable);
            return;
        };
        let is_link: bool = file_type.is_symlink() || is_reparse_point(&entry);
        let target_is_dir: bool = if is_link {
            let Ok(metadata) = std::fs::metadata(io_path(found_path.as_path())) else {
                if !is_app_placeholder(&entry, file_type) {
                    unreadable.push(found_path.clone());
                }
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
                let Some(canonical) = canonical_real(found_path.as_path()) else {
                    unreadable.push(found_path.clone());
                    continue;
                };
                if !links.goes_through(canonical.as_path()) {
                    continue;
                }
                canonical
            } else {
                parent_real.join(file_name)
            };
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
        if is_link
            && !matches!(std::fs::metadata(io_path(found_path.as_path())), Ok(metadata) if metadata.is_file())
        {
            continue;
        }
        let real_path: PathBuf = if is_link {
            let Some(canonical) = canonical_real(found_path.as_path()) else {
                unreadable.push(found_path.clone());
                continue;
            };
            if !links.goes_through(canonical.as_path()) {
                continue;
            }
            canonical
        } else {
            parent_real.join(file_name)
        };
        found.push(FoundFile {
            found_path,
            real_path,
        });
        on_progress(u32::try_from(found.len()).unwrap_or(u32::MAX));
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
///     `is_app_placeholder` says whether an entry that cannot be opened is one of the empty files
///     Windows puts under `WindowsApps` for an app from the Store,
///     such as `winget.exe`.
/// Why:
///     Nothing can be read there and nothing is missing:
///     the app itself lies in another folder,
///     and a rule needs the path of that one.
///     Reporting them made an error in the event log at every start of the service.
///     A real link has a kind of its own,
///     so one that leads nowhere is still reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAppPlaceholder(entry: DirEntry, fileType: FileType): boolean
/// ```
fn is_app_placeholder(
    entry: &std::fs::DirEntry,
    file_type: std::fs::FileType,
) -> bool {
    // `entry.metadata()` describes the entry itself and follows nothing.
    let is_empty: bool = entry.metadata().is_ok_and(|own| return own.len() == 0);
    return file_type.is_file() && is_empty;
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
///     `mod tests` declares `src/folder_walk_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls walk temporary folders with links and loops and one real Windows folder,
///     and measure the folder search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `folder_walk_tests.rs` beside `folder_walk.rs`.
/// ```
#[cfg(test)]
#[path = "folder_walk_tests.rs"]
mod tests;
