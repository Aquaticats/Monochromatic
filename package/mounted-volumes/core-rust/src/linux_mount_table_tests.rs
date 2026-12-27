//! What:
//!     The controls of `linux_mount_table.rs`,
//!     on lines a real kernel wrote.
//! Why:
//!     The odd names were mounted in a private mount namespace and copied from its table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('volumesInTheMountTable', () => { ... });
//! ```

/// The function under test and what it returns;
/// `super` is the file this one tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumesInTheMountTable } from './linux_mount_table.ts';
/// ```
use super::volumes_in_the_mount_table;
/// The record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountedVolume, type SystemDetails } from './a_mounted_volume.ts';
/// ```
use crate::a_mounted_volume::MountedVolume;
/// The variants of the details,
/// which only the Unix test takes apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SystemDetails } from './a_mounted_volume.ts';
/// ```
#[cfg(unix)]
use crate::a_mounted_volume::SystemDetails;
/// What:
///     `Path` is a borrowed path.
/// Why:
///     The expected mount points are compared as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::path::Path;

/// `include_bytes!` puts the file's bytes into the program when it is built.
const ODD_NAMES: &[u8] = include_bytes!("captured/linux-mountinfo-odd-names.txt");

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn escaped_spaces_line_breaks_tabs_and_backslashes_are_the_characters_again() {
    // `expect` takes the success value or ends the test with this message.
    let volumes: Vec<MountedVolume> = volumes_in_the_mount_table(ODD_NAMES).expect("real lines");
    let points: Vec<&Path> = volumes
        .iter()
        .map(|volume| return volume.mount_point.as_path())
        .collect();
    assert_eq!(
        points,
        [
            Path::new("/mnt/odd-names"),
            Path::new("/mnt/odd-names/with space"),
            Path::new("/mnt/odd-names/with\nnewline"),
            Path::new("/mnt/odd-names/with\ttab"),
            Path::new("/mnt/odd-names/back\\slash"),
        ]
    );
    assert_eq!(volumes[2].source, "odd source with\nnewline");
    assert_eq!(volumes[0].read_only, Some(false));
    assert_eq!(volumes[1].read_only, Some(true));
    assert_eq!(volumes[1].options, ["ro", "relatime"]);
}

#[cfg(unix)]
#[test]
fn a_name_that_is_not_unicode_keeps_its_bytes() {
    // `b"..."` is a run of bytes; `\xe9` is one byte that is no UTF-8 by itself.
    let line: &[u8] = b"7 1 8:2 /sub /mnt/latin1-\xe9 rw - ext4 /dev/sda2 ro\n";
    let volumes: Vec<MountedVolume> = volumes_in_the_mount_table(line).expect("one line");
    assert_eq!(
        volumes[0].mount_point.as_os_str().as_encoded_bytes(),
        b"/mnt/latin1-\xe9"
    );
    // A read-only file system behind a writable mount refuses writes too.
    assert_eq!(volumes[0].read_only, Some(true));
    // `let ... else` takes the variant apart or ends the test.
    let SystemDetails::Linux(details) = &volumes[0].details else {
        panic!("a Linux line has Linux details");
    };
    assert_eq!(
        (
            details.mount_id,
            details.parent_id,
            details.device_major,
            details.device_minor
        ),
        (7, 1, 8, 2)
    );
    assert_eq!(details.root, Path::new("/sub"));
    assert_eq!(details.super_options, ["ro"]);
}

#[test]
fn optional_fields_are_skipped_and_a_broken_line_is_an_error() {
    let volumes: Vec<MountedVolume> = volumes_in_the_mount_table(
        b"36 2 0:32 / / rw,noatime shared:1 master:2 - zfs pool/root rw,xattr\n",
    )
    .expect("one line");
    assert_eq!(volumes[0].file_system.as_deref(), Some("zfs".as_ref()));
    assert_eq!(volumes[0].source, "pool/root");
    // `is_err` is true for the failure side of a result.
    assert!(volumes_in_the_mount_table(b"36 2 0:32 / /\n").is_err());
}

#[test]
fn planted_failure_on_the_first_leg() {
    panic!("planted failure in package/mounted-volumes/core-rust for the first leg");
}
