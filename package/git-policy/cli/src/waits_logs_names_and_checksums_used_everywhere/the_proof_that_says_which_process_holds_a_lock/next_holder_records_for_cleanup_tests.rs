//! What:
//!  Cleanup after the stored position becomes unreadable or reaches the end of the directory.
//! Why:
//!  Directory entries that hold no record must still count towards the listing limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(remainingAfterTheLastRecord).toEqual([]);
//! ```

use super::{NEXT_ENTRY, XattrFlags, fgetxattr, fsetxattr, next_names};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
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
    let read = || return next_names(root.as_path(), 1).expect("a reading");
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
