//! What:
//!  Host controls of the scan that settles an unfinished ZFS add:
//!  the recovery line names the ending that happened,
//!  a path inside a slot resolves to that slot's real repository,
//!  and a command with no unfinished record changes nothing.
//! Why:
//!  The real clone,
//!  mount and pool are the guest arms' subject;
//!  these controls prove the words a person reads and the path discovery without opening a pool.

use super::super::unfinished_add_recovery_slots::{
    Meeting,
    meetings_for,
    slot_inside,
};
use super::{
    RecoveryEnd,
    recover_unfinished_adds_before_a_command,
    settle_one,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The one line each ending prints names the slot and which ending it was.
#[test]
fn each_ending_says_which_and_names_the_slot() {
    let finished: String = RecoveryEnd::FinishedTheExchange.line("topic");
    assert!(finished.contains("finished the exchange"), "{finished}");
    assert!(finished.contains("`topic`"), "{finished}");
    let rolled: String = RecoveryEnd::RolledBack.line("topic");
    assert!(rolled.contains("rolled back"), "{rolled}");
    assert!(rolled.contains("`topic`"), "{rolled}");
    assert!(rolled.contains("no worktree stands there"), "{rolled}");
}

/// A path inside a managed slot resolves to the checkout whose worktrees folder holds it.
#[test]
fn a_path_inside_a_slot_names_the_real_repository() {
    let root: PathBuf = fixture("unfinished-add-recovery-slot");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.join("subdir").as_path()).expect("the slot folder");
    std::fs::create_dir_all(root.join(".git").as_path()).expect("the repository folder");
    let found: Option<(PathBuf, PathBuf)> = slot_inside(slot.join("subdir").as_path());
    let (found_root, found_slot): (PathBuf, PathBuf) =
        found.expect("a path inside the slot names its checkout");
    assert_eq!(found_root, root);
    assert_eq!(found_slot, slot);
    remove(root.as_path());
    assert!(
        slot_inside(Path::new("/")).is_none(),
        "the filesystem root is in no slot"
    );
}

/// A completed add between the scan and the claim leaves its filled record alone.
#[test]
fn a_completed_add_between_scan_and_claim_is_left_alone() {
    let root: PathBuf = fixture("unfinished-add-recovery-completed");
    let common: PathBuf = common_directory_in(root.as_path());
    let slot_name: &str = "topic";
    let slot: PathBuf = root.join(".claude").join("worktrees").join(slot_name);
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    let registration: PathBuf = common.join("worktrees").join(slot_name);
    let pointer: Vec<u8> = b"gitdir: /fixture/.git/worktrees/topic\n".to_vec();
    let old: BindingRecord = record_naming(
        Phase::Mounted,
        slot.as_path(),
        registration.as_path(),
        Some(pointer.clone()),
    );
    publish_under(common.as_path(), &old, slot_name);
    let scanned: Vec<(PathBuf, String, BindingRecord)> =
        meetings_for(std::slice::from_ref(&common), &mut |_slot, _record| {})
            .expect("the scan reads the mounted record");
    assert_eq!(scanned.len(), 1, "the scan meets the unfinished add");
    let meeting: Meeting<'_> = Meeting {
        common_dir: common.as_path(),
        slot: slot_name,
        record: &old,
    };
    let finished: BindingRecord = record_naming(
        Phase::Filled,
        slot.as_path(),
        registration.as_path(),
        Some(pointer),
    );
    publish_under(common.as_path(), &finished, slot_name);
    let line: Option<String> = settle_one(
        &meeting,
        None,
        None,
        None,
        Path::new("/nonexistent-real-git"),
        &[],
    )
    .expect("the completed add is not settled again");
    assert!(
        line.is_none(),
        "no ending line is printed for a completed add"
    );
    let after: BindingRecord = read_binding(home_folder(common.as_path()).as_path(), slot_name)
        .expect("the finished record reads");
    assert_eq!(
        after.phase,
        Phase::Filled,
        "the finished record still names the filled worktree"
    );
    remove(root.as_path());
}

/// A command inside a copied slot refuses when its binding is missing or unreadable.
#[test]
fn a_command_inside_a_copied_slot_without_a_readable_record_is_refused() {
    let root: PathBuf = fixture("unfinished-add-recovery-copied");
    let common: PathBuf = root.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the repository folder");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.join(".git").as_path()).expect("the copied administration");
    let real_git: &Path = Path::new("/nonexistent-real-git");
    let missing: String = recover_unfinished_adds_before_a_command(
        real_git,
        &[],
        Some(slot.as_path()),
        &[],
        None,
        None,
    )
    .expect_err("a missing binding cannot settle a copied slot");
    assert!(missing.contains("copied Git administration"), "{missing}");
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let binding: PathBuf = home.join(binding_name("topic"));
    std::fs::write(binding.as_path(), b"not a binding\n").expect("a damaged binding");
    std::fs::set_permissions(binding.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("the record mode");
    let unreadable: String = recover_unfinished_adds_before_a_command(
        real_git,
        &[],
        Some(slot.as_path()),
        &[],
        None,
        None,
    )
    .expect_err("an unreadable binding cannot settle a copied slot");
    assert!(
        unreadable.contains("copied Git administration"),
        "{unreadable}"
    );
    remove(root.as_path());
}
