//! Controls of the reading that keeps an ignored-state copy on the checkout's own file system.

use super::*;
use crate::test_support::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A path on a file system the fixture's own files are not on,
///  or one line naming this control where this machine has none.
/// Why:
///   The rule's whole subject is two file systems answering two numbers,
///  so a control with only one file system would prove nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foreign = ['/proc/self/status', '/sys/kernel/ostype'].find((path) => deviceOf(path) !== undefined && deviceOf(path) !== deviceOf(fixture));
/// ```
fn a_path_on_another_file_system(
    fixture_device: u64,
    control: &str,
) -> Option<PathBuf> {
    let candidates: [&str; 2] = ["/proc/self/status", "/sys/kernel/ostype"];
    for candidate in candidates {
        let path: &Path = Path::new(candidate);
        let Some(found) = device_of(path) else {
            continue;
        };
        if found != fixture_device {
            return Some(path.to_path_buf());
        }
    }
    println!(
        "{control} did not run: this machine answered no file system for either of {candidates:?} other than the fixture's own {fixture_device}"
    );
    return None;
}

/// What:
///  The kernel's own files answer a file system number,
///  and it is not the one the fixture's files answer.
/// Why:
///   Without this answer the rule below would pass on a reading that answered nothing for any path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(deviceOf(foreign) !== undefined && deviceOf(foreign) !== deviceOf(fixture));
/// ```
#[cfg(unix)]
#[test]
fn the_kernels_own_files_stand_on_another_file_system_than_a_fixture_does() {
    let control: &str = "the_kernels_own_files_stand_on_another_file_system_than_a_fixture_does";
    let root: PathBuf = fixture("other-file-systems-devices");
    let own: u64 = device_of(root.as_path()).expect("the fixture's directory has a file system");
    let Some(foreign) = a_path_on_another_file_system(own, control) else {
        return;
    };
    assert!(
        leaves_out_another_file_system(Some(own), device_of(foreign.as_path())),
        "{} stands on another file system than the fixture",
        foreign.display()
    );
}

/// What:
///  One directory and a file inside it answer one file system number,
///  so neither is left out of a walk of the other.
/// Why:
///   This is the arm every ordinary entry of a checkout takes:
///  a rule that left out an entry of the walk's own file system would empty every copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(deviceOf(join(root, 'a')) === deviceOf(root));
/// assert(!leavesOutAnotherFileSystem(deviceOf(root), deviceOf(join(root, 'a'))));
/// ```
#[cfg(unix)]
#[test]
fn a_directory_and_the_file_inside_it_are_on_one_file_system() {
    let root: PathBuf = fixture("other-file-systems-one");
    std::fs::write(root.join("a"), b"a").expect("a file");
    let own: u64 = device_of(root.as_path()).expect("the fixture's directory has a file system");
    let inside: u64 = device_of(root.join("a").as_path()).expect("the file has a file system");
    assert_eq!(own, inside);
    assert!(!leaves_out_another_file_system(Some(own), Some(inside)));
}

/// What:
///  An answer either side could not read is never another file system,
///  and two answers that differ are.
/// Why:
///   A path nothing can be read about proves nothing,
///  so a refused lookup keeps an entry rather than dropping it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(!leavesOutAnotherFileSystem(undefined, 1)); assert(!leavesOutAnotherFileSystem(1, undefined)); assert(leavesOutAnotherFileSystem(1, 2));
/// ```
#[test]
fn an_unread_file_system_proves_nothing_and_two_numbers_that_differ_are_another_one() {
    assert!(!leaves_out_another_file_system(None, Some(2)));
    assert!(!leaves_out_another_file_system(Some(1), None));
    assert!(!leaves_out_another_file_system(None, None));
    assert!(leaves_out_another_file_system(Some(1), Some(2)));
}

/// What:
///  A file inside a directory of the fixture answers the same file system as the entry the walk read.
/// Why:
///   The walk reads the file system from the metadata it already holds,
///  and a second reading of the same path must agree with it or the walk would leave out entries it should keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(deviceOfEntry(lstatSync(path)) === deviceOf(path));
/// ```
#[cfg(unix)]
#[test]
fn the_file_system_the_walk_reads_from_an_entry_is_the_one_the_path_answers() {
    let root: PathBuf = fixture("other-file-systems-entry");
    std::fs::write(root.join("a"), b"a").expect("a file");
    let metadata: std::fs::Metadata =
        std::fs::symlink_metadata(root.join("a").as_path()).expect("the file's metadata");
    assert_eq!(
        device_of_entry(&metadata),
        device_of(root.join("a").as_path())
    );
}
