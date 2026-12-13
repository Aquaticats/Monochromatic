//! What:
//!  The next bounded listing of the wrapper's process records when there is no Git lock to judge.
//! Why:
//!  On the checkout of issue 6923 the first reading held only records from another machine.
//!  None could be removed,
//!  so reopening at the beginning never reached the local records behind them.
//!  A directory position can guide cleanup.
//!  It cannot select evidence for clearing a lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = nextNames(folder, limit) ?? firstNames(folder, limit);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
use rustix::fs::{
    AtFlags,
    Dir,
    DirEntry,
    FileType,
    XattrFlags,
    fgetxattr,
    fremovexattr,
    fsetxattr,
    statat,
};
use std::ffi::OsString;
use std::fs::File;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

/// A hint on the open record directory itself,
/// so replacing the directory starts a fresh scan.
/// The value is the kernel's opaque position as a little-endian signed integer.
const NEXT_ENTRY: &str = "user.monochromatic.lock-holder-offset";

/// What:
///  Start the listing where another cleanup stopped if the file system accepts that position.
/// Why:
///  A stale or damaged hint must not fail a Git command.
///  Directory positions are opaque,
///  so no arithmetic estimates a name from a position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resumed = position > 0 && seek(folder, position);
/// ```
fn resume(
    folder: &File,
    entries: &mut Dir,
) -> bool {
    let mut bytes: [u8; size_of::<i64>()] = [0; size_of::<i64>()];
    let Ok(length) = fgetxattr(folder, NEXT_ENTRY, bytes.as_mut_slice()) else {
        return false;
    };
    let position: i64 = i64::from_le_bytes(bytes);
    return length == bytes.len() && position > 0 && entries.seek(position).is_ok();
}

/// What:
///  Whether this entry names a regular file,
///  including when the listing omitted the type.
/// Why:
///  A directory can hold unrelated entries.
///  The reader still refuses links and opens without waiting on a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return (entry.type ?? lstatAt(folder, entry.name).type) === 'file';
/// ```
fn is_regular(
    folder: &File,
    entry: &DirEntry,
) -> bool {
    match entry.file_type() {
        FileType::RegularFile => return true,
        FileType::Unknown => {
            return statat(folder, entry.file_name(), AtFlags::SYMLINK_NOFOLLOW).is_ok_and(
                |metadata| {
                    return FileType::from_raw_mode(metadata.st_mode) == FileType::RegularFile;
                },
            );
        }
        _other => return false,
    }
}

/// What:
///  At most `limit` directory entries,
///  with the next cleanup starting after the last one seen.
/// Why:
///  One attribute write replaces the hint without a shared lock or a temporary file.
///  A competing pass can repeat a window.
///  A crash after publication can skip one until wraparound.
///  Neither case changes which holders must be proved gone.
///  Unsupported attributes leave the first reading available.
///  A short resumed listing ends the cycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = listAfterSavedPosition(folder, limit);
/// savePosition(folder, entries.length === limit ? entries.at(-1).next : undefined);
/// return entries.filter(isRegular).map(nameOf);
/// ```
pub(super) fn next_names(
    path: &Path,
    limit: usize,
) -> Option<Vec<OsString>> {
    let folder: File = open_folder(path).ok()?;
    let mut entries: Dir = Dir::read_from(&folder).ok()?;
    let resumed: bool = resume(&folder, &mut entries);
    let mut names: Vec<OsString> = Vec::new();
    let mut remaining: usize = limit;
    while remaining != 0 {
        let Some(Ok(entry)) = entries.read() else {
            if resumed {
                let _cleared = fremovexattr(&folder, NEXT_ENTRY);
            }
            break;
        };
        let bytes: &[u8] = entry.file_name().to_bytes();
        if bytes == b"." || bytes == b".." {
            continue;
        }
        remaining -= 1;
        if is_regular(&folder, &entry) {
            names.push(OsString::from_vec(bytes.to_vec()));
        }
        if remaining == 0 {
            let _saved = fsetxattr(
                &folder,
                NEXT_ENTRY,
                &entry.offset().to_le_bytes(),
                XattrFlags::empty(),
            );
        }
    }
    return Some(names);
}

/// The positions from interrupted or concurrent cleanup and the names the listing must skip.
#[cfg(test)]
#[path = "next_holder_records_for_cleanup_tests.rs"]
mod tests;
