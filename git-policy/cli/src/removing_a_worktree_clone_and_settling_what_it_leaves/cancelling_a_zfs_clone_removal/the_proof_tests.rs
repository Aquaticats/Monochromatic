//! What:
//!  Controls for the proof:
//!  the slot's pointer,
//!  its binding record,
//!  the plan,
//!  the clone's own request,
//!  and the at-least-one-removal-record rule,
//!  each with the refusal it owes.
//! Why:
//!  The command may not reverse a removal it cannot prove,
//!  and a person who typed another slot's name must not be told a removal was reversed
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  its "The proof" section).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(() => proveTheSlotIsARemovals(input)).toThrow(/is not a slot name/);
//! ```

use super::prove_the_slot_is_a_removals;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_refusal::{CancelRefusal, THE_OPERATION_FAILED};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_stand_ins::{
    AT_ITS_SLOT,
    NeverRead,
    a_pool_carrying,
    a_repository_with_its_pointer,
    an_intent_property,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_proof::the_proof_inputs::{
    TheRecordsProof,
    WORKTREES_FOLDER,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    ORIGIN_SNAPSHOT,
    RemovalFixture,
    SLOT,
    ScriptedPool,
    guid,
    the_stats,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use std::path::{
    Path,
    PathBuf,
};

/// One records proof over the fixture.
fn a_proof<'a>(
    repository: &'a RemovalFixture,
    home: &'a Path,
    checkout: &'a Path,
    pool: &'a ScriptedPool,
    slot: &'a str,
) -> TheRecordsProof<'a> {
    return TheRecordsProof {
        checkout,
        common_dir: repository.common_dir.as_path(),
        home,
        slot,
        reads: pool,
        absence: &NeverRead,
        mounts: &AT_ITS_SLOT,
    };
}

#[test]
fn a_slot_name_the_rule_refuses_is_the_slots_first_refusal() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-bad-name");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let home: PathBuf = fixture("proof-home-bad-name");
    match prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        "two words",
    ))
    .expect_err("a name that is no slot name")
    {
        CancelRefusal::NotBeingRemoved {
            ..
        } => {}
        other => panic!("a name that is no slot name refuses as no removal, not {other:?}"),
    }
}

#[test]
fn a_link_to_the_original_slot_cannot_prove_the_slot_is_still_there() {
    let (repository, checkout) = a_repository_with_its_pointer("proof-slot-is-a-link");
    let pool = a_pool_carrying(&repository, MountOperation::Unmount);
    let home = fixture("proof-home-slot-is-a-link");
    let input = a_proof(&repository, &home, &checkout, &pool, SLOT);
    super::the_proof_reads::read_the_records(&input).expect("the original slot and records agree");
    let moved = repository
        .slot_path
        .with_file_name("folder-with-the-original-pointer");
    std::fs::rename(&repository.slot_path, &moved).expect("move the slot aside");
    std::os::unix::fs::symlink(&moved, &repository.slot_path).expect("a link to the intact slot");
    match super::the_proof_reads::read_the_records(&input) {
        Err(CancelRefusal::ThePointerIsNotOneGitdirLine {
            slot,
            said,
        }) => {
            assert_eq!(slot, SLOT);
            assert!(
                said.contains(repository.slot_path.to_string_lossy().as_ref()),
                "{said}"
            );
        }
        _ => panic!("the proof must refuse a link even though the pointer matches"),
    }
    assert!(moved.join(".git").is_file());
    assert!(repository.slot_path.is_symlink());
}

#[test]
fn a_slot_folder_with_no_pointer_is_a_damaged_pointer() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-no-pointer");
    std::fs::remove_file(repository.slot_path.join(".git").as_path()).expect("the pointer leaves");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let home: PathBuf = fixture("proof-home-no-pointer");
    match prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        SLOT,
    ))
    .expect_err("a missing pointer refuses")
    {
        CancelRefusal::ThePointerIsNotOneGitdirLine {
            slot,
            ..
        } => assert_eq!(slot, SLOT),
        other => panic!("a missing pointer refuses as a damaged one, not {other:?}"),
    }
}

#[test]
fn a_pointer_to_another_checkout_is_the_callers_mistake() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-other-checkout");
    std::fs::write(
        repository.slot_path.join(".git").as_path(),
        "gitdir: /elsewhere/.git/worktrees/fix-flaky-test\n",
    )
    .expect("the other pointer");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let home: PathBuf = fixture("proof-home-other");
    let refusal: CancelRefusal = prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        SLOT,
    ))
    .expect_err("another checkout refuses");
    assert!(
        matches!(refusal, CancelRefusal::ASlotOfAnotherRepository { .. }),
        "{refusal:?}"
    );
    assert_eq!(refusal.exit_code(), 2);
}

#[test]
fn a_pointer_with_two_lines_is_no_pointer() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-two-lines");
    let registration: PathBuf = checkout.join(".git").join("worktrees").join(SLOT);
    std::fs::write(
        repository.slot_path.join(".git").as_path(),
        format!(
            "gitdir: {}\ngitdir: {}\n",
            registration.display(),
            registration.display()
        ),
    )
    .expect("the two-line pointer");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let home: PathBuf = fixture("proof-home-two-lines");
    match prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        SLOT,
    ))
    .expect_err("a two-line pointer refuses")
    {
        CancelRefusal::ThePointerIsNotOneGitdirLine {
            ..
        } => {}
        other => panic!("a two-line pointer refuses as a damaged one, not {other:?}"),
    }
}

#[test]
fn an_owed_removal_cannot_be_cancelled() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-owed");
    let plan: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_fixtures::a_plan_for(
            &repository,
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord::Owed,
        );
    let plan_path: PathBuf = crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_stand_ins::a_plan_that_stands(
        repository.common_dir.as_path(),
        &plan,
    );
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let home: PathBuf = fixture("proof-home-owed");
    let refusal: CancelRefusal = prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        SLOT,
    ))
    .expect_err("an owed removal is not cancelled");
    match &refusal {
        CancelRefusal::AnOwedRemovalCannotBeCancelled {
            slot,
            clone,
            path,
        } => {
            assert_eq!(slot, SLOT);
            assert_eq!(clone, "tank/wt/fix-flaky-test");
            assert_eq!(path, &plan_path);
        }
        other => panic!("an owed removal names its own refusal, not {other:?}"),
    }
    let said: String = refusal.message();
    assert!(said.contains("cannot be cancelled"), "{said}");
    assert!(
        said.contains(plan_path.to_string_lossy().as_ref()),
        "{said}"
    );
}

#[test]
fn an_owed_removal_whose_slot_folder_is_gone_cannot_be_cancelled() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-owed-gone");
    let plan: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_fixtures::a_plan_for(
            &repository,
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord::Owed,
        );
    let plan_path: PathBuf = crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_stand_ins::a_plan_that_stands(
        repository.common_dir.as_path(),
        &plan,
    );
    std::fs::remove_dir_all(repository.slot_path.as_path()).expect("the slot folder is gone");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let home: PathBuf = fixture("proof-home-owed-gone");
    let refusal: CancelRefusal = prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        SLOT,
    ))
    .expect_err("an owed removal with no slot folder is not cancelled");
    match &refusal {
        CancelRefusal::AnOwedRemovalCannotBeCancelled {
            slot,
            clone,
            path,
        } => {
            assert_eq!(slot, SLOT);
            assert_eq!(clone, "tank/wt/fix-flaky-test");
            assert_eq!(path, &plan_path);
        }
        other => panic!("an owed removal names its own refusal, not {other:?}"),
    }
    assert!(refusal.message().contains("cannot be cancelled"));
}

#[test]
fn a_requested_removal_proves_its_records_and_names_the_clone() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-healthy");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let home: PathBuf = fixture("proof-home-healthy");
    let claimed: DatasetGuid = prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        SLOT,
    ))
    .expect("a requested removal proves its records");
    assert_eq!(
        claimed,
        guid(crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::CLONE_GUID)
    );
    assert_eq!(
        repository.the_plan_folder_holds(),
        0,
        "the records' proof writes no plan"
    );
    assert_eq!(
        checkout.join(WORKTREES_FOLDER).join(SLOT),
        repository.slot_path,
        "the slot the proof reads is the fixture's own"
    );
}

#[test]
fn an_unreadable_staging_lookup_cannot_rule_out_a_removal() {
    let (repository, checkout) = a_repository_with_its_pointer("proof-blocked-cache");
    let home = fixture("proof-home-blocked-cache");
    let cache = home.join(".cache");
    let marker = b"leave the account file intact";
    std::fs::write(&cache, marker).expect("an account file in the way");
    let pending_mount = a_pool_carrying(&repository, MountOperation::Mount);
    let proof = a_proof(&repository, &home, &checkout, &pending_mount, SLOT);
    let refusal =
        prove_the_slot_is_a_removals(&proof).expect_err("the staging record could still be there");
    let said = refusal.message();
    assert_eq!(refusal.exit_code(), THE_OPERATION_FAILED, "{said}");
    assert!(said.contains(cache.to_string_lossy().as_ref()), "{said}");
    assert!(said.contains(SLOT), "{said}");
    assert!(!said.contains("no staged-folder record"), "{said}");
    let pending_unmount = a_pool_carrying(&repository, MountOperation::Unmount);
    let unmount_proof = a_proof(&repository, &home, &checkout, &pending_unmount, SLOT);
    prove_the_slot_is_a_removals(&unmount_proof).expect("the unmount proves a removal on its own");
    assert_eq!(
        std::fs::read(&cache).expect("the account file stays"),
        marker
    );
}

#[test]
fn a_pending_add_whose_clone_asks_for_a_mount_is_not_being_removed() {
    let (mut repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-pending-add");
    for line in &mut repository.binding_lines {
        if line == "phase=filled" {
            *line = String::from("phase=cloned");
        }
    }
    repository.write_the_binding();
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Mount);
    let home: PathBuf = fixture("proof-home-pending");
    match prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        SLOT,
    ))
    .expect_err("a pending add is not a removal")
    {
        CancelRefusal::NotBeingRemoved {
            found,
            ..
        } => assert!(
            found.contains("`mount`"),
            "the refusal names the operation it found: {found}"
        ),
        other => panic!("a pending add refuses as no removal, not {other:?}"),
    }
}

#[test]
fn a_filled_clone_whose_property_already_asks_for_the_mount_goes_on_as_a_cancellation() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-second-cancel");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Mount);
    let home: PathBuf = fixture("proof-home-second-cancel");
    prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        SLOT,
    ))
    .expect("a mount request on a filled clone is an unfinished cancellation");
}

#[test]
fn a_filled_clones_own_add_mount_request_is_not_being_removed() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("proof-untouched-add");
    let binding_nonce: RequestNonce =
        RequestNonce::parse("00112233445566778899aabbccddeeff").expect("the binding's nonce");
    let add_intent: MountIntent = MountIntent {
        operation: MountOperation::Mount,
        nonce: binding_nonce,
    };
    let pool: ScriptedPool = repository.healthy_pool().with(
        CLONE,
        DatasetIdentity {
            stats: the_stats(CLONE_GUID, false, CLONE_CREATETXG, 0, ORIGIN_SNAPSHOT),
            properties: an_intent_property(&add_intent),
        },
    );
    let home: PathBuf = fixture("proof-home-untouched-add");
    match prove_the_slot_is_a_removals(&a_proof(
        &repository,
        home.as_path(),
        checkout.as_path(),
        &pool,
        SLOT,
    ))
    .expect_err("a mount request under the add's own nonce is no removal")
    {
        CancelRefusal::NotBeingRemoved {
            found,
            ..
        } => assert!(
            found.contains("`mount`"),
            "the refusal names the operation it found: {found}"
        ),
        other => panic!("an untouched filled clone refuses as no removal, not {other:?}"),
    }
}
