//! What:
//! Tests of judging a remembered checkout by the mount it stood on.
//! Why:
//! A checkout deleted with the folder above it must be forgotten,
//! while one whose disk is not mounted now must keep every named image and volume until the record is old.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // remembered-checkout-on-its-mount.unit.test.ts
//! ```

/// Import the judging function and its states.
use super::{
    RememberedCheckout,
    RememberedCheckoutState,
    judge_remembered_checkout,
};
/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;
/// Import the mount entry type and the mountinfo parser.
use crate::mountinfo::{
    MountEntry,
    parse_mountinfo,
};
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// A mount table with the root filesystem and one mount at each path given.
fn mounts_with(paths: &[&Path]) -> Vec<MountEntry> {
    let mut text: String = String::from("1 0 0:1 / / rw - rootfs rootfs rw\n");
    for (index, path) in paths.iter().enumerate() {
        let escaped: String = path.display().to_string().replace(' ', "\\040");
        text.push_str(&format!(
            "{} 1 0:{} / {} rw - ext4 /dev/fixture rw\n",
            index + 2,
            index + 2,
            escaped
        ));
    }
    return parse_mountinfo(&text);
}

/// Makes a records file written now and answers its path.
fn record_file(
    root: &Path,
    old: bool,
) -> PathBuf {
    let folder: PathBuf = root.join("state").join("checkouts");
    std::fs::create_dir_all(&folder).expect("checkouts folder");
    let record: PathBuf = folder.join("0123456789abcdef");
    std::fs::write(&record, b"not read by the judgement").expect("record file");
    if old {
        let old_time = std::time::SystemTime::now()
            .checked_sub(std::time::Duration::from_secs(40 * 86_400))
            .expect("forty days ago");
        let file = std::fs::File::options()
            .write(true)
            .open(&record)
            .expect("record");
        file.set_times(std::fs::FileTimes::new().set_modified(old_time))
            .expect("old time");
    }
    return record;
}

/// Makes a folder and the checkout below it,
/// answers the checkout path and removes the checkout.
fn gone_checkout_in(folder: &Path) -> PathBuf {
    let checkout: PathBuf = folder.join("checkout");
    std::fs::create_dir_all(&checkout).expect("checkout folder");
    std::fs::remove_dir_all(&checkout).expect("remove the checkout");
    return checkout;
}

/// The wall clock in seconds since 1970.
fn now_seconds() -> i64 {
    return std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| return i64::try_from(since.as_secs()).expect("a second"))
        .expect("a clock after 1970");
}

/// The age at which a record of a disk that never comes back goes.
const FORGET_AFTER_SECONDS: i64 = 7 * 86_400;

#[test]
fn a_checkout_gone_with_its_parent_on_the_same_mount_is_forgotten() {
    let root = scratch();
    let disk: PathBuf = root.path().join("disk");
    let job: PathBuf = disk.join("job");
    std::fs::create_dir_all(&job).expect("job folder");
    let checkout: PathBuf = gone_checkout_in(&job);
    std::fs::remove_dir_all(&job).expect("remove the job folder");
    let mounts: Vec<MountEntry> = mounts_with(&[&disk]);
    let recorded: RememberedCheckout = RememberedCheckout {
        record: record_file(root.path(), false),
        folder: checkout,
        mount_point: disk.display().to_string(),
    };
    assert_eq!(
        judge_remembered_checkout(&recorded, &mounts, now_seconds(), FORGET_AFTER_SECONDS),
        RememberedCheckoutState::Forgotten
    );
}

#[test]
fn a_checkout_whose_disk_is_not_mounted_keeps_everything_named() {
    let root = scratch();
    let disk: PathBuf = root.path().join("disk");
    let data: PathBuf = disk.join("data");
    let job: PathBuf = data.join("job");
    std::fs::create_dir_all(&job).expect("job folder");
    let checkout: PathBuf = gone_checkout_in(&job);
    std::fs::remove_dir_all(&data).expect("disk is gone");
    let mounts: Vec<MountEntry> = mounts_with(&[&disk]);
    let recorded: RememberedCheckout = RememberedCheckout {
        record: record_file(root.path(), false),
        folder: checkout,
        mount_point: data.display().to_string(),
    };
    let judged = judge_remembered_checkout(&recorded, &mounts, now_seconds(), FORGET_AFTER_SECONDS);
    assert!(
        matches!(judged, RememberedCheckoutState::Unreadable(_)),
        "{judged:?}"
    );
}

#[test]
fn a_checkout_on_a_disk_mounted_below_another_one_needs_that_disk_there() {
    let root = scratch();
    let disk: PathBuf = root.path().join("disk");
    let data: PathBuf = disk.join("data");
    let job: PathBuf = data.join("job");
    std::fs::create_dir_all(&job).expect("job folder");
    let checkout: PathBuf = gone_checkout_in(&job);
    std::fs::remove_dir_all(&job).expect("remove the job folder");
    let recorded: RememberedCheckout = RememberedCheckout {
        record: record_file(root.path(), false),
        folder: checkout,
        mount_point: data.display().to_string(),
    };
    let with_disk: Vec<MountEntry> = mounts_with(&[&disk, &data]);
    assert_eq!(
        judge_remembered_checkout(&recorded, &with_disk, now_seconds(), FORGET_AFTER_SECONDS),
        RememberedCheckoutState::Forgotten
    );
    let only_disk: Vec<MountEntry> = mounts_with(&[&disk]);
    let without_disk =
        judge_remembered_checkout(&recorded, &only_disk, now_seconds(), FORGET_AFTER_SECONDS);
    assert!(
        matches!(without_disk, RememberedCheckoutState::Unreadable(_)),
        "{without_disk:?}"
    );
}

#[test]
fn a_record_of_a_disk_that_never_comes_back_goes_once_it_is_old() {
    let root = scratch();
    let disk: PathBuf = root.path().join("disk");
    let data: PathBuf = disk.join("data");
    std::fs::create_dir_all(&disk).expect("disk folder");
    let recorded: RememberedCheckout = RememberedCheckout {
        record: record_file(root.path(), true),
        folder: data.join("checkout"),
        mount_point: data.display().to_string(),
    };
    let mounts: Vec<MountEntry> = mounts_with(&[&disk]);
    assert_eq!(
        judge_remembered_checkout(&recorded, &mounts, now_seconds(), FORGET_AFTER_SECONDS),
        RememberedCheckoutState::Forgotten
    );
}

#[test]
fn an_empty_mount_point_folder_now_keeps_everything_named() {
    let root = scratch();
    let disk: PathBuf = root.path().join("disk");
    let data: PathBuf = disk.join("data");
    std::fs::create_dir_all(&data).expect("empty mount point folder");
    let mounts: Vec<MountEntry> = mounts_with(&[&disk]);
    let recorded: RememberedCheckout = RememberedCheckout {
        record: record_file(root.path(), false),
        folder: data.join("checkout"),
        mount_point: data.display().to_string(),
    };
    let judged = judge_remembered_checkout(&recorded, &mounts, now_seconds(), FORGET_AFTER_SECONDS);
    assert!(
        matches!(judged, RememberedCheckoutState::Unreadable(_)),
        "{judged:?}"
    );
}

#[test]
fn an_escaped_mount_point_in_mountinfo_is_read_as_the_folder_name() {
    let root = scratch();
    let spaced: PathBuf = root.path().join("my disk");
    std::fs::create_dir_all(&spaced).expect("spaced folder");
    let mounts: Vec<MountEntry> = mounts_with(&[&spaced]);
    let recorded: RememberedCheckout = RememberedCheckout {
        record: record_file(root.path(), false),
        folder: spaced.join("gone").join("checkout"),
        mount_point: spaced.display().to_string(),
    };
    assert_eq!(
        judge_remembered_checkout(&recorded, &mounts, now_seconds(), FORGET_AFTER_SECONDS),
        RememberedCheckoutState::Forgotten
    );
}

#[test]
fn an_existing_checkout_on_another_mount_now_keeps_everything_named() {
    let root = scratch();
    let disk: PathBuf = root.path().join("disk");
    std::fs::create_dir_all(&disk).expect("disk folder");
    let mounts: Vec<MountEntry> = mounts_with(&[]);
    let recorded: RememberedCheckout = RememberedCheckout {
        record: record_file(root.path(), false),
        folder: disk,
        mount_point: String::from("/an/unmounted/disk"),
    };
    let judged = judge_remembered_checkout(&recorded, &mounts, now_seconds(), FORGET_AFTER_SECONDS);
    assert!(
        matches!(judged, RememberedCheckoutState::Unreadable(_)),
        "{judged:?}"
    );
}
