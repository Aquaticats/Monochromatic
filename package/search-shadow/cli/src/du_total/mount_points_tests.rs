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
    countable_whole_mount_paths,
    covered_mount_points,
    foreign_mount_points,
    has_uncounted_mount_below,
    is_filesystem_root,
    is_partial_mount,
    is_whole_mount_of_non_counting_type,
    nested_mount_points,
    place_of,
};
use crate::du_total::filesystem_usage::used_bytes;
use crate::du_total::mount_list::{
    MountEntry,
    decode_mount_path,
    filesystem_counts_its_own_tree,
    parse_mount_points,
};

/// Kernel escapes for a space,
/// a backslash and a byte that is not valid text decode to those bytes.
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
    let mounts: Vec<MountEntry> = vec![MountEntry {
        path: root,
        whole_filesystem: true,
        filesystem_type: "zfs".to_string(),
        source: "zpool/root".to_string(),
    }];
    let nested: Vec<PathBuf> = nested_mount_points(&place, &mounts).expect("read the mount list");
    assert!(nested.is_empty());
    let root_answer: bool = is_filesystem_root(&place, &mounts);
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

/// The root of the whole filesystem answers that it is a file-system root when the written mount list says its type
/// counts its own tree.
#[test]
fn the_filesystem_root_is_a_root() {
    let place = place_of(Path::new("/")).expect("read /");
    let mounts: Vec<MountEntry> = parse_mount_points("36 1 0:32 / / rw,noatime - tmpfs tmpfs rw\n");
    assert!(is_filesystem_root(&place, &mounts));
}

/// A bind mount of a subfolder is recognized at its own path and below a folder that holds it.
#[test]
fn a_partial_mount_is_recognized() {
    let scratch: tempfile::TempDir = crate::test_scratch::scratch();
    let folder: PathBuf = scratch.path().join("folder");
    std::fs::create_dir(&folder).expect("make the folder");
    let bound: PathBuf = folder.join("bound");
    std::fs::create_dir(&bound).expect("make the bound folder");
    let bound_place = place_of(&bound).expect("read the bound place");
    let folder_place = place_of(&folder).expect("read the folder place");
    let partial_entries: Vec<MountEntry> = vec![MountEntry {
        path: bound.clone(),
        whole_filesystem: false,
        filesystem_type: "ext4".to_string(),
        source: "/dev/sda1".to_string(),
    }];

    assert!(is_partial_mount(&bound_place, &partial_entries).expect("ask whether partial"));
    assert!(!is_partial_mount(&folder_place, &partial_entries).expect("ask whether partial"));
    assert!(
        !has_uncounted_mount_below(&folder_place, &partial_entries)
            .expect("ask whether an uncounted mount is below")
    );
    let whole_entries: Vec<MountEntry> = vec![MountEntry {
        path: bound,
        whole_filesystem: true,
        filesystem_type: "ext4".to_string(),
        source: "/dev/sda1".to_string(),
    }];
    assert!(!is_partial_mount(&bound_place, &whole_entries).expect("ask whether partial"));
}

/// A bind mount of a subfolder on a file system not already counted below the root makes the root decline,
/// while one on a file system that is itself mounted below the root does not.
#[test]
fn a_partial_mount_is_ignored_when_its_file_system_is_already_counted() {
    let root_place = place_of(Path::new("/")).expect("read /");
    let partial_entries: Vec<MountEntry> = vec![MountEntry {
        path: PathBuf::from("/proc/sys"),
        whole_filesystem: false,
        filesystem_type: "proc".to_string(),
        source: "proc".to_string(),
    }];
    assert!(
        has_uncounted_mount_below(&root_place, &partial_entries)
            .expect("ask whether an uncounted mount is below")
    );
    let counted_entries: Vec<MountEntry> = vec![
        MountEntry {
            path: PathBuf::from("/proc"),
            whole_filesystem: true,
            filesystem_type: "proc".to_string(),
            source: "proc".to_string(),
        },
        MountEntry {
            path: PathBuf::from("/proc/sys"),
            whole_filesystem: false,
            filesystem_type: "proc".to_string(),
            source: "proc".to_string(),
        },
    ];
    assert!(
        !has_uncounted_mount_below(&root_place, &counted_entries)
            .expect("ask whether an uncounted mount is below")
    );
}

/// The parser reads the file-system type from the field after `-` even when optional fields shift the separator,
/// and the top mount at a repeated path wins.
#[test]
fn mount_list_keeps_the_type_after_the_separator_and_the_top_mount() {
    let text: &str = concat!(
        "30 36 0:27 / /proc rw shared:5 - proc proc rw\n",
        "31 36 0:52 / /stack rw shared:6 - tmpfs tmpfs rw\n",
        "32 31 0:53 / /stack rw shared:7 - overlay overlay rw\n"
    );
    let entries: Vec<MountEntry> = parse_mount_points(text);
    let proc_entry: &MountEntry = entries
        .iter()
        .find(|entry| return entry.path == Path::new("/proc"))
        .expect("the proc entry");
    assert_eq!(proc_entry.filesystem_type, "proc");
    let stack_entries: Vec<&MountEntry> = entries
        .iter()
        .filter(|entry| return entry.path == Path::new("/stack"))
        .collect();
    assert_eq!(stack_entries.len(), 1);
    assert_eq!(stack_entries[0].filesystem_type, "overlay");
}

/// The zero-block virtual file systems are answered as 0,
/// while overlay,
/// FUSE,
/// Btrfs,
/// bcachefs and an unknown type
/// are not counted.
#[test]
fn only_the_verified_types_count_their_own_tree() {
    for zero_type in ["proc", "sysfs", "cgroup", "cgroup2"] {
        assert!(
            filesystem_counts_its_own_tree(zero_type),
            "{zero_type} has no blocks of its own and answers 0"
        );
    }
    for counted_type in ["tmpfs", "ext4", "xfs", "zfs", "btrfs"] {
        assert!(filesystem_counts_its_own_tree(counted_type));
    }
    for shared_type in [
        "overlay",
        "fuse",
        "fuse.fuse-overlayfs",
        "bcachefs",
        "unknown-future-fs",
    ] {
        assert!(
            !filesystem_counts_its_own_tree(shared_type),
            "{shared_type} shares storage or is unknown and must be walked"
        );
    }
}

/// An overlay mounted at the operand is not a counting file-system root.
#[test]
fn an_overlay_mount_is_not_a_counting_root() {
    let place = place_of(Path::new("/dev/shm")).expect("read /dev/shm");
    let mounts: Vec<MountEntry> = parse_mount_points(concat!(
        "36 1 0:32 / / rw - zfs zpool/root rw\n",
        "38 36 0:33 / /dev/shm rw - overlay overlay rw\n"
    ));
    assert!(!is_filesystem_root(&place, &mounts));
    assert!(is_whole_mount_of_non_counting_type(&place, &mounts));
}

/// A folder whose device differs from its parent's but that is no mount point (a Btrfs subvolume) is not a root,
/// while the same folder with a counting mount entry is.
#[test]
fn a_folder_on_another_device_that_is_no_mount_point_is_not_a_root() {
    let place = place_of(Path::new("/dev/shm")).expect("read /dev/shm");
    let without_entry: Vec<MountEntry> =
        parse_mount_points("36 1 0:32 / / rw - zfs zpool/root rw\n");
    assert!(!is_filesystem_root(&place, &without_entry));
    let with_entry: Vec<MountEntry> = parse_mount_points(concat!(
        "36 1 0:32 / / rw - zfs zpool/root rw\n",
        "38 36 0:33 / /dev/shm rw - tmpfs tmpfs rw\n"
    ));
    assert!(is_filesystem_root(&place, &with_entry));
}

/// A root type nobody knows is walked,
/// not counted.
#[test]
fn an_unknown_file_system_type_is_not_a_counting_root() {
    let place = place_of(Path::new("/dev/shm")).expect("read /dev/shm");
    let mounts: Vec<MountEntry> = parse_mount_points(concat!(
        "36 1 0:32 / / rw - zfs zpool/root rw\n",
        "38 36 0:33 / /dev/shm rw - unknown-future-fs source rw\n"
    ));
    assert!(!is_filesystem_root(&place, &mounts));
    assert!(is_whole_mount_of_non_counting_type(&place, &mounts));
    let nested: Vec<PathBuf> = nested_mount_points(&place, &mounts).expect("read the mount list");
    assert!(nested.is_empty());
}

/// A root holding an overlay below it does not list that overlay as countable,
/// the uncounted-mount check names it as a foreign mount,
/// and a tmpfs below it is counted and needs no walk.
#[test]
fn a_nested_overlay_is_uncounted_while_a_nested_tmpfs_is_counted() {
    let root_place = place_of(Path::new("/")).expect("read /");
    let overlay_mounts: Vec<MountEntry> = parse_mount_points(concat!(
        "36 1 0:32 / / rw - zfs zpool/root rw\n",
        "38 36 0:33 / /dev/shm rw - overlay overlay rw\n"
    ));
    let nested_overlay: Vec<PathBuf> =
        nested_mount_points(&root_place, &overlay_mounts).expect("read the mount list");
    assert!(nested_overlay.is_empty());
    assert!(
        has_uncounted_mount_below(&root_place, &overlay_mounts)
            .expect("ask whether an uncounted mount is below")
    );
    let overlay_whole_mounts = countable_whole_mount_paths(&overlay_mounts);
    assert!(!overlay_whole_mounts.contains(&PathBuf::from("/dev/shm")));

    let tmpfs_mounts: Vec<MountEntry> = parse_mount_points(concat!(
        "36 1 0:32 / / rw - zfs zpool/root rw\n",
        "38 36 0:33 / /dev/shm rw - tmpfs tmpfs rw\n"
    ));
    let nested_tmpfs: Vec<PathBuf> =
        nested_mount_points(&root_place, &tmpfs_mounts).expect("read the mount list");
    assert_eq!(nested_tmpfs, vec![PathBuf::from("/dev/shm")]);
    assert!(
        !has_uncounted_mount_below(&root_place, &tmpfs_mounts)
            .expect("ask whether an uncounted mount is below")
    );
    let tmpfs_whole_mounts = countable_whole_mount_paths(&tmpfs_mounts);
    assert!(tmpfs_whole_mounts.contains(&PathBuf::from("/dev/shm")));
}

/// A root's foreign-mount list names an overlay below it and is empty under `-x`.
#[test]
fn foreign_mount_points_drops_every_nested_mount_under_x() {
    let root_place = place_of(Path::new("/")).expect("read /");
    let mounts: Vec<MountEntry> = parse_mount_points(concat!(
        "36 1 0:32 / / rw - zfs zpool/root rw\n",
        "38 36 0:33 / /dev/shm rw - overlay overlay rw\n"
    ));
    let walked: Vec<PathBuf> =
        foreign_mount_points(&root_place, &mounts, false).expect("read the foreign mounts");
    assert_eq!(walked, vec![PathBuf::from("/dev/shm")]);
    let skipped: Vec<PathBuf> =
        foreign_mount_points(&root_place, &mounts, true).expect("read the foreign mounts under -x");
    assert!(skipped.is_empty());
}

/// A Btrfs top mount (root field `/`) counts its whole tree,
/// while a Btrfs subvolume mount (root field `/subvol`,
/// same source) is not a root and is covered so it is not counted
/// or walked again.
#[test]
fn a_btrfs_top_mount_counts_its_tree_and_its_subvolume_mount_does_not_count_twice() {
    let top_place = place_of(Path::new("/dev/shm")).expect("read /dev/shm");
    let top_mounts: Vec<MountEntry> = parse_mount_points(concat!(
        "36 1 0:32 / / rw - zfs zpool/root rw\n",
        "38 36 0:43 / /dev/shm rw - btrfs /dev/loop3 rw\n"
    ));
    assert!(is_filesystem_root(&top_place, &top_mounts));

    let root_place = place_of(Path::new("/")).expect("read /");
    let mounts: Vec<MountEntry> = parse_mount_points(concat!(
        "36 1 0:32 / / rw - zfs zpool/root rw\n",
        "38 36 0:43 / /dev/shm rw - btrfs /dev/loop3 rw\n",
        "39 38 0:43 /subvol /proc rw - btrfs /dev/loop3 rw\n"
    ));
    let subvolume_place = place_of(Path::new("/proc")).expect("read /proc");
    assert!(!is_filesystem_root(&subvolume_place, &mounts));
    let nested: Vec<PathBuf> =
        nested_mount_points(&root_place, &mounts).expect("read the mount list");
    assert_eq!(nested, vec![PathBuf::from("/dev/shm")]);
    let covered: std::collections::HashSet<PathBuf> =
        covered_mount_points(&root_place, &mounts).expect("read covered mounts");
    assert!(covered.contains(&PathBuf::from("/proc")));
    assert!(!covered.contains(&PathBuf::from("/dev/shm")));
    let foreign: Vec<PathBuf> =
        foreign_mount_points(&root_place, &mounts, false).expect("read the foreign mounts");
    assert!(!foreign.contains(&PathBuf::from("/proc")));
}
