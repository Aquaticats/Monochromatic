//! Which folders are a drive's trash.
//! Nothing in them is a track.
//!
//! What:
//! a deleted file is not gone at once:
//! every system first moves it into a trash folder,
//! which lies at the top of the drive it came from.
//! This module knows the names of those folders.
//! The walk (`folder_listing.rs`),
//! the look at changed folders (`disk_view.rs`),
//! the file watcher (`change_set.rs`) and the restore's first page (`restore_page_plan.rs`) all ask here.
//! Why:
//! a music folder that is a whole drive holds the drive's trash,
//! and a deleted song must not come back into the list.
//! A drive travels between systems,
//! so every system skips the folders of all of them.
//!
//! The names,
//! with what names them:
//!
//! - `.Trash` and `.Trash-<user number>`:
//!   the freedesktop.org trash specification,
//!   "Trash directories" (<https://specifications.freedesktop.org/trash/latest/>);
//!   the `trash` crate this package uses builds both in `src/freedesktop.rs`,
//!   lines 457 and 473 of release 5.4.1.
//! - `$RECYCLE.BIN`:
//!   Windows,
//!   as Microsoft's Azure File Sync documentation names it among the folders of a volume
//!   (<https://learn.microsoft.com/en-us/azure/storage/file-sync/file-sync-planning>).
//!   Microsoft also spells it `$Recycle.bin`
//!   (<https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/recycle-bin-corrupted>),
//!   so this one name is compared without regard to case,
//!   as Windows compares names.
//! - `.Trashes`:
//!   macOS.
//!   No Apple document naming it was found;
//!   the source is GitHub's list of files macOS makes
//!   (<https://github.com/github/gitignore/blob/2dd7806f98e9d52e8568c52afe126c0721f38dcf/Global/macOS.gitignore>).
//!
//! These names count at any depth below the opened folder.
//! The specification puts the trash at the top of a drive (`$topdir`,
//! where its file system is mounted),
//! but the opened folder need not be a drive:
//! it may hold several mounted drives
//! (`/run/media/<user>`),
//! a drive mounted somewhere inside it,
//! or a copy of a whole drive.
//! Only names these systems reserve for trash are matched,
//! so depth costs no music folder.
//! Names above the opened folder never count:
//! a folder opened on purpose inside a trash lists its songs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // trashFolders.ts: isTrashFolderName(name) and liesInATrashFolder(path, opened)
//! ```

/// Import the type of one file or folder name.
/// What:
///     `OsStr` is a borrowed name as the operating system holds it;
/// its sibling `str` must be valid UTF-8.
/// Why:
///     A file name need not be valid UTF-8,
/// and it still has to be compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Names are strings, so there is nothing to import.
/// ```
use std::ffi::OsStr;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed,
/// read-only path;
/// its sibling `PathBuf` owns one.
/// Why:
///     The paths are only looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::Path;

/// The start of the name of one person's trash at the top of a drive;
/// the person's number follows.
const PERSONS_TRASH_PREFIX: &str = ".Trash-";

/// What:
///     `fn is_digit(byte: u8) -> bool` says whether one byte is a digit;
///     `u8` is a byte,
///     the sibling of `char`.
/// Why:
///     Every byte of the person's number must pass it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDigit = (character: string): boolean => /\d/.test(character);
/// ```
fn is_digit(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// What:
///     `pub(crate) fn is_trash_folder_name(name: &OsStr) -> bool` says whether a folder of this name is a trash.
///     `pub(crate)` shows it to this crate only.
/// Why:
///     A walk meets one folder name at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTrashFolderName = (name: string): boolean =>
///   name === '.Trash' || name === '.Trashes' || name.toUpperCase() === '$RECYCLE.BIN' || /^\.Trash-\d+$/.test(name);
/// ```
pub(crate) fn is_trash_folder_name(name: &OsStr) -> bool {
    // What:     `let Some(text) = name.to_str() else { return false; };` takes the name as text, and leaves when it is
    //           not valid UTF-8. `Some` is the "there is one" case of `Option`.
    // Why:      Every trash name is plain ASCII, so a name that is no text is none of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Every JavaScript string is text, so there is nothing to check.
    // ```
    let Some(text) = name.to_str() else {
        return false;
    };
    // `eq_ignore_ascii_case` compares without regard to case, for the Windows name alone.
    if text == ".Trash" || text == ".Trashes" || text.eq_ignore_ascii_case("$RECYCLE.BIN") {
        return true;
    }
    // What:     `match text.strip_prefix(..) { Some(number) => .., None => .. }` answers what follows the prefix, or
    //           that the name does not start with it. `bytes().all(is_digit)` is `[...number].every(isDigit)`. `return match` hands the match's value to the caller.
    // Why:      The specification writes the person's number after the dash; `.Trash-old` is someone's own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return /^\.Trash-\d+$/.test(text);
    // ```
    return match text.strip_prefix(PERSONS_TRASH_PREFIX) {
        Some(number) => !number.is_empty() && number.bytes().all(is_digit),
        None => false,
    };
}

/// What:
///     `pub(crate) fn lies_in_a_trash_folder(path: &Path, opened: &Path) -> bool` says whether `path` is a trash folder
///     below the opened folder,
///     or lies in one.
/// Why:
///     The watcher and the look at changed folders are handed whole paths.
///     Only the part below the opened folder counts.
///     A path that is not below the opened folder as written answers no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liesInATrashFolder = (path: string, opened: string): boolean =>
///   path.startsWith(opened) && relative(opened, path).split(sep).some(isTrashFolderName);
/// ```
pub(crate) fn lies_in_a_trash_folder(
    path: &Path,
    opened: &Path,
) -> bool {
    // What:     `strip_prefix` answers the part of `path` after `opened`, as `Ok`, or `Err` when it does not start so.
    // Why:      A trash name above the opened folder must not hide the folder the person chose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!path.startsWith(opened)) return false;
    // ```
    let Ok(below) = path.strip_prefix(opened) else {
        return false;
    };
    // `components()` hands out the path's names one by one, and `as_os_str()` lends one as a name.
    for component in below.components() {
        if is_trash_folder_name(component.as_os_str()) {
            return true;
        }
    }
    return false;
}

/// Tests that nothing in a trash folder is a track,
/// in `trash_folders_tests.rs`.
#[cfg(test)]
#[path = "trash_folders_tests.rs"]
mod tests;
