//! What:
//!     The steps of a folder search:
//!     looking at one entry,
//!     at everything in one folder,
//!     and going on into the folders found on the way.
//! Why:
//!     Searching a whole folder and looking at single places in it must follow the same links
//!     and leave out the same ones,
//!     so both take these steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Walk { lookThrough(folder): void; lookAt(place): void; finish(): FolderWalk }
//! ```

/// What:
///     `std::collections::HashSet` is a set without an order.
/// Why:
///     Each real folder is entered once,
///     so links that lead in a circle end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::HashSet;
/// What:
///     `std::fs::{ Metadata, ReadDir }` are what the system says about one entry
///     and the listing of a folder.
/// Why:
///     Every step works on one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Dir, Stats } from 'node:fs';
/// ```
use std::fs::{
    Metadata,
    ReadDir,
};
/// What:
///     `std::io::ErrorKind` names what went wrong with a file.
/// Why:
///     A place that is gone holds nothing,
///     and one that cannot be read may hold something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `code` of an error from `node:fs`, such as 'ENOENT'.
/// ```
use std::io::ErrorKind;
/// What:
///     `std::path::{ Path, PathBuf }` are a borrowed path and an owned one.
/// Why:
///     Found paths outlive the listing they came from.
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
///     `crate::found_files::{ FolderWalk, FoundFile }` are the result of a search and one file in it.
/// Why:
///     The steps collect them.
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
///     `crate::links_a_folder_search_follows::{ FollowedLinks, windows_folder }` decide about one link
///     and find the folder of Windows.
/// Why:
///     The search goes through links,
///     but not into the folder of Windows or a whole drive that nobody decided on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FollowedLinks, windowsFolder } from './links_a_folder_search_follows.ts';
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
///     `Walk` is a search on its way.
///     `'a` says that it borrows the extension from its caller.
/// Why:
///     Each step adds to what the steps before found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class Walk {
///   #extension: string; #links: FollowedLinks; #entered: Set<string>;
///   #pending: [string, string][]; #files: FoundFile[]; #unreadable: string[];
/// }
/// ```
pub(crate) struct Walk<'a> {
    /// The extension of the files to find,
    /// without the dot.
    extension: &'a str,
    /// Which links the search goes through.
    links: FollowedLinks,
    /// The real paths of the folders already entered.
    entered: HashSet<PathBuf>,
    /// The folders still to look through:
    /// the path as found and the real path.
    pending: Vec<(PathBuf, PathBuf)>,
    /// The files found so far.
    files: Vec<FoundFile>,
    /// What could not be read.
    unreadable: Vec<PathBuf>,
}

/// The steps.
impl<'a> Walk<'a> {
    /// What:
    ///     `new` starts a search in the folder with this real path.
    /// Why:
    ///     Whether a link leads out of the searched folder is judged by real paths,
    ///     because the targets of links are real paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(searchedFolder: string, extension: string)
    /// ```
    pub(crate) fn new(
        searched_folder: PathBuf,
        extension: &'a str,
    ) -> Self {
        return Self {
            extension,
            entered: HashSet::from([searched_folder.clone()]),
            links: FollowedLinks {
                searched_folder,
                windows_folder: windows_folder()
                    .map(|windows| return canonical_real(windows.as_path()).unwrap_or(windows)),
            },
            pending: Vec::new(),
            files: Vec::new(),
            unreadable: Vec::new(),
        };
    }

    /// What:
    ///     `look_through` looks at every entry of one folder.
    /// Why:
    ///     When one entry cannot be read,
    ///     nobody knows what else is there,
    ///     so the whole folder counts as unreadable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookThrough(entries: Dir, folder: string, realFolder: string,
    ///   onProgress: (found: number) => void, cancelled: () => boolean): void
    /// ```
    pub(crate) fn look_through(
        &mut self,
        entries: ReadDir,
        folder: &Path,
        real_folder: &Path,
        on_progress: &mut dyn FnMut(u32),
        cancelled: &dyn Fn() -> bool,
    ) {
        for item in entries {
            if cancelled() {
                return;
            }
            // `entry.metadata()` describes the entry itself and follows nothing.
            let Ok((entry, own)) = item.and_then(|entry| {
                let own: Metadata = entry.metadata()?;
                return Ok((entry, own));
            }) else {
                self.unreadable.push(folder.to_path_buf());
                return;
            };
            let found_before: usize = self.files.len();
            self.look_at_entry(output_path(entry.path().as_path()), &own, real_folder);
            if self.files.len() > found_before {
                on_progress(u32::try_from(self.files.len()).unwrap_or(u32::MAX));
            }
        }
    }

    /// What:
    ///     `look_at` looks at one place anywhere in the searched folder.
    ///     When nothing is there it finds nothing.
    /// Why:
    ///     Windows named this place in a notice,
    ///     and by now anything can be there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookAt(place: string): void
    /// ```
    pub(crate) fn look_at(
        &mut self,
        place: &Path,
    ) {
        let own: Metadata = match std::fs::symlink_metadata(io_path(place)) {
            Ok(own) => own,
            Err(error) if error.kind() == ErrorKind::NotFound => return,
            Err(_) => {
                self.unreadable.push(place.to_path_buf());
                return;
            }
        };
        match place.parent().and_then(canonical_real) {
            Some(real_folder) => {
                self.look_at_entry(place.to_path_buf(), &own, real_folder.as_path());
            }
            None => self.unreadable.push(place.to_path_buf()),
        }
    }

    /// What:
    ///     `look_at_entry` decides what one entry is:
    ///     a file to keep,
    ///     a folder to look through later,
    ///     or nothing of interest.
    /// Why:
    ///     Both ways to an entry end here,
    ///     so a link is treated alike in both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookAtEntry(foundPath: string, own: Stats, realFolder: string): void
    /// ```
    fn look_at_entry(
        &mut self,
        found_path: PathBuf,
        own: &Metadata,
        real_folder: &Path,
    ) {
        let Some(name) = found_path.file_name() else {
            return;
        };
        if !is_link(own) {
            let real_path: PathBuf = real_folder.join(name);
            if own.is_dir() {
                self.go_into_later(found_path, real_path);
            } else if own.is_file() && has_extension(found_path.as_path(), self.extension) {
                self.files.push(FoundFile {
                    found_path,
                    real_path,
                });
            }
            return;
        }
        let Ok(target) = std::fs::metadata(io_path(found_path.as_path())) else {
            self.unreadable.push(found_path);
            return;
        };
        if !target.is_dir() && !has_extension(found_path.as_path(), self.extension) {
            return;
        }
        let Some(real_path) = canonical_real(found_path.as_path()) else {
            if !is_app_placeholder(own) {
                self.unreadable.push(found_path);
            }
            return;
        };
        if !self.links.goes_through(real_path.as_path()) {
            return;
        }
        if target.is_dir() {
            self.go_into_later(found_path, real_path);
        } else if target.is_file() {
            self.files.push(FoundFile {
                found_path,
                real_path,
            });
        }
    }

    /// What:
    ///     `go_into_later` remembers a folder that nobody has entered yet.
    /// Why:
    ///     A list instead of a call within a call keeps deep folders from filling the stack.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// goIntoLater(foundPath: string, realPath: string): void
    /// ```
    fn go_into_later(
        &mut self,
        found_path: PathBuf,
        real_path: PathBuf,
    ) {
        // `insert` gives `false` when the folder is in the set already.
        if self.entered.insert(real_path.clone()) {
            self.pending.push((found_path, real_path));
        }
    }

    /// What:
    ///     `finish` looks through all folders found on the way and hands over the result.
    ///     `mut self` takes the search away from its caller,
    ///     so nobody goes on with it.
    /// Why:
    ///     Folders are found while others are looked through,
    ///     so this goes on until none is left.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(onProgress: (found: number) => void, cancelled: () => boolean): FolderWalk
    /// ```
    pub(crate) fn finish(
        mut self,
        on_progress: &mut dyn FnMut(u32),
        cancelled: &dyn Fn() -> bool,
    ) -> FolderWalk {
        while let Some((folder, real_folder)) = self.pending.pop() {
            if cancelled() {
                break;
            }
            match std::fs::read_dir(io_path(folder.as_path())) {
                Ok(entries) => self.look_through(
                    entries,
                    folder.as_path(),
                    real_folder.as_path(),
                    on_progress,
                    cancelled,
                ),
                Err(_) => self.unreadable.push(folder),
            }
        }
        // The same order each time makes two searches comparable.
        self.files
            .sort_by(|left, right| return left.found_path.cmp(&right.found_path));
        return FolderWalk {
            files: self.files,
            unreadable: self.unreadable,
            cancelled: cancelled(),
        };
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
pub(crate) fn canonical_real(path: &Path) -> Option<PathBuf> {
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
pub(crate) fn io_path(path: &Path) -> PathBuf {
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
pub(crate) fn output_path(path: &Path) -> PathBuf {
    let text: String = path.to_string_lossy().into_owned();
    return PathBuf::from(plain_path_text(text.as_str()));
}

/// What:
///     `is_app_placeholder` says whether a link without a real path is one of the empty files
///     Windows puts under `WindowsApps` for an app from the Store,
///     such as `winget.exe`.
///     `own` describes the file itself.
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
/// function isAppPlaceholder(own: Stats): boolean { return own.isFile() && own.size === 0; }
/// ```
fn is_app_placeholder(own: &Metadata) -> bool {
    return own.is_file() && own.len() == 0;
}

/// What:
///     `is_link` says whether an entry stands for something elsewhere:
///     a symbolic link,
///     a junction or a placeholder.
/// Why:
///     Rust calls only the first of them a symbolic link.
///     Windows marks all of them with one bit,
///     a "reparse point".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLink(own: Stats): boolean
/// ```
#[cfg(windows)]
fn is_link(own: &Metadata) -> bool {
    /// What:
    ///     `std::os::windows::fs::MetadataExt` gives the attribute bits of Windows.
    /// Why:
    ///     The bit has no name of its own in the standard library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Node does not show these bits.
    /// ```
    use std::os::windows::fs::MetadataExt;
    /// What:
    ///     `FILE_ATTRIBUTE_REPARSE_POINT` is the bit for an entry that stands for something elsewhere.
    ///     It is a `u32`,
    ///     as wide as the attributes of Windows.
    /// Why:
    ///     Junctions have it and are no symbolic links for Rust.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const FILE_ATTRIBUTE_REPARSE_POINT = 0x400;
    /// ```
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    return own.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0;
}

/// What:
///     `is_link` on other systems says whether an entry is a symbolic link.
/// Why:
///     The tests of the search also run on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLink(own: Stats): boolean { return own.isSymbolicLink(); }
/// ```
#[cfg(not(windows))]
fn is_link(own: &Metadata) -> bool {
    return own.file_type().is_symlink();
}
