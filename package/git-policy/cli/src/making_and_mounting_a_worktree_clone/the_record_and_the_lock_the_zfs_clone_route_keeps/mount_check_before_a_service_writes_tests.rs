//! What:
//!  Controls of the rule that keeps a service write out of the bare folder of an unmounted clone.
//! Why:
//!  An ordinary path and a worktree with no filled record stay writable without a mount read;
//!  a filled record whose clone is not mounted at its slot leaves the work pending.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(standingBeforeAServiceWrite(ordinary)).toEqual({ kind: 'writable' });
//! ```

use super::{
    WorktreeWriteStanding,
    pending_line,
    standing_before_a_service_write,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    common_directory_in,
    publish_under,
    record_naming,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// A fixture repository with one slot and one binding record at `phase`.
fn a_slot_at(
    name: &str,
    phase: Phase,
) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let common: PathBuf = common_directory_in(root.as_path());
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    let registration: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(registration.as_path()).expect("the registration folder");
    let record: BindingRecord = record_naming(
        phase,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    publish_under(common.as_path(), &record, "topic");
    return (root, common, slot);
}

/// An ordinary worktree path and a non-filled slot stay writable.
#[test]
fn an_ordinary_path_and_an_unfilled_record_stay_writable() {
    let ordinary_root: PathBuf = fixture("service-write-standing-ordinary");
    let ordinary: PathBuf = ordinary_root.join("src");
    assert_eq!(
        standing_before_a_service_write(ordinary.as_path()),
        WorktreeWriteStanding::Writable
    );
    remove(ordinary_root.as_path());
    let (registered_root, _common, slot) =
        a_slot_at("service-write-standing-registered", Phase::Registered);
    assert_eq!(
        standing_before_a_service_write(slot.as_path()),
        WorktreeWriteStanding::Writable
    );
    remove(registered_root.as_path());
}

/// A filled record whose clone is not mounted at its slot leaves the work pending with one line.
#[test]
fn a_filled_record_whose_clone_is_not_mounted_leaves_the_work_pending() {
    let (root, _common, slot) = a_slot_at("service-write-standing-filled", Phase::Filled);
    let standing: WorktreeWriteStanding = standing_before_a_service_write(slot.as_path());
    let WorktreeWriteStanding::UnmountedClone {
        clone_dataset,
    } = standing
    else {
        panic!("a filled clone with no mount must leave the work pending: {standing:?}");
    };
    let line: String = pending_line(slot.as_path(), clone_dataset.as_str());
    assert!(line.contains("is not mounted"), "{line}");
    assert!(line.contains("left whole and pending"), "{line}");
    assert!(line.contains("goes on once the clone is mounted"), "{line}");
    remove(root.as_path());
}
