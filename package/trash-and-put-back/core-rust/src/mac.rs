//! The macOS trash:
//! `NSFileManager` moves the file and says where it went;
//! `renamex_np` moves it back.
//! What a person loses against the Finder's own delete:
//! the Finder may offer no "Put Back" for the file
//! (the `trash` crate's documentation of its `NsFileManager` method),
//! and no sound plays.

/// Import a C string type.
/// What:
///     `CString` owns bytes that end in a zero byte,
/// as C functions expect;
/// its sibling `String` has no zero byte.
/// Why:
///     `renamex_np` is a C function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node passes strings to the system itself, so there is nothing to import.
/// ```
use std::ffi::CString;
/// Import the way from a path to its bytes.
/// What:
///     `OsStrExt` adds `as_bytes` to a file name on Unix systems.
/// Why:
///     The C function takes the name's bytes as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(path).
/// ```
use std::os::unix::ffi::OsStrExt;
/// Import the borrowed path type.
/// What:
///     `Path` is a read-only path;
/// its sibling `PathBuf` owns one.
/// Why:
///     The functions only look at the paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::Path;

/// Import Apple's error record.
/// What:
///     `NSError` is what Apple's calls hand out on failure:
/// a domain (which list of numbers) and a code.
/// Why:
///     The code tells a missing file from a forbidden folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's errors carry error.code; there is nothing to import.
/// ```
use objc2_foundation::NSError;
/// Import Apple's file manager.
/// What:
///     `NSFileManager` is the system's object for file work;
/// `objc2-foundation` is the usual Rust binding.
/// Why:
///     Its `trashItemAtURL:resultingItemURL:error:` needs no permission and says where the file went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rename } from 'node:fs/promises'; // Node has no call for the trash.
/// ```
use objc2_foundation::NSFileManager;
/// Import Apple's string.
/// What:
///     `NSString` is Apple's string;
/// its Rust sibling is `String`.
/// Why:
///     Apple's calls take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string.
/// ```
use objc2_foundation::NSString;
/// Import Apple's address type.
/// What:
///     `NSURL` is Apple's address of a file or a page.
/// Why:
///     The file manager takes and hands out files as addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathToFileURL } from 'node:url';
/// ```
use objc2_foundation::NSURL;

/// Import why a move failed.
/// What:
/// declared in `lib.rs`.
/// Why:
/// `move_to_trash` answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MoveFailure } from './lib';
/// ```
use crate::MoveFailure;
/// Import why putting back failed.
/// What:
/// declared in `lib.rs`.
/// Why:
/// `put_back` answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PutBackFailure } from './lib';
/// ```
use crate::PutBackFailure;
/// Import this crate's record of a trashed file.
/// What:
/// `crate::` is this package;
/// `Trashed` is declared in `lib.rs`.
/// Why:
/// both functions speak of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Trashed } from './lib';
/// ```
use crate::Trashed;

/// Foundation's code for "no such file" (`NSFileNoSuchFileError`,
/// `FoundationErrors.h`).
const NO_SUCH_FILE: isize = 4;
/// Foundation's code for "you may not write there" (`NSFileWriteNoPermissionError`).
const WRITE_NOT_PERMITTED: isize = 513;
/// Foundation's code for "the volume is read-only" (`NSFileWriteVolumeReadOnlyError`).
const VOLUME_READ_ONLY: isize = 642;
/// Foundation's code for "this cannot be done here" (`NSFeatureUnsupportedError`):
/// the volume has no trash.
const FEATURE_UNSUPPORTED: isize = 3328;

/// What:
///     `fn move_failure(path, error) -> MoveFailure` names why the system refused.
///     `&NSError` borrows Apple's record.
/// Why:
///     The caller words each case itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveFailure(path: string, error: NSError): MoveFailure
/// ```
fn move_failure(
    path: &Path,
    error: &NSError,
) -> MoveFailure {
    // What:     `symlink_metadata` looks at the path itself; `match` with `Err(problem) if ..` takes the failure
    //           only when its kind is "not found". `_` is every other outcome.
    // Why:      A file that left meanwhile is its own case whatever code the system chose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(path)) return 'gone';
    // ```
    match std::fs::symlink_metadata(path) {
        Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => return MoveFailure::Gone,
        _ => {}
    }
    // `error.code()` is Apple's number; the named constants above say what each means.
    return match error.code() {
        NO_SUCH_FILE => MoveFailure::Gone,
        WRITE_NOT_PERMITTED | VOLUME_READ_ONLY => MoveFailure::NotAllowed,
        FEATURE_UNSUPPORTED => MoveFailure::NoTrash,
        // `other` keeps the number for the log; `to_string` turns Apple's record into owned text.
        code => MoveFailure::Other(format!(
            "{} {code}: {}",
            error.domain(),
            error.localizedDescription()
        )),
    };
}

/// Moves `path` to the trash of its volume and keeps the place the system chose.
pub(crate) fn move_to_trash(path: &Path) -> Result<Trashed, MoveFailure> {
    // What:     `let Some(text) = path.to_str() else { .. };` takes the path as UTF-8 text or leaves.
    //           `Err(..)` is the failed case of `Result`; `Some` is the "there is one" case of `Option`.
    // Why:      Apple's string holds text only; macOS file systems name files in UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Every JavaScript path is a string.
    // ```
    let Some(text) = path.to_str() else {
        return Err(MoveFailure::Other(
            "the file's name is not text".to_string(),
        ));
    };
    // `&` lends the new Apple string to the call that makes an address of it.
    let address = NSURL::fileURLWithPath(&NSString::from_str(text));
    // What:     `let mut landed = None;` is an empty slot the call may fill: `mut` lets it change.
    // Why:      The system answers where the file went through this slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let landed: URL | undefined;
    // ```
    let mut landed = None;
    // `if let Err(error) = ..` takes only the failed case; `Some(&mut landed)` lends the slot for filling.
    if let Err(error) = NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&address, Some(&mut landed))
    {
        return Err(move_failure(path, &error));
    }
    // What:     `and_then` goes from the slot to the address's path when both are there.
    // Why:      A move that worked without saying where cannot be undone, and is reported as such.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const place = landed?.pathname;
    // ```
    let Some(place) = landed.and_then(|url| return url.path()) else {
        return Err(MoveFailure::Other(
            "moved, but the system did not say where".to_string(),
        ));
    };
    // `Ok(..)` is the worked case; `into` turns the text into an owned path, `to_path_buf` copies the old one.
    return Ok(Trashed {
        original: path.to_path_buf(),
        place: place.to_string().into(),
    });
}

/// What:
///     `fn rename_keeping_others(from, to) -> std::io::Result<()>` moves a file and fails when `to` exists.
/// Why:
///     A check followed by a rename would leave a gap in which a new file could be replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renameKeepingOthers(from: string, to: string): void
/// ```
fn rename_keeping_others(
    from: &Path,
    to: &Path,
) -> std::io::Result<()> {
    // `CString::new` copies the name and adds the zero byte; `?` hands a failure to the caller at once.
    let source = CString::new(from.as_os_str().as_bytes())?;
    let target = CString::new(to.as_os_str().as_bytes())?;
    // What:     `unsafe { .. }` marks a call the compiler cannot check: a C function reading two pointers.
    //           `as_ptr` lends the bytes' address. `RENAME_EXCL` asks the system to fail when `to` exists.
    // Why:      The system decides "exists" and moves in one step.
    // Safety:   Both strings end in a zero byte and live until after the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // linkThenUnlinkWithoutReplacing(from, to);
    // ```
    let answer = unsafe { libc::renamex_np(source.as_ptr(), target.as_ptr(), libc::RENAME_EXCL) };
    // C answers zero for success and leaves the reason in `errno`, which `last_os_error` reads.
    if answer == 0 {
        return Ok(());
    }
    return Err(std::io::Error::last_os_error());
}

/// What:
///     `fn put_back_failure(error) -> PutBackFailure` names why the rename failed.
///     `std::io::Error` is the
///     standard library's system error.
/// Why:
///     The caller words each case itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putBackFailure(error: NodeJS.ErrnoException): PutBackFailure
/// ```
fn put_back_failure(error: &std::io::Error) -> PutBackFailure {
    // `kind()` is the portable name of the system's number.
    return match error.kind() {
        std::io::ErrorKind::AlreadyExists => PutBackFailure::NameTaken,
        std::io::ErrorKind::NotFound => PutBackFailure::NotInTrash,
        std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::ReadOnlyFilesystem => {
            PutBackFailure::NotAllowed
        }
        _ => PutBackFailure::Other(error.to_string()),
    };
}

/// Moves the file from its place in the trash back to its old name,
/// making the old folder again when it is gone.
pub(crate) fn put_back(trashed: &Trashed) -> Result<(), PutBackFailure> {
    // Looked at first, so a missing old folder is not made again for a file that left the trash.
    if let Err(error) = std::fs::symlink_metadata(&trashed.place)
        && error.kind() == std::io::ErrorKind::NotFound
    {
        return Err(PutBackFailure::NotInTrash);
    }
    // `parent()` is the folder of the path, when it has one; `create_dir_all` is `mkdir -p`.
    if let Some(folder) = trashed.original.parent()
        && let Err(error) = std::fs::create_dir_all(folder)
    {
        return Err(put_back_failure(&error));
    }
    let Err(error) = rename_keeping_others(&trashed.place, &trashed.original) else {
        return Ok(());
    };
    // What:     `raw_os_error()` is the system's own number; `ENOTSUP` means the file system cannot do the
    //           exclusive rename (FAT and exFAT drives).
    // Why:      Those drives still have a trash, so another way is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.code !== 'ENOTSUP') throw error;
    // ```
    if error.raw_os_error() != Some(libc::ENOTSUP) {
        return Err(put_back_failure(&error));
    }
    return move_where_nothing_is(&trashed.place, &trashed.original);
}

/// What:
///     `fn move_where_nothing_is(from, to)` asks the file manager,
///     which refuses a destination that exists.
/// Why:
///     The way back on a drive without the exclusive rename.
///     It checks and then moves,
///     so a file made in between
///     is not guarded as tightly as with the exclusive rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveWhereNothingIs(from: string, to: string): void
/// ```
fn move_where_nothing_is(
    from: &Path,
    to: &Path,
) -> Result<(), PutBackFailure> {
    // `symlink_metadata(..).is_ok()` asks whether anything, a broken link too, has the name.
    if std::fs::symlink_metadata(to).is_ok() {
        return Err(PutBackFailure::NameTaken);
    }
    let (Some(source), Some(target)) = (from.to_str(), to.to_str()) else {
        return Err(PutBackFailure::Other(
            "the file's name is not text".to_string(),
        ));
    };
    // Each `&` lends a value made for this one call.
    let moved = NSFileManager::defaultManager().moveItemAtURL_toURL_error(
        &NSURL::fileURLWithPath(&NSString::from_str(source)),
        &NSURL::fileURLWithPath(&NSString::from_str(target)),
    );
    // `map_err` turns Apple's record into this crate's failure and keeps a success as it is.
    return moved
        .map_err(|error| return PutBackFailure::Other(error.localizedDescription().to_string()));
}

/// Tests on disk images of their own,
/// in `mac_tests.rs`.
#[cfg(test)]
#[path = "mac_tests.rs"]
mod tests;
