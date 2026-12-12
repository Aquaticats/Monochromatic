//! Controls for the evidence a record written before a snapshot leaves:
//! the source it is taken from,
//! and the transaction that creation must be later than.

use super::*;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_atomic_write::write_atomic;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root;
use std::path::PathBuf;

/// Equal transaction numbers only give a bound on the same Btrfs filesystem.
/// The source and journal may still be different subvolumes there.
#[cfg(target_os = "linux")]
#[test]
fn a_journal_bounds_only_snapshots_on_its_own_filesystem() {
    let change = u64::MIN + 1;
    let source = SubvolumeInfo {
        filesystem: *b"test filesystem!",
        uuid: *b"stated source id",
        parent_uuid: [0; 16],
        generation: change,
        transid_at_creation: change,
    };
    let journal = SubvolumeInfo {
        uuid: *b"stated common id",
        ..source
    };
    let proved = origin_on_one_filesystem(&source, &journal, change)
        .expect("the two subvolumes share a transaction counter");
    assert_eq!(proved.filesystem, source.filesystem);
    assert_eq!(proved.parent, source.uuid);
    assert_eq!(proved.after, journal.generation);
    let other = SubvolumeInfo {
        filesystem: *b"other filesystem",
        ..journal
    };
    assert_eq!(origin_on_one_filesystem(&source, &other, change), None);
    assert_eq!(origin_on_one_filesystem(&source, &journal, 0), None);
    let anonymous = SubvolumeInfo {
        filesystem: [0; 16],
        ..source
    };
    assert_eq!(
        origin_on_one_filesystem(&anonymous, &anonymous, change),
        None
    );
}

/// A subvolume that stands for a checkout,
/// and a journal directory that has taken one durable write,
/// as the binding record of an add does before this rung.
#[cfg(target_os = "linux")]
fn source_and_a_written_journal(label: &str) -> Option<(PathBuf, PathBuf)> {
    let root: PathBuf = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture(label)?;
    let source: PathBuf = root.join("source");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(source.as_path())
        .expect("the source subvolume");
    std::fs::write(source.join("tracked.txt"), b"tracked").expect("a file");
    let common: PathBuf = source.join(".git");
    std::fs::create_dir_all(journal_root(common.as_path())).expect("the journal root");
    // The write is flushed, as the binding record is, so the journal's subvolume carries the transaction it took.
    write_atomic(
        journal_root(common.as_path()).join("anchor").as_path(),
        b"anchor\n",
        "anchor",
    )
    .expect("a durable write");
    return Some((root, source));
}

/// A snapshot made after the record is proved by the source it names and the transaction it follows.
#[cfg(target_os = "linux")]
#[test]
fn a_snapshot_made_after_the_record_is_proved() {
    let Some((root, source)) = source_and_a_written_journal("origin-after") else {
        return;
    };
    let origin: SnapshotOrigin =
        origin_of_the_source(source.as_path(), source.join(".git").as_path())
            .expect("the source is a subvolume");
    let stage: PathBuf = root.join("stage");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::snapshot_create_at(source.as_path(), stage.as_path())
        .expect("the snapshot");
    assert_eq!(
        proved_created_after_the_record(stage.as_path(), &origin),
        Ok(()),
        "the filesystem says this snapshot followed the recorded transaction"
    );
    remove(root.as_path());
}

/// A snapshot a person made before the record is not proved,
/// because the filesystem says it was made in or before the transaction the record names.
#[cfg(target_os = "linux")]
#[test]
fn a_snapshot_made_before_the_record_is_not_proved() {
    let Some((root, source)) = source_and_a_written_journal("origin-before") else {
        return;
    };
    // The same source can be snapshotted twice without a change to its own tree.
    // An intervening snapshot on another subvolume moves the pool's transaction on
    // while the first tree can keep its earlier generation.
    let anchor: PathBuf = root.join("unchanged-source");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::snapshot_create_at(source.as_path(), anchor.as_path())
        .expect("commit the source tree");
    let unrelated: PathBuf = root.join("another-snapshot");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::snapshot_create_at(anchor.as_path(), unrelated.as_path())
        .expect("move the filesystem on without changing the source");
    let person: PathBuf = root.join("a-persons-snapshot");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::snapshot_create_at(source.as_path(), person.as_path())
        .expect("the person's snapshot");
    write_atomic(
        journal_root(source.join(".git").as_path())
            .join("anchor")
            .as_path(),
        b"anchor\n",
        "anchor",
    )
    .expect("a later durable write");
    let origin: SnapshotOrigin =
        origin_of_the_source(source.as_path(), source.join(".git").as_path())
            .expect("the source is a subvolume");
    let earlier =
        crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_info(
            person.as_path(),
        )
        .expect("the snapshot already exists when the source is read");
    assert!(
        earlier.transid_at_creation <= origin.after,
        "the earlier snapshot was made in transaction {}, but the recorded boundary was {}",
        earlier.transid_at_creation,
        origin.after,
    );
    let reason: String = proved_created_after_the_record(person.as_path(), &origin)
        .expect_err("the person's snapshot was made before the record");
    assert!(
        reason.contains("made in transaction"),
        "the reason names when the filesystem says it was made: {reason}"
    );
    remove(root.as_path());
}

/// A snapshot of another source made after the record is not proved,
/// because the filesystem says it was taken from elsewhere.
#[cfg(target_os = "linux")]
#[test]
fn a_snapshot_of_another_source_is_not_proved() {
    let Some((root, source)) = source_and_a_written_journal("origin-elsewhere") else {
        return;
    };
    let elsewhere: PathBuf = root.join("elsewhere");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(elsewhere.as_path())
        .expect("another subvolume");
    let origin: SnapshotOrigin =
        origin_of_the_source(source.as_path(), source.join(".git").as_path())
            .expect("the source is a subvolume");
    let stage: PathBuf = root.join("stage");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::snapshot_create_at(elsewhere.as_path(), stage.as_path())
        .expect("a snapshot of another source");
    let reason: String = proved_created_after_the_record(stage.as_path(), &origin)
        .expect_err("the snapshot is of another source");
    assert!(
        reason.contains("was not taken from the source"),
        "the reason names what the snapshot was taken from: {reason}"
    );
    remove(root.as_path());
}

/// A plain directory is not proved,
/// whatever it holds,
/// because it is no snapshot at all.
#[cfg(target_os = "linux")]
#[test]
fn a_plain_directory_is_not_proved() {
    let Some((root, source)) = source_and_a_written_journal("origin-plain") else {
        return;
    };
    let origin: SnapshotOrigin =
        origin_of_the_source(source.as_path(), source.join(".git").as_path())
            .expect("the source is a subvolume");
    let plain: PathBuf = root.join("a-person's-directory");
    std::fs::create_dir_all(plain.as_path()).expect("a plain directory");
    std::fs::write(plain.join("notes.txt"), b"a person's only copy").expect("a person's file");
    let reason: String = proved_created_after_the_record(plain.as_path(), &origin)
        .expect_err("a plain directory is no snapshot");
    assert!(
        reason.contains("is not a btrfs subvolume root"),
        "the reason names the shape it found: {reason}"
    );
    remove(root.as_path());
}

/// A source that is no subvolume names no origin,
/// so the record keeps its folder rather than delete it.
#[cfg(target_os = "linux")]
#[test]
fn a_source_that_is_no_subvolume_names_no_origin() {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("origin-no-subvolume");
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(source.join(".git").as_path()).expect("a plain checkout");
    assert_eq!(
        origin_of_the_source(source.as_path(), source.join(".git").as_path()),
        None
    );
    remove(root.as_path());
}
