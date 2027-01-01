//! What:
//!     The controls of `the_volume_holding_a_path.rs`,
//!     on text shaped like the kernel's.
//! Why:
//!     Which mount is on top decides which drive a file is on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('volumeHolding', () => { ... });
//! ```

/// The function under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumeHolding } from './the_volume_holding_a_path.ts';
/// ```
use super::volume_holding;
/// The record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountedVolume } from './a_mounted_volume.ts';
/// ```
use crate::a_mounted_volume::MountedVolume;
/// The readers that make records from captures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumesInTheMountTable } from './linux_mount_table.ts';
/// ```
use crate::linux_mount_table::volumes_in_the_mount_table;
/// The records of macOS,
/// which carry no parent numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MacosRecord, volumeOfTheRecord } from './macos_mounts.ts';
/// ```
use crate::macos_mounts::{
    MacosRecord,
    volume_of_the_record,
};
/// What:
///     `Path` is a borrowed path.
/// Why:
///     Mount points are compared as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::path::Path;

/// The root,
/// a drive whose label holds a space,
/// and something mounted on that drive's subfolder.
/// `b"..."` is a run of bytes written as text;
/// `\\040` in it is how the kernel writes a space.
const TABLE: &[u8] = b"22 1 8:1 / / rw - ext4 /dev/sda1 rw\n\
40 22 8:17 / /run/media/a/My\\040Disk rw - vfat /dev/sdb1 rw\n\
41 40 0:50 / /run/media/a/My\\040Disk/inner rw - tmpfs inner rw\n";

/// The source of the mount that holds a path,
/// as text.
fn holder(
    volumes: &[MountedVolume],
    path: &str,
) -> String {
    // `expect` ends the test when nothing holds the path.
    let volume: &MountedVolume = volume_holding(volumes, Path::new(path)).expect("a holder");
    return volume.source.to_string_lossy().into_owned();
}

#[test]
fn the_deepest_mount_above_the_path_holds_it_by_whole_folder_names() {
    let volumes: Vec<MountedVolume> = volumes_in_the_mount_table(TABLE).expect("a table");
    assert_eq!(
        holder(&volumes, "/run/media/a/My Disk/music/x"),
        "/dev/sdb1"
    );
    assert_eq!(holder(&volumes, "/run/media/a/My Disk/inner/x"), "inner");
    assert_eq!(holder(&volumes, "/run/media/a/My Disk"), "/dev/sdb1");
    assert_eq!(holder(&volumes, "/run/media/a/My Diskette"), "/dev/sda1");
    assert!(volume_holding(&volumes, Path::new("relative")).is_none());
}

#[test]
fn a_mount_over_the_same_folder_or_over_a_folder_above_is_the_one_on_top() {
    // `52` is mounted over `50` at the same place; `60` is mounted over `/a` after `/a/b` was made,
    // so both stand in the root; `61` is mounted inside `60` afterwards. The order of the lines is mixed.
    let table: &[u8] = b"52 50 0:3 / /m rw - tmpfs upper rw\n\
20 1 8:1 / / rw - ext4 root rw\n\
50 20 0:2 / /m rw - tmpfs lower rw\n\
55 20 0:4 / /a/b rw - tmpfs hidden rw\n\
61 60 0:6 / /a/c rw - tmpfs inside rw\n\
60 20 0:5 / /a rw - tmpfs over rw\n";
    let volumes: Vec<MountedVolume> = volumes_in_the_mount_table(table).expect("a table");
    assert_eq!(holder(&volumes, "/m/x"), "upper");
    assert_eq!(holder(&volumes, "/a/b/x"), "over");
    assert_eq!(holder(&volumes, "/a/c/x"), "inside");
    assert_eq!(holder(&volumes, "/x"), "root");
}

/// One record of macOS,
/// which has no parent numbers.
fn mac_mount(
    from: &str,
    on: &str,
) -> MountedVolume {
    // `into` makes the bytes of the text.
    return volume_of_the_record(MacosRecord {
        mounted_on: on.into(),
        mounted_from: from.into(),
        file_system: "apfs".into(),
        flags: 0,
    });
}

/// Without parent numbers the longest mount point wins,
/// and of equal ones the later.
#[test]
fn without_parent_numbers_the_longest_and_then_the_later_mount_holds() {
    let volumes: Vec<MountedVolume> = vec![
        mac_mount("root", "/"),
        mac_mount("first", "/Volumes/Music"),
        mac_mount("second", "/Volumes/Music"),
        mac_mount("short", "/Volumes"),
    ];
    assert_eq!(holder(&volumes, "/Volumes/Music/a"), "second");
    assert_eq!(holder(&volumes, "/Volumes/Musical"), "short");
}
