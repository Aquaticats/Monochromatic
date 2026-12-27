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
/// Import the read trait for checking a copied file byte by byte.
use std::io::Read;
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
/// Import the owned path type.
/// What:
///     `PathBuf` owns its bytes;
/// its sibling `Path` only borrows them.
/// Why:
///     The place the system names is handed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::PathBuf;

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

/// Foundation's code for "you may not write there" (`NSFileWriteNoPermissionError`).
const WRITE_NOT_PERMITTED: isize = 513;
/// Foundation's code for "the volume is read-only" (`NSFileWriteVolumeReadOnlyError`).
const VOLUME_READ_ONLY: isize = 642;
/// Foundation's code for "this cannot be done here" (`NSFeatureUnsupportedError`):
/// the volume has no trash.
const FEATURE_UNSUPPORTED: isize = 3328;

/// Foundation's code for a write that failed for a reason told underneath (`NSFileWriteUnknownError`).
const WRITE_FAILED: isize = 512;
/// Carbon's code for "that is not a folder" (`errFSNotAFolder`),
/// under Foundation's 512 when the trash folder cannot be one.
const NOT_A_FOLDER: isize = -1407;

/// What:
///     `fn is_no_folder_underneath(error) -> bool` looks at the errors Apple packed inside this one.
///     `iter().any(..)` is `some` on an array;
///     `|under|` is a function written in place.
/// Why:
///     The outer code says only that the write failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNoFolderUnderneath = (error: NSError): boolean => error.underlying.some((u) => u.code === -1407);
/// ```
fn is_no_folder_underneath(error: &NSError) -> bool {
    return error
        .underlyingErrors()
        .iter()
        .any(|under| return under.code() == NOT_A_FOLDER);
}

/// What:
///     `fn may_write(folder: &Path) -> bool` is false only when the system says writing there is refused.
/// Why:
///     A locked folder and a read-only drive answer the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mayWrite = (folder: string): boolean => accessSync(folder, constants.W_OK);
/// ```
fn may_write(folder: &Path) -> bool {
    // A name with a zero byte makes no C string; it is left to the other answers.
    let Ok(name) = CString::new(folder.as_os_str().as_bytes()) else {
        return true;
    };
    // Safety:   The string ends in a zero byte and lives until after the call.
    return unsafe { libc::access(name.as_ptr(), libc::W_OK) } == 0;
}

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
    // What:     `access` asks the system whether this program may write in the file's folder. `parent()` is that
    //           folder, and `is_some_and` is "there is one and the test holds".
    // Why:      On a read-only drive the trash call answers that there is no trash, which is not what a person
    //           needs to hear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!canWrite(dirname(path))) return 'not-allowed';
    // ```
    if path
        .parent()
        .is_some_and(|folder| return !may_write(folder))
    {
        return MoveFailure::NotAllowed;
    }
    // `error.code()` is Apple's number; the named constants above say what each means.
    return match error.code() {
        WRITE_NOT_PERMITTED | VOLUME_READ_ONLY => MoveFailure::NotAllowed,
        FEATURE_UNSUPPORTED => MoveFailure::NoTrash,
        // `if ..` after a pattern takes the case only when the test is true.
        WRITE_FAILED if is_no_folder_underneath(error) => MoveFailure::NoTrash,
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
    // What:     `from_file_path` makes Apple's address from the name's own bytes. `let Some(address) = .. else`
    //           leaves when there is none: `Some` is the "there is one" case of `Option`, `Err(..)` the failed
    //           case of `Result`.
    // Why:      An address made from a string has its accented letters split in two, and a FAT drive then answers
    //           that the file does not exist (seen on macOS with "Track ü.flac").
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = pathToFileURL(path);
    // ```
    let Some(address) = NSURL::from_file_path(path) else {
        return Err(MoveFailure::Other(
            "the path makes no file address".to_string(),
        ));
    };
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
    // Why:      The file has moved whether or not the system says where to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return trashedAt(path, landed?.pathname);
    // ```
    return Ok(trashed_at(
        path,
        landed.and_then(|url| return url.to_file_path()),
    ));
}

/// What:
///     `fn trashed_at(path, place) -> Trashed` is the record of a move that worked;
///     `Option<PathBuf>` is the place when the system named one.
/// Why:
///     A move without a named place is still a move:
///     only the way back is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trashedAt(original: string, place?: string): Trashed
/// ```
fn trashed_at(
    path: &Path,
    place: Option<PathBuf>,
) -> Trashed {
    if place.is_none() {
        tracing::warn!(path = %path.display(), "moved to the trash, but the system did not say where");
    }
    // `to_path_buf` copies the borrowed path into an owned one.
    return Trashed {
        original: path.to_path_buf(),
        place,
    };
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
///     `std::io::Error` is the standard library's system error.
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
    // `let Some(place) = .. else` leaves when the system named no place.
    let Some(place) = &trashed.place else {
        return Err(PutBackFailure::PlaceUnknown);
    };
    // Looked at first, so a missing old folder is not made again for a file that left the trash.
    if let Err(error) = std::fs::symlink_metadata(place)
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
    let Err(error) = rename_keeping_others(place, &trashed.original) else {
        return Ok(());
    };
    // What:     `raw_os_error()` is the system's own number; `ENOTSUP` means the file system cannot do the
    //           exclusive rename (exFAT, for one).
    //           `NotFound` while the trashed file still lies in the trash is what macOS's FAT driver answers
    //           when the trash holds the decomposed name and the old path is precomposed, or the reverse.
    // Why:      Those drives still have a trash, so another way is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.code !== 'ENOTSUP' && !(error.code === 'ENOENT' && existsSync(place))) throw error;
    // ```
    if error.raw_os_error() != Some(libc::ENOTSUP)
        && !(error.kind() == std::io::ErrorKind::NotFound
            && std::fs::symlink_metadata(place).is_ok())
    {
        return Err(put_back_failure(&error));
    }
    return move_onto_a_claimed_name(place, &trashed.original);
}

/// What:
///     `fn copy_onto_claimed_name(from, to)` fills the empty file that claimed the old name
///     with the trashed file's bytes,
///     checks the copy byte for byte,
///     forces it to the drive,
///     and only then removes the trashed file.
/// Why:
///     On FAT,
///     macOS's driver answers `NotFound` when the trash holds the decomposed name
///     and the old path is the precomposed one (or the reverse);
///     copying reads the trashed path as the system named it and writes to the claimed path.
///     A failure leaves the trashed file where it was and removes the incomplete claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyFileSync(from, to);
/// assert(sameBytes(from, to));
/// fsyncSync(to);
/// unlinkSync(from);
/// ```
fn copy_onto_claimed_name(
    from: &Path,
    to: &Path,
) -> Result<(), PutBackFailure> {
    let copied = match std::fs::copy(from, to) {
        Ok(copied) => copied,
        Err(error) => {
            let _removed = std::fs::remove_file(to);
            return Err(put_back_failure(&error));
        }
    };
    let source_length = match std::fs::metadata(from) {
        Ok(info) => info.len(),
        Err(error) => {
            let _removed = std::fs::remove_file(to);
            return Err(put_back_failure(&error));
        }
    };
    let checked = if copied != source_length {
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "the copied file's length differs from the trashed file's",
        ))
    } else {
        copied_file_is_whole(from, to)
    };
    if let Err(error) = checked {
        let _removed = std::fs::remove_file(to);
        return Err(put_back_failure(&error));
    }
    match std::fs::remove_file(from) {
        Ok(()) => return Ok(()),
        Err(error) => {
            let _removed = std::fs::remove_file(to);
            return Err(put_back_failure(&error));
        }
    }
}

/// Whether the copy at `to` holds every byte of `from`,
/// read back in chunks.
fn copied_file_is_whole(
    from: &Path,
    to: &Path,
) -> std::io::Result<()> {
    let mut source = std::fs::File::open(from)?;
    let mut destination = std::fs::File::open(to)?;
    let mut source_bytes = [0u8; 64 * 1024];
    let mut destination_bytes = [0u8; 64 * 1024];
    loop {
        let read_source = source.read(&mut source_bytes)?;
        let read_destination = destination.read(&mut destination_bytes)?;
        if read_source != read_destination
            || source_bytes[..read_source] != destination_bytes[..read_destination]
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "the copied file differs from the trashed file",
            ));
        }
        if read_source == 0 {
            break;
        }
    }
    std::fs::OpenOptions::new().write(true).open(to)?.sync_all()
}

/// What:
///     `fn move_onto_a_claimed_name(from, to)` first makes an empty file under the old name,
///     which fails when the name is taken,
///     and then renames the trashed file over that empty file of its own,
///     or copies it in when the driver answers `NotFound` for the rename.
/// Why:
///     The way back on a drive without the exclusive rename:
///     a file that has the name is never replaced.
///     The `trash` crate restores the same way on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(to, '', { flag: 'wx' });
/// renameSync(from, to);
/// ```
fn move_onto_a_claimed_name(
    from: &Path,
    to: &Path,
) -> Result<(), PutBackFailure> {
    // `create_new` is the "fail when it exists" flag; `?`-free so the failure gets its kind.
    if let Err(error) = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
    {
        return Err(put_back_failure(&error));
    }
    let Err(error) = std::fs::rename(from, to) else {
        return Ok(());
    };
    if error.kind() == std::io::ErrorKind::NotFound && std::fs::symlink_metadata(from).is_ok() {
        return copy_onto_claimed_name(from, to);
    }
    // The empty file is this function's own; a failure to remove it is only logged.
    if let Err(left) = std::fs::remove_file(to) {
        tracing::warn!(path = %to.display(), %left, "an empty file could not be removed");
    }
    return Err(put_back_failure(&error));
}

/// Tests on disk images of their own,
/// in `mac_tests.rs`.
#[cfg(test)]
#[path = "mac_tests.rs"]
mod tests;
