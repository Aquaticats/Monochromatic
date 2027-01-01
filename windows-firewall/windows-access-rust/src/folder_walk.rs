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
///     `crate::found_files::{ FolderWalk, FoundFile }` are the result of a search and one file in it.
/// Why:
///     Every function here returns one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderWalk, FoundFile } from './found_files.ts';
/// ```
use crate::found_files::{
    FolderWalk,
    FoundFile,
};
/// What:
///     `crate::walk_through_folders::{ Walk, canonical_real, io_path, output_path }` are the steps of a search
///     and the three spellings of a path:
///     without links,
///     for the system and for people.
/// Why:
///     A search of a folder and a look at single places are made of the same steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Walk, canonicalReal, ioPath, outputPath } from './walk_through_folders.ts';
/// ```
use crate::walk_through_folders::{
    Walk,
    canonical_real,
    io_path,
    output_path,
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
    let root: PathBuf = output_path(folder);
    let entries: std::fs::ReadDir =
        std::fs::read_dir(io_path(root.as_path())).map_err(folder_error)?;
    let real_root: PathBuf = canonical_real(root.as_path()).unwrap_or_else(|| return root.clone());
    let mut walk: Walk<'_> = Walk::new(real_root.clone(), extension);
    on_progress(0);
    walk.look_through(
        entries,
        root.as_path(),
        real_root.as_path(),
        &mut on_progress,
        cancelled,
    );
    return Ok(walk.finish(&mut on_progress, cancelled));
}

/// What:
///     `program_files_at_places` lists the `.exe` files at some places in `folder`:
///     a place can be a program,
///     a folder with programs,
///     or gone.
///     An error means that `folder` itself is not there.
/// Why:
///     After a change only the changed places are looked at.
///     Links count as in a search of the whole folder,
///     so a new link into the folder of Windows brings none of its programs into a decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFilesAtPlaces(folder: string, places: string[]): FolderWalk
/// ```
pub fn program_files_at_places(
    folder: &Path,
    places: &[PathBuf],
) -> Result<FolderWalk, AccessError> {
    let real_root: PathBuf = std::fs::canonicalize(io_path(folder)).map_err(folder_error)?;
    let mut walk: Walk<'_> = Walk::new(output_path(real_root.as_path()), PROGRAM_FILE_EXTENSION);
    for place in places {
        walk.look_at(output_path(place).as_path());
    }
    return Ok(walk.finish(&mut |_found| {}, &|| return false));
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
