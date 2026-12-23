//! Controls for preparing the comparison folder:
//!  an empty or partial pointer left by a killed old write is completed,
//!  and a foreign entry beside the pointer refuses the mount and stays untouched.

use super::{
    prepare_the_recovery_slot,
    the_recovery_pointer,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::staging_beside;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// One fixture repository and the record naming its recovery slot.
struct RecoverySlotFixture {
    root: PathBuf,
    slot_path: PathBuf,
    temp_path: PathBuf,
    temp_slot: String,
    record: BindingRecord,
}

/// Build one empty fixture with a record whose repository is the fixture's Git directory.
fn a_recovery_slot_fixture(name: &str) -> RecoverySlotFixture {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join(".git");
    let worktrees_parent: PathBuf = root.join(".claude").join("worktrees");
    let slot_path: PathBuf = worktrees_parent.join("topic");
    let registration: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(common.as_path()).expect("common folder");
    std::fs::create_dir_all(slot_path.as_path()).expect("slot folder");
    let mut record: BindingRecord = record_naming(
        Phase::Cloned,
        slot_path.as_path(),
        registration.as_path(),
        None,
    );
    record.repository = common.as_os_str().as_encoded_bytes().to_vec();
    let temp_slot: String =
        super::super::add_proof_compare_clone_record::recovery_slot("topic");
    let temp_path: PathBuf = worktrees_parent.join(temp_slot.as_str());
    return RecoverySlotFixture {
        root,
        slot_path,
        temp_path,
        temp_slot,
        record,
    };
}

/// The pointer bytes this fixture's recovery slot expects.
fn expected_pointer(fixture: &RecoverySlotFixture) -> Vec<u8> {
    return the_recovery_pointer(fixture.root.as_path(), fixture.temp_slot.as_str()).into_bytes();
}

/// A pointer file left empty by a kill of the old plain write is completed.
#[test]
fn an_empty_pointer_left_by_a_kill_is_completed() {
    let fixture: RecoverySlotFixture = a_recovery_slot_fixture("recovery-slot-empty-pointer");
    std::fs::create_dir_all(fixture.temp_path.as_path()).expect("recovery slot folder");
    let pointer_path: PathBuf = fixture.temp_path.join(".git");
    std::fs::write(pointer_path.as_path(), b"").expect("empty pointer");
    let (temp_path, _identity) = prepare_the_recovery_slot(
        &fixture.record,
        fixture.slot_path.as_path(),
        fixture.temp_slot.as_str(),
    )
    .expect("an empty pointer is a leftover and gets the whole pointer");
    assert_eq!(temp_path, fixture.temp_path);
    assert_eq!(
        std::fs::read(pointer_path.as_path()).expect("pointer reads"),
        expected_pointer(&fixture),
        "the complete pointer stands"
    );
    remove(fixture.root.as_path());
}

/// A pointer file cut partway by a kill of the old plain write is completed.
#[test]
fn a_partial_pointer_left_by_a_kill_is_completed() {
    let fixture: RecoverySlotFixture = a_recovery_slot_fixture("recovery-slot-partial-pointer");
    std::fs::create_dir_all(fixture.temp_path.as_path()).expect("recovery slot folder");
    let pointer_path: PathBuf = fixture.temp_path.join(".git");
    let expected: Vec<u8> = expected_pointer(&fixture);
    let cut: &[u8] = &expected[..expected.len() / 2];
    std::fs::write(pointer_path.as_path(), cut).expect("partial pointer");
    prepare_the_recovery_slot(
        &fixture.record,
        fixture.slot_path.as_path(),
        fixture.temp_slot.as_str(),
    )
    .expect("a partial pointer is a leftover and gets the whole pointer");
    assert_eq!(
        std::fs::read(pointer_path.as_path()).expect("pointer reads"),
        expected,
        "the complete pointer stands"
    );
    remove(fixture.root.as_path());
}

/// A staging file a killed pointer write left is removed and the pointer is completed.
#[test]
fn an_abandoned_pointer_staging_file_is_removed() {
    let fixture: RecoverySlotFixture =
        a_recovery_slot_fixture("recovery-slot-abandoned-staging");
    std::fs::create_dir_all(fixture.temp_path.as_path()).expect("recovery slot folder");
    let pointer_path: PathBuf = fixture.temp_path.join(".git");
    let expected: Vec<u8> = expected_pointer(&fixture);
    let staged: tempfile::NamedTempFile =
        staging_beside(pointer_path.as_path()).expect("the staging file is made");
    let (staging_file, staging_path): (std::fs::File, PathBuf) =
        staged.keep().expect("the staging file stays as a kill would leave it");
    std::fs::write(
        staging_path.as_path(),
        &expected[..expected.len() / 2],
    )
    .expect("the staging file is partway written");
    drop(staging_file);
    prepare_the_recovery_slot(
        &fixture.record,
        fixture.slot_path.as_path(),
        fixture.temp_slot.as_str(),
    )
    .expect("the abandoned staging file is cleared and the pointer is completed");
    assert!(
        !staging_path.exists(),
        "the abandoned staging file is removed"
    );
    assert_eq!(
        std::fs::read(pointer_path.as_path()).expect("pointer reads"),
        expected,
        "the complete pointer stands"
    );
    remove(fixture.root.as_path());
}

/// A staging-looking file holding anything but a pointer write is a person's entry,
/// so it refuses the mount and stays as it was.
#[test]
fn a_staging_looking_entry_that_is_not_a_pointer_write_is_refused_and_kept() {
    let fixture: RecoverySlotFixture =
        a_recovery_slot_fixture("recovery-slot-staging-looking-person-file");
    std::fs::create_dir_all(fixture.temp_path.as_path()).expect("recovery slot folder");
    let pointer_path: PathBuf = fixture.temp_path.join(".git");
    let staged: tempfile::NamedTempFile =
        staging_beside(pointer_path.as_path()).expect("the staging-looking file is made");
    let (staging_file, staging_path): (std::fs::File, PathBuf) = staged
        .keep()
        .expect("the staging-looking file stays as a person left it");
    drop(staging_file);
    std::fs::write(staging_path.as_path(), b"a person's draft\n")
        .expect("the person's bytes stand in the staging-looking file");
    let refused = prepare_the_recovery_slot(
        &fixture.record,
        fixture.slot_path.as_path(),
        fixture.temp_slot.as_str(),
    )
    .expect_err("a staging-looking file that is no pointer write refuses the mount");
    assert!(refused.contains("Ways forward"), "{refused}");
    assert_eq!(
        std::fs::read(staging_path.as_path()).expect("the person's entry stays"),
        b"a person's draft\n"
    );
    remove(fixture.root.as_path());
}

/// A person's entry beside the pointer refuses the mount and stays as it was.
#[test]
fn a_foreign_entry_beside_the_pointer_is_refused_and_kept() {
    let fixture: RecoverySlotFixture = a_recovery_slot_fixture("recovery-slot-foreign-entry");
    std::fs::create_dir_all(fixture.temp_path.as_path()).expect("recovery slot folder");
    let pointer_path: PathBuf = fixture.temp_path.join(".git");
    std::fs::write(pointer_path.as_path(), expected_pointer(&fixture))
        .expect("the pointer");
    let person: PathBuf = fixture.temp_path.join("person.txt");
    std::fs::write(person.as_path(), b"keep this\n").expect("the person's entry");
    let refused = prepare_the_recovery_slot(
        &fixture.record,
        fixture.slot_path.as_path(),
        fixture.temp_slot.as_str(),
    )
    .expect_err("a foreign entry refuses the mount");
    assert!(
        refused.contains(fixture.temp_path.display().to_string().as_str()),
        "{refused}"
    );
    assert!(refused.contains("person.txt"), "{refused}");
    assert!(refused.contains("Ways forward"), "{refused}");
    assert_eq!(
        std::fs::read(person.as_path()).expect("the person's entry stays"),
        b"keep this\n"
    );
    assert_eq!(
        std::fs::read(pointer_path.as_path()).expect("the pointer stays"),
        expected_pointer(&fixture)
    );
    remove(fixture.root.as_path());
}

/// A recovery folder that is gone and has no parent is still checked before use.
#[test]
fn a_slot_path_without_a_parent_is_refused() {
    let fixture: RecoverySlotFixture = a_recovery_slot_fixture("recovery-slot-no-parent");
    let refused = prepare_the_recovery_slot(
        &fixture.record,
        Path::new("/"),
        fixture.temp_slot.as_str(),
    )
    .expect_err("a root slot path has no parent folder");
    assert!(refused.contains("no parent folder"), "{refused}");
    remove(fixture.root.as_path());
}
