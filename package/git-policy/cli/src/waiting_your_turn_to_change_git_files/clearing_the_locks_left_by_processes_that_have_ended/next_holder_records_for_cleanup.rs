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
///  The record reader still opens the name without
///  following a link or waiting on a pipe after this first check.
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
mod tests {
    use super::{NEXT_ENTRY, XattrFlags, fgetxattr, fsetxattr, next_names, open_folder};
    use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
    use std::ffi::OsString;
    use std::fs::File;
    use std::path::PathBuf;

    /// What:
    ///  A damaged offset reads from the beginning and the end of a saved reading starts over.
    /// Why:
    ///  This directory belongs to the user and can lose a record between commands.
    ///  No stored value can add a file name or make a Git command fail.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setOffset(badBytes); expect(nextNames(1)).toEqual([onlyRecord]);
    /// expect(nextNames(1)).toEqual([]); expect(nextNames(1)).toEqual([onlyRecord]);
    /// ```
    #[test]
    fn a_damaged_position_and_the_end_of_a_reading_both_start_over() {
        let root: PathBuf = fixture("damaged-cleanup-position");
        let folder: File = open_folder(root.as_path()).expect("the fixture folder");
        let file: OsString = OsString::from("only-record");
        std::fs::write(root.join(&file), b"").expect("the only name");
        let read = || next_names(root.as_path(), 1).expect("a reading");
        for damaged in [
            &b"short"[..],
            &(-1_i64).to_le_bytes(),
            &0_i64.to_le_bytes(),
            b"too many bytes",
        ] {
            fsetxattr(&folder, NEXT_ENTRY, damaged, XattrFlags::empty()).expect("the damaged hint");
            assert_eq!(read(), std::slice::from_ref(&file));
            assert!(read().is_empty());
            let mut bytes = [0_u8; size_of::<i64>()];
            assert!(fgetxattr(&folder, NEXT_ENTRY, bytes.as_mut_slice()).is_err());
            assert_eq!(read(), std::slice::from_ref(&file));
        }
        remove(root.as_path());
    }

    /// What:
    ///  A subdirectory and a link take places in the reading but neither is a record.
    /// Why:
    ///  The bound counts the work of listing even if the whole directory is unrelated.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expect(allReadings.flat()).toEqual([realRecord]);
    /// ```
    #[test]
    fn each_directory_entry_costs_a_place_but_only_a_regular_name_can_be_a_record() {
        let root: PathBuf = fixture("a-bounded-mixed-listing");
        let file: OsString = OsString::from("record");
        std::fs::write(root.join(&file), b"").expect("one regular file");
        std::fs::create_dir(root.join("folder")).expect("a directory");
        std::os::unix::fs::symlink(&file, root.join("link")).expect("a link to that same file");
        let entries = std::fs::read_dir(root.as_path()).expect("the mixed folder");
        for expected in entries {
            let entry = expected.expect("a name");
            let names = next_names(root.as_path(), 1).expect("one place in the listing");
            if entry.file_name() == file {
                assert_eq!(names, std::slice::from_ref(&file));
            } else {
                assert!(names.is_empty());
            }
        }
        assert!(
            next_names(root.as_path(), 1)
                .expect("the end of the listing")
                .is_empty()
        );
        let all = next_names(root.as_path(), usize::MAX).expect("the next complete reading");
        assert_eq!(all, [file]);
        remove(root.as_path());
    }
}
