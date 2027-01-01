//! Controls for the btrfs ioctl wrappers:
//! the request-number encoding and structure sizes (everywhere),
//! and one real call of each ioctl on a btrfs fixture (where btrfs exists;
//! elsewhere reported by the fixture helper).

use super::*;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_argument_structures::FilesystemInfoArgs;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_argument_structures::SubvolumeInfoArgs;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_argument_structures::VolArgs;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_argument_structures::VolArgsV2;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::BTRFS_IOC_GET_SUBVOL_INFO;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::BTRFS_IOC_INO_LOOKUP;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::BTRFS_IOC_SNAP_CREATE_V2;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::BTRFS_IOC_SNAP_DESTROY;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::BTRFS_IOC_SNAP_DESTROY_V2;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::BTRFS_IOC_SUBVOL_CREATE;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::GENERIC_IOC_LAYOUT;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::HOST_IOC_LAYOUT;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::PARISC_IOC_LAYOUT;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::FILESYSTEM_INFO_BYTES;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::SUBVOLUME_INFO_BYTES;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::VOLUME_ARGUMENT_BYTES;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::WIDE_DIRECTION_IOC_LAYOUT;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::ioc_read_with;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::ioc_read_write_with;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::ioc_write;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::fs_btrfs_ioctl_request_numbers::ioc_write_with;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_btrfs_test_support::removal_allowed;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    BTRFS_SUBVOLUME_ROOT_INODE,
    is_subvolume_root,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

/// The three requests as `_IOW` computes them (`include/uapi/linux/btrfs.h`:
/// type 0x94,
/// numbers 14,
/// 15 and 23,
/// a 4096-byte argument) under the asm-generic encoding that x86,
/// arm,
/// arm64,
/// riscv,
/// s390 and loongarch use:
/// direction 1 at bit 30.
const GENERIC_VALUES: &[u64] = &[0x5000_940e, 0x5000_940f, 0x5000_9417];

/// The same requests under the encoding of powerpc,
/// mips,
/// sparc and alpha (direction 4 at bit 29) and of parisc
///  (direction 2 at bit 30):
/// both give the value the kernel reports for `BTRFS_IOC_SUBVOL_CREATE` on powerpc64le.
const WIDE_VALUES: &[u64] = &[0x9000_940e, 0x9000_940f, 0x9000_9417];

/// The positive control of the encoding:
/// the same function reproduces `libc::FICLONE`,
/// which `libc` defines as `_IOW(0x94, 9, int)` for each architecture,
/// before the btrfs numbers are trusted.
#[test]
fn the_encoding_reproduces_the_clone_request() {
    assert_eq!(
        ioc_write(9, std::mem::size_of::<libc::c_int>()),
        libc::FICLONE
    );
}

/// Each encoding gives the numbers the kernel headers give under it,
/// and the one for the architecture this is built for gives the constants the code uses.
#[test]
fn the_request_numbers_equal_the_header_values_of_every_encoding() {
    for (layout, expected) in [
        (GENERIC_IOC_LAYOUT, GENERIC_VALUES),
        (WIDE_DIRECTION_IOC_LAYOUT, WIDE_VALUES),
        (PARISC_IOC_LAYOUT, WIDE_VALUES),
    ] {
        let computed: [u64; 3] = [
            u64::from(ioc_write_with(layout, 14, VOLUME_ARGUMENT_BYTES)),
            u64::from(ioc_write_with(layout, 15, VOLUME_ARGUMENT_BYTES)),
            u64::from(ioc_write_with(layout, 23, VOLUME_ARGUMENT_BYTES)),
        ];
        assert_eq!(computed, expected, "{layout:?}");
    }
    let on_this_architecture: [u64; 3] = [
        BTRFS_IOC_SUBVOL_CREATE as u64,
        BTRFS_IOC_SNAP_DESTROY as u64,
        BTRFS_IOC_SNAP_CREATE_V2 as u64,
    ];
    let wide: bool = HOST_IOC_LAYOUT == WIDE_DIRECTION_IOC_LAYOUT;
    assert_eq!(
        on_this_architecture,
        if wide { WIDE_VALUES } else { GENERIC_VALUES }
    );
}

/// Both argument structures are 4096 bytes,
/// as the request numbers state,
/// and the name starts where the header says.
#[test]
fn the_argument_structures_have_the_size_the_requests_state() {
    assert_eq!(std::mem::size_of::<VolArgs>(), VOLUME_ARGUMENT_BYTES);
    assert_eq!(
        std::mem::size_of::<FilesystemInfoArgs>(),
        FILESYSTEM_INFO_BYTES
    );
    assert_eq!(
        std::mem::offset_of!(FilesystemInfoArgs, fsid),
        std::mem::size_of::<[u64; 2]>()
    );
    assert_eq!(std::mem::size_of::<VolArgsV2>(), VOLUME_ARGUMENT_BYTES);
    assert_eq!(std::mem::offset_of!(VolArgs, name), 8);
    assert_eq!(std::mem::offset_of!(VolArgsV2, name), 8 + 8 + 8 + 32);
    // The fields of the subvolume's own record start where the header puts them: the tree id, the 256-byte name,
    // parent id, dir id, generation and flags, then the three UUIDs and the transactions.
    assert_eq!(
        std::mem::size_of::<SubvolumeInfoArgs>(),
        SUBVOLUME_INFO_BYTES
    );
    assert_eq!(
        std::mem::offset_of!(SubvolumeInfoArgs, uuid),
        8 + 256 + 8 * 4
    );
    assert_eq!(
        std::mem::offset_of!(SubvolumeInfoArgs, parent_uuid),
        8 + 256 + 8 * 4 + 16
    );
    assert_eq!(
        std::mem::offset_of!(SubvolumeInfoArgs, otransid),
        8 + 256 + 8 * 4 + 16 * 3 + 8
    );
}

/// The request number of the subvolume's own record equals the header's `_IOR(0x94, 60, 504)` under each encoding,
/// and the one this build uses is the value this host's kernel answered.
#[test]
fn the_subvolume_info_request_equals_the_header_values_of_every_encoding() {
    for (layout, expected) in [
        (GENERIC_IOC_LAYOUT, 0x81f8_943cu64),
        (WIDE_DIRECTION_IOC_LAYOUT, 0x41f8_943c),
        (PARISC_IOC_LAYOUT, 0x41f8_943c),
    ] {
        assert_eq!(
            u64::from(ioc_read_with(layout, 60, SUBVOLUME_INFO_BYTES)),
            expected,
            "{layout:?}"
        );
    }
    let wide: bool = HOST_IOC_LAYOUT == WIDE_DIRECTION_IOC_LAYOUT;
    assert_eq!(
        u64::from(BTRFS_IOC_GET_SUBVOL_INFO as u32),
        if wide { 0x41f8_943c } else { 0x81f8_943c }
    );
}

/// A name that is not one plain component is refused with `EINVAL` before any call,
/// for every wrapper.
#[test]
fn a_name_that_is_not_one_component_is_refused_before_any_call() {
    let root: PathBuf = fixture("fs-ioctl-names");
    let long: String = "n".repeat(300);
    for text in ["", ".", "..", "a/b", "a\0b", long.as_str()] {
        let name = std::ffi::OsStr::new(text);
        for error in [
            subvolume_create(root.as_path(), name).expect_err("create refuses"),
            snapshot_create(root.as_path(), root.as_path(), name).expect_err("snapshot refuses"),
            snapshot_destroy(root.as_path(), name).expect_err("destroy refuses"),
        ] {
            assert_eq!(error.errno, libc::EINVAL, "{error}");
        }
    }
    remove(root.as_path());
}

/// A parent that does not exist is a typed error with the missing parent's error number,
/// never a panic.
#[test]
fn a_missing_parent_is_a_typed_error() {
    let root: PathBuf = fixture("fs-ioctl-parent");
    let error: PrimitiveError =
        subvolume_create(root.join("absent").as_path(), std::ffi::OsStr::new("x"))
            .expect_err("no parent");
    assert_eq!(error.errno, libc::ENOENT);
    remove(root.as_path());
}

/// A path with no last component cannot be split.
#[test]
fn a_path_without_a_name_cannot_be_split() {
    let error: PrimitiveError =
        split_parent(Path::new("/"), "BTRFS_IOC_SUBVOL_CREATE").expect_err("the root has no name");
    assert_eq!(error.errno, libc::EINVAL);
    let (parent, name) = split_parent(Path::new("relative"), "x").expect("a bare name");
    assert_eq!(
        (parent, name),
        (PathBuf::from("."), std::ffi::OsString::from("relative"))
    );
}

/// On a filesystem that is not btrfs the ioctls answer with a feature-missing error,
/// which a ladder falls through on.
/// On btrfs this control has nothing to check,
/// and it says so in one line rather than passing without a word.
#[test]
fn off_btrfs_the_ioctls_report_a_missing_feature() {
    let root: PathBuf = fixture("fs-ioctl-off");
    if crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::filesystem_kind(root.as_path())
        == Ok(crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::FilesystemKind::Btrfs)
    {
        eprintln!(
            "BTRFS CONTROL NOT RUN: off-btrfs-ioctls (fixture root {} is on btrfs, and this control needs a filesystem that is not btrfs)",
            root.display()
        );
        remove(root.as_path());
        return;
    }
    let error: PrimitiveError =
        subvolume_create_at(root.join("sub").as_path()).expect_err("not btrfs");
    assert!(error.means_feature_missing(), "{error}");
    let unread = subvolume_info(root.as_path()).expect_err("no subvolume record is readable here");
    assert!(unread.means_feature_missing(), "{unread}");
    remove(root.as_path());
}

/// One real call of each ioctl:
/// create makes a subvolume root,
/// snapshot makes a second one that holds the source's files and shares its data,
/// and destroy removes it (by the ioctl where the mount allows it,
/// else the ioctl is refused with `EPERM` and `rmdir` removes the empty subvolume).
#[test]
fn btrfs_create_snapshot_and_destroy_each_work_once() {
    let Some(root) = btrfs_fixture("fs-ioctl-real") else {
        return;
    };
    let source: PathBuf = root.join("source");
    subvolume_create_at(source.as_path()).expect("create");
    assert_eq!(
        std::fs::metadata(&source).expect("stat").ino(),
        BTRFS_SUBVOLUME_ROOT_INODE
    );
    std::fs::write(source.join("file"), b"content").expect("file in the source");

    let copy: PathBuf = root.join("copy");
    snapshot_create_at(source.as_path(), copy.as_path()).expect("snapshot");
    assert_eq!(is_subvolume_root(copy.as_path()), Ok(true));
    assert_eq!(
        std::fs::read(copy.join("file")).expect("file in the snapshot"),
        b"content"
    );

    // The record the kernel writes into the snapshot names the subvolume it was taken from, and a later transaction.
    let facts: SubvolumeInfo = subvolume_info(copy.as_path()).expect("the facts of the snapshot");
    let origin: SubvolumeInfo = subvolume_info(source.as_path()).expect("the facts of the source");
    assert_ne!(origin.filesystem, [0; 16]);
    assert_ne!(facts.uuid, origin.uuid);
    assert_eq!(facts.filesystem, origin.filesystem);
    assert_eq!(
        facts.parent_uuid, origin.uuid,
        "the snapshot names the subvolume it was taken from"
    );
    // The source is no snapshot of anything, so its own parent is nobody, and the snapshot's record carries a transaction.
    assert_eq!(
        origin.parent_uuid, [0u8; 16],
        "a plain subvolume was taken from no source"
    );
    assert_ne!(
        facts.transid_at_creation, 0,
        "the snapshot's record names the transaction that created it"
    );
    let holding: PathBuf = root.join("plain-for-facts");
    std::fs::create_dir(holding.as_path()).expect("plain directory");
    assert_ne!(
        subvolume_info(holding.as_path())
            .expect("the facts of the holding subvolume")
            .uuid,
        origin.uuid,
        "a plain directory answers with the subvolume that holds it, not with the source"
    );

    let again = snapshot_create_at(source.as_path(), copy.as_path()).expect_err("the name exists");
    assert_eq!(again.errno, libc::EEXIST);
    let plain: PathBuf = root.join("plain");
    std::fs::create_dir(&plain).expect("plain directory");
    let not_a_subvolume = snapshot_create_at(plain.as_path(), root.join("from-plain").as_path())
        .expect_err("a plain directory is no source");
    assert!(not_a_subvolume.means_feature_missing(), "{not_a_subvolume}");

    std::fs::remove_file(copy.join("file")).expect("empty the snapshot");
    if removal_allowed(root.as_path()) {
        subvolume_destroy_at(copy.as_path()).expect("destroy where the mount allows it");
    } else {
        let refused = subvolume_destroy_at(copy.as_path()).expect_err("the mount option is absent");
        assert_eq!(refused.errno, libc::EPERM, "{refused}");
        std::fs::remove_dir(&copy).expect("rmdir removes an empty subvolume");
    }
    assert!(!copy.exists());
    remove(root.as_path());
}

/// An ioctl answers `-1` when its request failed and the request's own value every other time,
/// so a positive answer is a success:
/// `BTRFS_IOC_GET_SUBVOL_INFO` answers 1,
/// and a reader that checks its answer against zero calls the filled structure an error with a stale `errno`.
/// This control holds the reader alone;
/// `answers_of_one_and_zero_return_the_subvolume_record_and_a_negative_answer_fails` holds the place
/// `subvolume_info` hands its answer to,
/// so a comparison written back at the call site fails wherever the suite runs.
#[test]
fn a_positive_ioctl_answer_is_not_a_failure() {
    assert!(
        !is_a_failure(&1),
        "an answer of one is the request's own value, not a failure"
    );
    assert!(!is_a_failure(&0), "an answer of zero is a success");
    assert!(
        is_a_failure(&-1),
        "the answer of a failed request is -1, and `errno` is read only then"
    );
}

/// The fixture's change falls after its tree generation and differs from its creation.
const STATED_CHANGE: u64 = STATED_RECORD.generation + 1;

/// What:
///  The record a stated answer fills:
/// an identity,
/// a parent,
/// a tree generation,
/// a change transaction and a creation transaction.
/// Why:
///   The control compares what the reader returns with the structure the request wrote,
/// so one named value builds both sides,
/// and a change to a field then changes one edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATED_RECORD = { uuid: [3, ...], parentUuid: [5, ...], generation: 11, transidAtCreation: 13 };
/// ```
const STATED_RECORD: SubvolumeInfo = SubvolumeInfo {
    filesystem: *b"test filesystem!",
    uuid: [3u8; 16],
    parent_uuid: [5u8; 16],
    generation: 11,
    transid_at_creation: 13,
};

/// What:
///  A request that fills `arguments` with `STATED_RECORD` and then answers the value it is given.
/// Why:
///   The reader's decision and its record building live in one function,
/// so a control reaches both on a filesystem whose kernel answers the request with `ENOTTY`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filled = (answered: number) => (arguments: SubvolumeInfoArgs) => { Object.assign(arguments, STATED_RECORD); return answered; };
/// ```
fn filled(answered: libc::c_int) -> impl FnOnce(&mut SubvolumeInfoArgs) -> libc::c_int {
    return move |arguments: &mut SubvolumeInfoArgs| -> libc::c_int {
        arguments.uuid = STATED_RECORD.uuid;
        arguments.parent_uuid = STATED_RECORD.parent_uuid;
        arguments.generation = STATED_RECORD.generation;
        arguments.ctransid = STATED_CHANGE;
        arguments.otransid = STATED_RECORD.transid_at_creation;
        return answered;
    };
}

/// What:
///  The whole reading of `BTRFS_IOC_GET_SUBVOL_INFO`'s answer,
/// driven on every host with answers this host's kernel is never asked for:
/// 1 and 0 return the record the request filled,
///  and -1 is the failure.
/// Why:
///   `subvolume_info` hands its answer to `record_from_answer`,
/// so a comparison against zero written back at that call site fails this control wherever it runs,
/// including a host with no btrfs fixture root
/// and a kernel from v7.2 whose every success is 0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recordFromAnswer(operation, path, STATED_RECORD.filesystem, filled(1))).toEqual([STATED_RECORD, STATED_CHANGE]);
/// expect(recordFromAnswer(operation, path, STATED_RECORD.filesystem, filled(0))).toEqual([STATED_RECORD, STATED_CHANGE]);
/// expect(() => recordFromAnswer(operation, path, STATED_RECORD.filesystem, filled(-1))).toThrow();
/// ```
#[test]
fn answers_of_one_and_zero_return_the_subvolume_record_and_a_negative_answer_fails() {
    let operation: &'static str = "BTRFS_IOC_GET_SUBVOL_INFO";
    let path: PathBuf = PathBuf::from("/the/subvolume/the/answer/is/stated/for");
    let on_one = record_from_answer(
        operation,
        path.as_path(),
        STATED_RECORD.filesystem,
        filled(1),
    )
    .expect("an answer of one is the request's own value, not a failure");
    assert_eq!(
        on_one,
        (STATED_RECORD, STATED_CHANGE),
        "the record is the structure the request filled"
    );
    let on_zero = record_from_answer(
        operation,
        path.as_path(),
        STATED_RECORD.filesystem,
        filled(0),
    )
    .expect("an answer of zero is a success");
    assert_eq!(
        on_zero,
        (STATED_RECORD, STATED_CHANGE),
        "an answer of zero fills the record the same way"
    );
    let failure: PrimitiveError = record_from_answer(
        operation,
        path.as_path(),
        STATED_RECORD.filesystem,
        filled(-1),
    )
    .expect_err("the answer of a failed request is -1");
    assert_eq!(
        failure.operation, operation,
        "the failure names the request"
    );
    assert_eq!(
        failure.path, path,
        "the failure names the path the request was about"
    );
}

/// The kernel's answer to `BTRFS_IOC_GET_SUBVOL_INFO`,
/// made here rather than quoted,
/// is 1 for a subvolume that has a parent backref whose search ends inside a leaf,
/// and 0 for one whose search ends at a leaf boundary
/// (`fs/btrfs/ioctl.c` v6.8 line 2200 and v7.1 line 2015 leave its root-backref search's return value in place,
/// v6.8 line 2205 overwrites it with `btrfs_next_leaf`'s 0 when the search runs past the last item of a leaf,
/// and v6.8 line 2238 and v7.1 line 2053 copy the structure out anyway),
/// and 0 for the top-level subvolume
/// and for every subvolume on v7.2 and later,
/// whose reader resets the value at line 2051 before it copies the structure out.
/// The answer of 1 was made on kernel 6.8.0-147 in the 12 GiB btrfs guest of 2026-11-22
/// and on kernel 7.0.0-28 in the guest of 2026-11-30,
/// where the control printed no zero line in any of its four runs
/// (`package/git-policy/cli/doc/btrfs-controls-in-a-guest-2026-11-30.md`);
/// what v7.2 and later answer is read from the source,
/// and no guest of that kernel ran.
/// Why:
///   A reader that takes any nonzero answer as an error cannot read the record of a subvolume whose answer is 1,
/// so this control requires the wrapper to answer with the record the kernel wrote,
/// and says in one line when the kernel answered zero,
/// so that pass is not taken for the positive case this control exists for.
#[test]
fn btrfs_a_positive_answer_to_the_subvolume_record_is_a_success() {
    let Some(root) = btrfs_fixture("fs-ioctl-positive-answer") else {
        return;
    };
    let source: PathBuf = root.join("source");
    subvolume_create_at(source.as_path()).expect("create");
    let directory: std::fs::File =
        std::fs::File::open(source.as_path()).expect("open the subvolume root");
    // SAFETY: `SubvolumeInfoArgs` is plain integers and bytes, so the all-zero value is a valid value.
    let mut written: SubvolumeInfoArgs = unsafe { std::mem::zeroed() };
    // SAFETY: `directory` is open for the call; `written` is the 504-byte structure the request number states.
    let answered: libc::c_int = unsafe {
        libc::ioctl(
            directory.as_raw_fd(),
            BTRFS_IOC_GET_SUBVOL_INFO,
            &mut written,
        )
    };
    assert!(
        !is_a_failure(&answered),
        "the call itself failed: {}",
        std::io::Error::last_os_error()
    );
    if answered == 0 {
        eprintln!(
            "KERNEL ANSWERED ZERO: btrfs_a_positive_answer_to_the_subvolume_record_is_a_success (the kernel answered 0, so the positive answer this control exists for went unexercised: the backref search ended at a leaf boundary, or this kernel is v7.2 or later and resets the value before it copies the structure out)"
        );
    }
    let facts: SubvolumeInfo = subvolume_info(source.as_path())
        .expect("the record's answer is a success whatever value it carries");
    assert_eq!(
        facts.uuid, written.uuid,
        "the wrapper answers with the record the kernel wrote"
    );
    assert_eq!(
        facts.parent_uuid, written.parent_uuid,
        "the wrapper answers with the parent the kernel wrote"
    );
    assert_eq!(
        facts.transid_at_creation, written.otransid,
        "the wrapper answers with the creating transaction the kernel wrote"
    );
    remove(root.as_path());
}

/// `BTRFS_FS_TREE_OBJECTID`:
/// the id of the filesystem's top-level subvolume,
/// the one the request runs no backref search for.
const BTRFS_FS_TREE_OBJECTID: u64 = 5;

/// What:
///  The answer a filesystem's top-level subvolume gives,
/// 0,
/// read by this crate's own reader:
/// the fixture root is a plain directory of that subvolume,
///  whose id the kernel reports in the same structure,
/// so no backref search runs for it
/// and the structure is copied out with an answer of 0.
/// Why:
///   The other btrfs controls read subvolumes they created,
/// whose answer is 1 on a kernel up to v7.1 where the search ends inside a leaf,
/// so the top-level subvolume's 0 reaches this crate's controls only here;
///  a fixture root inside another subvolume prints one line and returns,
///  so that run is green and holds nothing of the wrapper's reading of 0.
///  The fixture root was in the top-level subvolume in the guests of 2026-11-22 and 2026-11-30,
///  and the control printed no not-reached line and passed in each
///  (`package/git-policy/cli/doc/btrfs-controls-in-a-guest-2026-11-30.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = await askTheRequest(root);
/// if (written.treeid !== BTRFS_FS_TREE_OBJECTID) return reportTopLevelNotReached(written.treeid);
/// expect(answered).toBe(0);
/// expect(subvolumeInfo(root)).toEqual(written);
/// ```
#[test]
fn btrfs_the_top_level_subvolumes_answer_of_zero_is_read_as_a_record() {
    let Some(root) = btrfs_fixture("fs-ioctl-top-level-answer") else {
        return;
    };
    let directory: std::fs::File =
        std::fs::File::open(root.as_path()).expect("open the fixture root");
    // SAFETY: `SubvolumeInfoArgs` is plain integers and bytes, so the all-zero value is a valid value.
    let mut written: SubvolumeInfoArgs = unsafe { std::mem::zeroed() };
    // SAFETY: `directory` is open for the call; `written` is the 504-byte structure the request number states.
    let answered: libc::c_int = unsafe {
        libc::ioctl(
            directory.as_raw_fd(),
            BTRFS_IOC_GET_SUBVOL_INFO,
            &mut written,
        )
    };
    assert!(
        !is_a_failure(&answered),
        "the call itself failed: {}",
        std::io::Error::last_os_error()
    );
    if written.treeid != BTRFS_FS_TREE_OBJECTID {
        eprintln!(
            "TOP-LEVEL FIXTURE NOT REACHED: btrfs_the_top_level_subvolumes_answer_of_zero_is_read_as_a_record (the fixture root {} belongs to subvolume {}, not the filesystem's top-level subvolume {}; point CLI_GIT_TEST_ROOT at the top-level subvolume to exercise its answer)",
            root.display(),
            written.treeid,
            BTRFS_FS_TREE_OBJECTID
        );
        remove(root.as_path());
        return;
    }
    assert_eq!(
        answered, 0,
        "the top-level subvolume runs no backref search, so its answer is 0"
    );
    let facts: SubvolumeInfo = subvolume_info(root.as_path())
        .expect("the top-level subvolume's answer of zero is a record, not an error");
    assert_eq!(
        facts.uuid, written.uuid,
        "the wrapper answers with the record the kernel wrote"
    );
    remove(root.as_path());
}

/// The destroy ioctl on a subvolume that holds a nested subvolume is refused,
/// so removal goes deepest first.
#[test]
fn btrfs_a_subvolume_with_a_nested_subvolume_is_not_destroyed_in_one_step() {
    let Some(root) = btrfs_fixture("fs-ioctl-nested") else {
        return;
    };
    if !removal_allowed(root.as_path()) {
        remove(root.as_path());
        return;
    }
    let outer: PathBuf = root.join("outer");
    subvolume_create_at(outer.as_path()).expect("outer");
    subvolume_create_at(outer.join("inner").as_path()).expect("inner");
    let refused =
        subvolume_destroy_at(outer.as_path()).expect_err("a nested subvolume blocks the destroy");
    assert_eq!(refused.errno, libc::ENOTEMPTY, "{refused}");
    subvolume_destroy_at(outer.join("inner").as_path()).expect("inner first");
    subvolume_destroy_at(outer.as_path()).expect("then outer");
    remove(root.as_path());
}

/// The two requests added for the destroy by id,
/// as `_IOW` and `_IOWR` compute them under each encoding (type 0x94,
/// numbers 63 and 18,
/// a 4096-byte argument):
/// the asm-generic encoding,
/// the wide one,
/// and parisc's.
#[test]
fn the_requests_for_the_destroy_by_id_equal_the_header_values_of_every_encoding() {
    const GENERIC_DESTROY_V2: u32 = 0x5000_943f;
    const WIDE_DESTROY_V2: u32 = 0x9000_943f;
    const LOOKUP: u32 = 0xd000_9412;
    for (layout, destroy) in [
        (GENERIC_IOC_LAYOUT, GENERIC_DESTROY_V2),
        (WIDE_DIRECTION_IOC_LAYOUT, WIDE_DESTROY_V2),
        (PARISC_IOC_LAYOUT, WIDE_DESTROY_V2),
    ] {
        assert_eq!(
            ioc_write_with(layout, 63, VOLUME_ARGUMENT_BYTES),
            destroy,
            "{layout:?}"
        );
        assert_eq!(
            ioc_read_write_with(layout, 18, VOLUME_ARGUMENT_BYTES),
            LOOKUP,
            "{layout:?}"
        );
    }
    assert_eq!(BTRFS_IOC_INO_LOOKUP as u64, u64::from(LOOKUP));
    let wide: bool = HOST_IOC_LAYOUT == WIDE_DIRECTION_IOC_LAYOUT;
    assert_eq!(
        BTRFS_IOC_SNAP_DESTROY_V2 as u64,
        u64::from(if wide {
            WIDE_DESTROY_V2
        } else {
            GENERIC_DESTROY_V2
        })
    );
}

/// A subvolume's id names it for good:
/// two subvolumes have two ids;
/// the destroy by id removes the one whose id it is given,
///  through a directory of the filesystem that is not its parent,
/// and leaves the other (where the mount allows it;
/// else the kernel refuses with `EPERM`,
/// which also shows the request was understood and the id resolved).
#[test]
fn btrfs_the_destroy_by_id_removes_the_subvolume_whose_id_it_is_given() {
    let Some(root) = btrfs_fixture("fs-ioctl-by-id") else {
        return;
    };
    let (first, second) = (root.join("first"), root.join("second"));
    subvolume_create_at(first.as_path()).expect("first");
    subvolume_create_at(second.as_path()).expect("second");
    let first_id: u64 = subvolume_id(
        &std::fs::File::open(first.as_path()).expect("open"),
        first.as_path(),
    )
    .expect("id of the first");
    let second_id: u64 = subvolume_id(
        &std::fs::File::open(second.as_path()).expect("open"),
        second.as_path(),
    )
    .expect("id of the second");
    assert_ne!(first_id, second_id);
    // A file inside a subvolume belongs to that subvolume's id.
    std::fs::write(first.join("file"), b"x").expect("file");
    assert_eq!(
        subvolume_id(
            &std::fs::File::open(first.join("file")).expect("open"),
            first.as_path()
        )
        .expect("id of a file"),
        first_id
    );
    // The path moves; the id still leads to the same subvolume.
    std::fs::remove_file(first.join("file")).expect("empty it");
    std::fs::rename(first.as_path(), root.join("renamed")).expect("rename");
    let through: std::fs::File =
        std::fs::File::open(root.as_path()).expect("any directory of the filesystem");
    if removal_allowed(root.as_path()) {
        snapshot_destroy_by_id(&through, first_id, first.as_path()).expect("destroy by id");
        assert!(
            !root.join("renamed").exists(),
            "the subvolume with that id is gone, under its new name"
        );
        assert!(second.is_dir(), "the other one is untouched");
    } else {
        let refused = snapshot_destroy_by_id(&through, first_id, first.as_path())
            .expect_err("the mount option is absent");
        assert_eq!(refused.errno, libc::EPERM, "{refused}");
        assert!(root.join("renamed").is_dir() && second.is_dir());
    }
    remove(root.as_path());
}

//region The process table read on two subvolumes that number their files alike

/// What:
///  The controls below are the process table's own question asked on a btrfs fixture,
///  so they stand beside the ioctl that makes the two subvolumes they need.
/// Why:
///  A file the placement data gives `starting-and-watching-programs` may name no program file,
///  and the subvolumes are this program's ioctl,
///  so the control that needs one is the program's
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  "Tests that name a higher crate").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a program control: btrfsSubvolume(create) then the library's processesUsing
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::which_programs_use_a_file_or_folder::processes_using;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::{
    UseScan,
    UseTarget,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::path::Path;
use std::process::Command;

/// What:
///  A sleeping process that stands in for a live wrapper or Git process,
///  stopped and reaped when the test ends.
/// Why:
///   A control of "a live process holds this" needs a real process number that exists,
///  and a failed assertion must not leave the sleeper running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using sleeper = spawnSleeper({ cwd, stdin });
/// ```
#[cfg(unix)]
struct Sleeper(Option<std::process::Child>);

/// Starting a sleeper.
#[cfg(unix)]
impl Sleeper {
    /// What:
    ///  Start `sleep` with a working directory and a file as its standard input.
    /// Why:
    ///   The working directory and the open descriptor are the two ways the scan sees a process use a path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawn('sleep', ['120'], { cwd, stdio: [openSync(file), 'ignore', 'ignore'] })
    /// ```
    fn start(
        directory: &Path,
        held: Option<&Path>,
    ) -> Sleeper {
        let mut command: Command = Command::new("sleep");
        command
            .arg("120")
            .current_dir(directory)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        match held {
            Some(file) => command.stdin(
                std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(file)
                    .expect("the file to hold open for writing"),
            ),
            None => command.stdin(std::process::Stdio::null()),
        };
        return Sleeper(Some(spawn_owned(&mut command).expect("the sleeper starts")));
    }

    /// The sleeper's process number.
    fn pid(&self) -> i64 {
        return i64::from(self.0.as_ref().expect("a sleeper that is still held").id());
    }
}

/// Stopping a sleeper.
#[cfg(unix)]
impl Drop for Sleeper {
    /// Kill and reap the process,
    ///  reaping it within a bound of its own.
    fn drop(&mut self) {
        // What: `take` moves the child out of the sleeper, since the reap below needs the child itself.
        // Why:  `wait_within` reaps a child it owns at a bound, and a `Drop` cannot move a plain field out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = this.child; this.child = undefined; if (held === undefined) return; held.kill(); waitWithin(held, STOP_GRACE);
        // ```
        let Some(mut child): Option<std::process::Child> = self.0.take() else {
            return;
        };
        // What: `kill` sends the sleeper the request that ends it, and `wait_within` collects it at the stop's grace.
        // Why:  A killed child the kernel holds cannot then hold the whole test run at its end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // held.kill(); waitWithin(held, STOP_GRACE);
        // ```
        let _ = child.kill();
        let _ = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            child,
            monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE,
        );
    }
}

/// Two files of two btrfs subvolumes that share an inode number on one mount are two files:
/// a process holding one is not a user of the other,
/// and the same scan does find that process when it is asked about the file it holds
/// (audit of 2026-11-09,
/// finding 4).
#[cfg(target_os = "linux")]
#[test]
fn two_subvolumes_that_share_an_inode_number_are_two_files() {
    let Some(root) = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture(
        "process-use-subvolumes",
    ) else {
        return;
    };
    let first: PathBuf = root.join("sv-a");
    let second: PathBuf = root.join("sv-b");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(first.as_path())
        .expect("the first subvolume");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(second.as_path())
        .expect("the second subvolume");
    let lock: PathBuf = first.join("index.lock");
    let held: PathBuf = second.join("held");
    std::fs::write(&lock, b"").expect("lock");
    std::fs::write(&held, b"x").expect("the file the other subvolume holds");
    let lock_metadata: std::fs::Metadata = std::fs::metadata(&lock).expect("lock metadata");
    let held_metadata: std::fs::Metadata = std::fs::metadata(&held).expect("held metadata");
    assert_eq!(
        lock_metadata.ino(),
        held_metadata.ino(),
        "the two subvolumes number their first file alike"
    );
    assert_ne!(
        lock_metadata.dev(),
        held_metadata.dev(),
        "and give it a device number of its own"
    );
    let holder: Sleeper = Sleeper::start(root.as_path(), Some(held.as_path()));
    let own: UseScan = processes_using(&UseTarget::File {
        device: held_metadata.dev(),
        inode: held_metadata.ino(),
        who: monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::AnyoneWithItOpen,
    });
    assert!(
        own.users.iter().any(|user| {
            return user.pid == holder.pid();
        }),
        "the scan finds the process that holds the file: {own:?}"
    );
    let lock_users: UseScan = processes_using(&UseTarget::File {
        device: lock_metadata.dev(),
        inode: lock_metadata.ino(),
        who: monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::AnyoneWithItOpen,
    });
    assert!(
        !lock_users.users.iter().any(|user| {
            return user.pid == holder.pid();
        }),
        "a process holding another subvolume's file is no user of the lock: {lock_users:?}"
    );
    drop(holder);
    remove(root.as_path());
}

//endregion
