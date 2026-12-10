//! Controls for the mount's read:
//!  a plain fixture holds no clone's mount,
//!  and the wait's name for its bound is the protocol's own.

use super::{
    MOUNT_WAIT,
    the_mount_at,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;

#[test]
fn a_plain_folder_shows_no_clone_mount() {
    let root: PathBuf = fixture("mount-none");
    assert_eq!(
        the_mount_at(root.as_path(), "tank/clones/topic")
            .expect("a plain folder reads as no mount"),
        None
    );
    remove(root.as_path());
}

#[test]
fn the_bound_is_the_protocol_s_provisional_deadline() {
    assert_eq!(MOUNT_WAIT, crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::mount_request_wait::PROVISIONAL_MOUNT_REQUEST_DEADLINE);
    assert!(
        MOUNT_WAIT.as_millis() > 0,
        "a wait of no time would never see the handler's mount"
    );
}
