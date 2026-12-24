//! The mount point is found in text shaped like the kernel's.

/// Import what is under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mountPointOf } from './linux_mount_table.ts';
/// ```
use crate::linux_mount_table::mount_point_of;
/// Import paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Three mounts:
/// the root,
/// a drive whose label holds a space,
/// and something mounted over that drive's subfolder.
/// What:
///     `b"..."` is a run of bytes written as text;
/// `\\040` in it is backslash,
/// 0,
/// 4, 0.
/// Why:
///     The function reads bytes.
const TABLE: &[u8] = b"22 1 8:1 / / rw - ext4 /dev/sda1 rw\n\
40 22 8:17 / /run/media/a/My\\040Disk rw - vfat /dev/sdb1 rw\n\
41 40 0:50 / /run/media/a/My\\040Disk/inner rw - tmpfs tmpfs rw\n";

/// The longest mount point above a path wins,
/// on whole folder names.
#[test]
fn the_longest_mount_point_above_the_path_is_the_drive() {
    let found = |path: &str| return mount_point_of(TABLE, Path::new(path));
    assert_eq!(
        found("/run/media/a/My Disk/music/x"),
        Some(PathBuf::from("/run/media/a/My Disk"))
    );
    assert_eq!(
        found("/run/media/a/My Disk/inner/x"),
        Some(PathBuf::from("/run/media/a/My Disk/inner"))
    );
    assert_eq!(found("/run/media/a/My Diskette"), Some(PathBuf::from("/")));
}
