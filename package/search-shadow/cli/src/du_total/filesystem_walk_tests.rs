//! What:
//! Unit tests of the directory walk's accounting:
//! a file counts its allocated blocks,
//! a hard link is counted once even across two operands,
//! and a symbolic link is not followed into another folder.
//! Why:
//! These are the places where a home-made walk could differ from `du`'s own total,
//! and the expected values are derived from the files' own metadata rather than from a number typed here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // filesystem-walk.unit.test.ts
//! describe('walkOperand', () => { ... });
//! ```

/// Imports the file-system module for making fixtures.
use std::fs;

/// Imports the unordered set type for the empty whole-mount list these plain fixtures use.
use std::collections::HashSet;

/// Imports `MetadataExt` for the files' own allocated block counts.
use std::os::unix::fs::MetadataExt;

/// Imports the owned path type.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the functions under test and the helper that resolves a place.
use super::{
    Total,
    new_seen_objects,
    walk_operand,
};
use crate::du_total::mount_points::place_of;

/// What:
/// `fn used_bytes_of(path: &Path) -> u64` derives one entry's allocated bytes from its metadata.
/// Why:
/// The expected walk totals come from the system's own block counts,
/// so a file system whose block allocation changes does not break the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usedBytesOf = (p: string): number => fs.lstatSync(p).blocks * 512;
/// ```
fn used_bytes_of(path: &Path) -> u64 {
    let metadata: fs::Metadata = fs::symlink_metadata(path).expect("read the entry");
    return metadata.blocks() * 512;
}

/// A plain directory's walk counts the directory and its file by their allocated blocks.
#[test]
fn a_plain_folder_counts_its_entries_by_allocated_blocks() {
    let scratch: tempfile::TempDir = crate::test_scratch::scratch();
    let folder: PathBuf = scratch.path().join("folder");
    fs::create_dir(&folder).expect("make the folder");
    let file: PathBuf = folder.join("file.txt");
    fs::write(&file, "some content").expect("write the file");

    let place = place_of(&folder).expect("read the folder's place");
    let mut seen = new_seen_objects();
    let total: Total = walk_operand(&place, false, &mut seen, &HashSet::new(), &HashSet::new())
        .expect("walk the folder");
    let expected: u64 = used_bytes_of(&folder) + used_bytes_of(&file);
    assert_eq!(total.total_bytes, expected);
    assert_eq!(total.walked_bytes, expected);
    assert!(total.filesystem_sources.is_empty());
}

/// A hard-linked file is counted once,
/// and across two operands only the first counts the file.
#[test]
fn a_hard_link_is_counted_once() {
    let scratch: tempfile::TempDir = crate::test_scratch::scratch();
    let first: PathBuf = scratch.path().join("first");
    let second: PathBuf = scratch.path().join("second");
    fs::create_dir(&first).expect("make the first folder");
    fs::create_dir(&second).expect("make the second folder");
    let original: PathBuf = first.join("original");
    fs::write(&original, "shared content").expect("write the original");
    let link: PathBuf = second.join("link");
    fs::hard_link(&original, &link).expect("make the hard link");

    let first_place = place_of(&first).expect("read the first place");
    let second_place = place_of(&second).expect("read the second place");
    let mut seen = new_seen_objects();
    let first_total: Total = walk_operand(
        &first_place,
        false,
        &mut seen,
        &HashSet::new(),
        &HashSet::new(),
    )
    .expect("walk the first");
    let second_total: Total = walk_operand(
        &second_place,
        false,
        &mut seen,
        &HashSet::new(),
        &HashSet::new(),
    )
    .expect("walk the second");

    assert_eq!(
        first_total.total_bytes,
        used_bytes_of(&first) + used_bytes_of(&original)
    );
    assert_eq!(second_total.total_bytes, used_bytes_of(&second));
}

/// A symbolic link is counted as itself and its target folder is not walked.
#[test]
fn a_symbolic_link_is_not_followed() {
    let scratch: tempfile::TempDir = crate::test_scratch::scratch();
    let folder: PathBuf = scratch.path().join("folder");
    let target: PathBuf = scratch.path().join("target");
    fs::create_dir(&folder).expect("make the folder");
    fs::create_dir(&target).expect("make the target");
    fs::write(target.join("inside.txt"), "target content").expect("write the target file");
    let link: PathBuf = folder.join("link");
    std::os::unix::fs::symlink(&target, &link).expect("make the link");

    let place = place_of(&folder).expect("read the folder's place");
    let mut seen = new_seen_objects();
    let total: Total = walk_operand(&place, false, &mut seen, &HashSet::new(), &HashSet::new())
        .expect("walk the folder");
    assert_eq!(
        total.total_bytes,
        used_bytes_of(&folder) + used_bytes_of(&link)
    );
    assert!(
        total.total_bytes
            < used_bytes_of(&folder)
                + used_bytes_of(&link)
                + used_bytes_of(&target.join("inside.txt"))
    );
}
