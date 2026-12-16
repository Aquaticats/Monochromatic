//! What:
//! Unit tests of the mount-point reader:
//! octal escapes in a mount point decode to the path's own bytes,
//! resolving an operand through a symbolic link reaches the same place,
//! and `statvfs` answers the used bytes of a real folder while a missing path is an error.
//! Why:
//! These are the system-facing pieces the shortcut relies on,
//! and a wrong decode would make every nested mount comparison miss.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mount-points.unit.test.ts
//! describe('decodeMountPath', () => { ... });
//! ```

/// Imports the traits that read a path's raw bytes and build one from raw bytes.
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the functions under test.
use super::{
    is_filesystem_root,
    nested_mount_points,
    place_of,
};
use crate::du_total::filesystem_usage::used_bytes;
use crate::du_total::mount_list::decode_mount_path;

/// Kernel escapes for a space, a backslash and a byte that is not valid text decode to those bytes.
#[test]
fn mount_point_escapes_decode_to_the_original_bytes() {
    assert_eq!(
        decode_mount_path("/mnt/with\\040space"),
        PathBuf::from("/mnt/with space")
    );
    assert_eq!(
        decode_mount_path("/mnt/back\\134slash"),
        PathBuf::from("/mnt/back\\slash")
    );
    assert_eq!(
        decode_mount_path("/mnt/new\\012line"),
        PathBuf::from("/mnt/new\nline")
    );

    let invalid: PathBuf = decode_mount_path("/mnt/byte\\377name");
    let expected: PathBuf =
        PathBuf::from(std::ffi::OsString::from_vec(b"/mnt/byte\xffname".to_vec()));
    assert_eq!(
        invalid.as_os_str().as_bytes(),
        expected.as_os_str().as_bytes()
    );
}

/// Resolving an operand through a symbolic link answers the same canonical place and device.
#[test]
fn place_of_resolves_a_symbolic_link() {
    let scratch: tempfile::TempDir = crate::test_scratch::scratch();
    let target: PathBuf = scratch.path().join("target");
    std::fs::create_dir(&target).expect("make the target folder");
    let link: PathBuf = scratch.path().join("link");
    std::os::unix::fs::symlink(&target, &link).expect("make the link");

    let from_target = place_of(&target).expect("read the target");
    let from_link = place_of(&link).expect("read the link");
    assert_eq!(from_link, from_target);
    assert_eq!(
        from_link.canonical,
        std::fs::canonicalize(&target).expect("canonical")
    );
}

/// A folder inside another answers that no separate file-system root lies below it.
#[test]
fn a_plain_folder_holds_no_nested_mount_point() {
    let scratch: tempfile::TempDir = crate::test_scratch::scratch();
    let place = place_of(scratch.path()).expect("read the scratch folder");
    let root: PathBuf = PathBuf::from("/");
    let nested: Vec<PathBuf> = nested_mount_points(&place, &[root]).expect("read the mount list");
    assert!(nested.is_empty());
    let root_answer: bool = is_filesystem_root(&place).expect("ask whether it is a root");
    assert!(!root_answer);
}

/// `statvfs` answers for a real folder and refuses a path that does not exist.
#[test]
fn used_bytes_reads_a_folder_and_refuses_a_missing_one() {
    let scratch: tempfile::TempDir = crate::test_scratch::scratch();
    let used: u64 = used_bytes(scratch.path()).expect("ask the file system");
    assert!(used > 0, "a live file system reports some used bytes");

    let missing: PathBuf = scratch.path().join("not-there");
    assert!(used_bytes(&missing).is_err());
}

/// The root of the whole filesystem answers that it is a file-system root.
#[test]
fn the_filesystem_root_is_a_root() {
    let place = place_of(Path::new("/")).expect("read /");
    assert!(is_filesystem_root(&place).expect("ask whether / is a root"));
}
