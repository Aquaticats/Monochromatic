//! Controls for the watch that keeps a clone changed after the comparison and before its unmount:
//!  a file written after its entry was compared keeps the tree and names its path,
//!  a new file created after the comparison keeps the tree and names its path,
//!  a change to the clone root itself keeps the tree and names that reason,
//!  reading files does not count as a change,
//!  and an unchanged tree after the unmount is not kept.

use super::WritesAfterTheComparison;
use super::super::add_proof_keep_tree_after_a_late_write::{
    RemountsTheClone,
    keep_the_tree_if_written_after_the_comparison,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_kept_path::read_kept_path;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_origin_changes::compare_a_clone_with_a_fresh_copy;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::cell::Cell;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A remount answer that records whether the late check asked for it.
/// Why:
///  A host control has no ZFS pool to mount a clone with,
///  and it still checks that a kept tree asks for the remount where it stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordedRemount implements RemountsTheClone { called = false; }
/// ```
struct RecordedRemount {
    /// Whether `mount_again` was called.
    called: Cell<bool>,
}

impl RecordedRemount {
    /// A remount answer that has not been called yet.
    fn new() -> RecordedRemount {
        return RecordedRemount {
            called: Cell::new(false),
        };
    }

    /// Whether the late check asked for the remount.
    fn was_called(&self) -> bool {
        return self.called.get();
    }
}

impl RemountsTheClone for RecordedRemount {
    fn mount_again(&self) -> Result<(), String> {
        self.called.set(true);
        return Ok(());
    }
}

/// Copy a small fixture tree for the comparison's clone.
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    std::fs::create_dir_all(to).expect("the copy folder");
    for listed in std::fs::read_dir(from).expect("the source lists") {
        let entry = listed.expect("one entry");
        let target: PathBuf = to.join(entry.file_name());
        let kind = entry.file_type().expect("the entry kind");
        if kind.is_dir() {
            copy_tree(entry.path().as_path(), target.as_path());
        } else {
            std::fs::hard_link(entry.path(), target.as_path()).expect("a linked file");
        }
    }
}

/// What:
///  One fresh tree,
///  one clone with the same files,
///  a home and a mounted-phase record.
/// Why:
///  Every control needs a comparison that accepts the clone before it makes its late change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aFreshAndClonedPair('name');
/// ```
fn a_fresh_and_cloned_pair(name: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf, BindingRecord) {
    let root: PathBuf = fixture(name);
    let fresh: PathBuf = root.join("fresh");
    let clone: PathBuf = root.join("clone");
    let home: PathBuf = root.join("home");
    let registration: PathBuf = root.join("registration");
    std::fs::create_dir_all(fresh.join("dir").as_path()).expect("the fresh directory");
    std::fs::create_dir_all(home.as_path()).expect("the home");
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    std::fs::write(fresh.join("plain.txt"), b"plain\n").expect("the plain file");
    std::fs::write(fresh.join("dir/inner.txt"), b"inner\n").expect("the inner file");
    copy_tree(fresh.as_path(), clone.as_path());
    let record: BindingRecord = record_naming(
        Phase::Mounted,
        clone.as_path(),
        registration.as_path(),
        Some(b"gitdir: fixture\n".to_vec()),
    );
    return (root, fresh, clone, home, record);
}

/// A file written after its entry was compared keeps the tree and names the path.
#[test]
fn a_file_saved_after_its_entry_was_compared_and_before_the_unmount_keeps_the_tree() {
    let (root, fresh, clone, home, record) =
        a_fresh_and_cloned_pair("writes-after-comparison-saved-file");
    let watch: WritesAfterTheComparison =
        WritesAfterTheComparison::watch_every_folder(clone.as_path())
            .expect("the clone folders are watched");
    compare_a_clone_with_a_fresh_copy(
        clone.as_path(),
        fresh.as_path(),
        home.as_path(),
        "topic",
        &record.nonce,
    )
    .expect("the clone equals the fresh copy before the save");
    std::fs::write(
        clone.join("dir/inner.txt"),
        b"saved after its entry was compared\n",
    )
    .expect("the person saves the file");
    let remount: RecordedRemount = RecordedRemount::new();
    let answer: Result<(), String> = keep_the_tree_if_written_after_the_comparison(
        Some(watch),
        "topic",
        clone.as_path(),
        &record,
        home.as_path(),
        &remount,
    );
    if answer.is_ok() {
        std::fs::remove_dir_all(clone.as_path()).expect("the clone would be destroyed");
    }
    let refused: String = answer.expect_err("the late save keeps the tree");
    assert!(clone.exists(), "the clone stays");
    assert!(
        remount.was_called(),
        "the clone is mounted again where it was"
    );
    assert!(
        refused.contains("cannot prove that the worktree"),
        "{refused}"
    );
    assert!(refused.contains("are kept"), "{refused}");
    assert!(refused.contains("dir/inner.txt"), "{refused}");
    assert!(refused.contains("was written"), "{refused}");
    assert_eq!(
        std::fs::read(clone.join("dir/inner.txt")).expect("the saved file stays"),
        b"saved after its entry was compared\n"
    );
    let kept = read_kept_path(home.as_path(), "topic", &record.nonce)
        .expect("the changed path is recorded for the next command");
    assert_eq!(kept.path, b"dir/inner.txt");
    assert!(kept.facts.is_some());
    remove(root.as_path());
}

/// A new file created after the comparison keeps the tree and names the path.
#[test]
fn a_new_file_created_after_the_comparison_keeps_the_tree_and_names_it() {
    let (root, fresh, clone, home, record) =
        a_fresh_and_cloned_pair("writes-after-comparison-new-file");
    let watch: WritesAfterTheComparison =
        WritesAfterTheComparison::watch_every_folder(clone.as_path())
            .expect("the clone folders are watched");
    compare_a_clone_with_a_fresh_copy(
        clone.as_path(),
        fresh.as_path(),
        home.as_path(),
        "topic",
        &record.nonce,
    )
    .expect("the clone equals the fresh copy before the new file");
    std::fs::write(clone.join("late.txt"), b"a person's new file\n")
        .expect("the new file is saved");
    let remount: RecordedRemount = RecordedRemount::new();
    let refused: String = keep_the_tree_if_written_after_the_comparison(
        Some(watch),
        "topic",
        clone.as_path(),
        &record,
        home.as_path(),
        &remount,
    )
    .expect_err("the late new file keeps the tree");
    assert!(
        remount.was_called(),
        "the clone is mounted again where it was"
    );
    assert!(refused.contains("late.txt"), "{refused}");
    assert!(refused.contains("was created"), "{refused}");
    assert!(refused.contains("are kept"), "{refused}");
    assert!(
        clone.join("late.txt").exists(),
        "the new file stays in the clone"
    );
    remove(root.as_path());
}

/// A change to the clone root keeps the tree and names the reason when there is no path.
#[test]
fn a_change_to_the_clone_root_keeps_the_tree_and_names_the_reason() {
    let (root, fresh, clone, home, record) =
        a_fresh_and_cloned_pair("writes-after-comparison-root-change");
    let watch: WritesAfterTheComparison =
        WritesAfterTheComparison::watch_every_folder(clone.as_path())
            .expect("the clone folders are watched");
    compare_a_clone_with_a_fresh_copy(
        clone.as_path(),
        fresh.as_path(),
        home.as_path(),
        "topic",
        &record.nonce,
    )
    .expect("the clone equals the fresh copy before the root change");
    std::fs::set_permissions(clone.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the clone root's mode changes");
    let remount: RecordedRemount = RecordedRemount::new();
    let refused: String = keep_the_tree_if_written_after_the_comparison(
        Some(watch),
        "topic",
        clone.as_path(),
        &record,
        home.as_path(),
        &remount,
    )
    .expect_err("the root change keeps the tree");
    assert!(
        remount.was_called(),
        "the clone is mounted again where it was"
    );
    assert!(refused.contains("the clone root"), "{refused}");
    assert!(refused.contains("metadata changed"), "{refused}");
    assert!(refused.contains("are kept"), "{refused}");
    assert!(
        read_kept_path(home.as_path(), "topic", &record.nonce).is_none(),
        "a root change records no child path"
    );
    remove(root.as_path());
}

/// Reading files after the comparison does not keep the tree.
#[test]
fn reading_files_after_the_comparison_does_not_count_as_a_change() {
    let (root, fresh, clone, home, record) =
        a_fresh_and_cloned_pair("writes-after-comparison-reading");
    let watch: WritesAfterTheComparison =
        WritesAfterTheComparison::watch_every_folder(clone.as_path())
            .expect("the clone folders are watched");
    compare_a_clone_with_a_fresh_copy(
        clone.as_path(),
        fresh.as_path(),
        home.as_path(),
        "topic",
        &record.nonce,
    )
    .expect("the clone equals the fresh copy");
    let _read: Vec<u8> = std::fs::read(clone.join("plain.txt")).expect("a person reads the file");
    let _read_inner: Vec<u8> =
        std::fs::read(clone.join("dir/inner.txt")).expect("a person reads the inner file");
    let remount: RecordedRemount = RecordedRemount::new();
    keep_the_tree_if_written_after_the_comparison(
        Some(watch),
        "topic",
        clone.as_path(),
        &record,
        home.as_path(),
        &remount,
    )
    .expect("reading does not keep the tree");
    assert!(
        !remount.was_called(),
        "nothing changed, so nothing is mounted again"
    );
    assert!(
        read_kept_path(home.as_path(), "topic", &record.nonce).is_none(),
        "no kept path is recorded"
    );
    remove(root.as_path());
}
