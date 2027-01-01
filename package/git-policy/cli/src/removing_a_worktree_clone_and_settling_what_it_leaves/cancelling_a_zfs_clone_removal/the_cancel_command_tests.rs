//! What:
//!  Controls for the whole command over one throwaway repository:
//!  a reversal that reports the destroyed set,
//!  the already-cancelled state that writes no request,
//!  a caller's mistake that takes no claim,
//!  a live removal that takes none either,
//!  and the head-gone state.
//! Why:
//!  The command acts only on what it proves,
//!  and each of these arms leaves a different record or none
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  its "The proof" and "What it refuses" sections).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = cancelTheRemoval(input); expect(outcome.report().destroyed).toHaveLength(1);
//! ```

use super::{
    TheCancelCommand,
    TheCancellation,
    cancel_the_removal,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
    plans_folder,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::{
    MountAnswer,
    TheMountRequest,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    ORIGIN_SNAPSHOT,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::CancelRequest;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_refusal::CancelRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_stand_ins::{
    NeverRead,
    RecordingMountRequest,
    RewritingClaim,
    ScriptedClaim,
    ScriptedStaged,
    TheOrder,
    TwoClones,
    a_nonce,
    a_pool_carrying,
    a_repository_with_its_pointer,
    an_intent_property,
    an_order,
    an_whole_answer,
    steps,
    the_binding_naming_another_clone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_removal_claim::TheRemovalClaim;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_slot_mount::TheSlotMount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_staged_state::StagedSettlement;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    PlanAttempt,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::SnapshotOutcome;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    RemovalFixture,
    SLOT,
    ScriptedPool,
    guid,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::CloneMount;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasetInstance;
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use std::cell::{
    Cell,
    RefCell,
};
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// What:
///  A mount table the control writes.
/// Why:
///  No control on a person's machine may read that machine's mounts.
struct ATable {
    rows: Vec<MountedDatasetInstance>,
    at_the_slot: bool,
}

impl TheSlotMount for ATable {
    fn where_the_clone_stands(
        &self,
        clone_dataset: &str,
        slot_path: &Path,
    ) -> CloneMount {
        let _ = (clone_dataset, slot_path);
        if self.at_the_slot {
            return CloneMount::AtItsSlot;
        }
        if self.rows.is_empty() {
            return CloneMount::Nowhere;
        }
        return CloneMount::Elsewhere {
            described: self.rows[0].described(),
        };
    }
}

/// What:
/// A mount table that says the clone is nowhere on the first read and at its slot after.
/// Why:
/// The reversal reads the table once before the request and once after the answer.
struct ATableThatMounts {
    reads: RefCell<usize>,
}

impl TheSlotMount for ATableThatMounts {
    fn where_the_clone_stands(
        &self,
        clone_dataset: &str,
        slot_path: &Path,
    ) -> CloneMount {
        let _ = (clone_dataset, slot_path);
        let mut reads = self.reads.borrow_mut();
        *reads += 1;
        if *reads == 1 {
            return CloneMount::Nowhere;
        }
        return CloneMount::AtItsSlot;
    }
}

/// The table of a clone mounted at its slot.
fn at_its_slot() -> ATable {
    return ATable {
        rows: Vec::new(),
        at_the_slot: true,
    };
}

/// The table of a clone mounted nowhere,
/// which is where a removal leaves it before the answer.
fn nowhere() -> ATable {
    return ATable {
        rows: Vec::new(),
        at_the_slot: false,
    };
}

/// The plan a removal leaves behind with one snapshot destroyed.
fn a_plan_with_a_destroyed_snapshot(repository: &RemovalFixture) -> DestructionPlan {
    let mut plan: DestructionPlan = DestructionPlan::first_write(
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fixtures::sample_facts(),
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fixtures::sample_snapshots().as_slice(),
    );
    plan.facts.clone_guid = guid(CLONE_GUID);
    plan.facts.clone_dataset = String::from(CLONE);
    let snapshot = plan.named_snapshots()[0].clone();
    plan.record_line(PlanAttempt {
        snapshot,
        attempt: 1,
        outcome: SnapshotOutcome::Destroyed,
        errno: None,
    })
    .expect("the destroyed line");
    let folder: PathBuf = plans_folder(repository.common_dir.as_path());
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(folder.as_path())
        .expect("the plan folder");
    std::fs::write(
        folder.join(plan.facts.clone_guid.file_name()),
        plan.encode().expect("the plan encodes"),
    )
    .expect("the plan file");
    return plan;
}

/// One run of the command over one repository.
#[allow(clippy::too_many_arguments)]
fn a_run<'a>(
    repository: &'a RemovalFixture,
    checkout: &'a Path,
    home: &'a Path,
    pool: &'a dyn RemovalPoolReads,
    table: &'a dyn TheSlotMount,
    absence: &'a dyn DatasetReader,
    request: &'a dyn TheMountRequest,
    staged: &'a ScriptedStaged,
    claim: &'a dyn TheRemovalClaim,
    slot: &'a CancelRequest,
) -> TheCancelCommand<'a> {
    return TheCancelCommand {
        checkout,
        common_dir: repository.common_dir.as_path(),
        home,
        request: slot,
        reads: pool,
        absence,
        mounts: table,
        claim,
        mount_request: request,
        staged,
    };
}

#[test]
fn a_reversal_reports_the_destroyed_set_and_the_mount_it_observed() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-reversed");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let plan: DestructionPlan = a_plan_with_a_destroyed_snapshot(&repository);
    let home: PathBuf = fixture("cancel-command-home");
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Ok(an_whole_answer(repository.slot_path.as_path(), 11)),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: None,
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATable = at_its_slot();
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    let outcome: TheCancellation =
        cancel_the_removal(&input).expect("the command reverses the removal");
    let report = outcome.report();
    assert_eq!(report.exit_code(), 0);
    assert!(!report.already_cancelled);
    assert_eq!(
        report.destroyed,
        vec![plan.named_snapshots()[0].name.clone()]
    );
    assert_eq!(report.mount_id, Some(11));
    assert_eq!(report.guid, guid(CLONE_GUID).file_name());
    let text: String = report.lines().join("\n");
    assert!(
        text.contains("cancelled the removal of `fix-flaky-test`"),
        "{text}"
    );
    assert!(
        text.contains(plan.named_snapshots()[0].name.as_str()),
        "{text}"
    );
    assert!(text.contains("do not come back"), "{text}");
    assert!(text.contains("mounted at its slot"), "{text}");
    assert!(
        text.contains("git monochromatic-git-policy-cli doctor"),
        "{text}"
    );
    assert!(text.contains("zfs: removal-plan:"), "{text}");
    assert!(!text.contains("does not print them yet"), "{text}");
    let taken: Vec<String> = steps(&order);
    assert_eq!(
        taken.first().map(|step| return step.clone()),
        Some(format!("claim:{SLOT}")),
        "the claim is taken by the slot the binding is filed under: {taken:?}"
    );
    assert!(
        taken
            .iter()
            .any(|step| return step.starts_with("request:mount:")),
        "{taken:?}"
    );
    assert!(taken.contains(&String::from("staged")), "{taken:?}");
}

#[test]
fn a_removal_already_cancelled_writes_no_request_and_still_removes_a_plan_that_witnessed_nothing() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-already");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Mount);
    let mut plan: DestructionPlan = DestructionPlan::first_write(
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fixtures::sample_facts(),
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fixtures::sample_snapshots().as_slice(),
    );
    plan.facts.clone_guid = guid(CLONE_GUID);
    plan.facts.clone_dataset = String::from(CLONE);
    let folder: PathBuf = plans_folder(repository.common_dir.as_path());
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(folder.as_path())
        .expect("the plan folder");
    let plan_path: PathBuf = folder.join(plan.facts.clone_guid.file_name());
    std::fs::write(
        plan_path.as_path(),
        plan.encode().expect("the plan encodes"),
    )
    .expect("the plan file");
    let home: PathBuf = fixture("cancel-command-home-already");
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Ok(an_whole_answer(repository.slot_path.as_path(), 11)),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: None,
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATable = at_its_slot();
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    let outcome: TheCancellation =
        cancel_the_removal(&input).expect("the command reports the state");
    let report = outcome.report();
    assert!(report.already_cancelled);
    assert_eq!(report.nonce, None);
    assert!(report.destroyed.is_empty());
    assert!(
        !plan_path.exists(),
        "the plan that witnessed nothing leaves"
    );
    let text: String = report.lines().join("\n");
    assert!(text.contains("was already cancelled"), "{text}");
    assert!(text.contains("No new request was written"), "{text}");
    assert!(
        !steps(&order)
            .iter()
            .any(|step| return step.starts_with("request:")),
        "no request is written: {:?}",
        steps(&order)
    );
}

#[test]
fn a_slot_that_is_not_being_removed_is_the_callers_mistake_and_takes_no_claim() {
    let (mut repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-not-a-removal");
    for line in &mut repository.binding_lines {
        if line == "phase=filled" {
            *line = String::from("phase=cloned");
        }
    }
    repository.write_the_binding();
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Mount);
    let home: PathBuf = fixture("cancel-command-home-idle");
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Ok(an_whole_answer(repository.slot_path.as_path(), 11)),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: None,
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATable = nowhere();
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    match cancel_the_removal(&input).expect_err("a slot with no removal record refuses") {
        CancelRefusal::NotBeingRemoved {
            slot: named,
            ..
        } => assert_eq!(named, SLOT),
        other => panic!("a slot that is not being removed refuses as one, not {other:?}"),
    }
    assert!(
        steps(&order).is_empty(),
        "no claim is taken for a caller's mistake: {:?}",
        steps(&order)
    );
}

#[test]
fn a_live_removal_refuses_and_writes_no_request() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-live");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let _plan: DestructionPlan = a_plan_with_a_destroyed_snapshot(&repository);
    let home: PathBuf = fixture("cancel-command-home-live");
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Ok(an_whole_answer(repository.slot_path.as_path(), 11)),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: Some(CancelRefusal::ALiveRemoval {
            owner: String::from("pid 4242"),
        }),
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATable = nowhere();
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    assert!(matches!(
        cancel_the_removal(&input),
        Err(CancelRefusal::ALiveRemoval { .. })
    ));
    assert!(
        !steps(&order)
            .iter()
            .any(|step| return step.starts_with("request:")),
        "a live removal leaves the request unwritten: {:?}",
        steps(&order)
    );
}

#[test]
fn a_clone_whose_head_is_gone_refuses_and_mounts_nothing() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-head-gone");
    let mut pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    pool.identities.retain(|(name, _)| return name != CLONE);
    pool.snapshots = Vec::new();
    let _plan: DestructionPlan = a_plan_with_a_destroyed_snapshot(&repository);
    let home: PathBuf = fixture("cancel-command-home-gone");
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Ok(an_whole_answer(repository.slot_path.as_path(), 11)),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: None,
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATable = nowhere();
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &TheCloneWasDestroyed,
        &request,
        &staged,
        &claim,
        &slot,
    );
    match cancel_the_removal(&input).expect_err("a gone head refuses") {
        CancelRefusal::TheCloneDoesNotAnswer {
            ..
        }
        | CancelRefusal::TheHeadIsGone {
            ..
        } => {}
        other => panic!("a clone that does not answer refuses as one, not {other:?}"),
    }
    assert!(
        !steps(&order)
            .iter()
            .any(|step| return step.starts_with("request:")),
        "nothing is mounted for a gone head: {:?}",
        steps(&order)
    );
}

/// What:
///  A pool whose clone name does not answer and whose parent has no children,
///  which is the head-gone state.
/// Why:
///  The head-gone refusal rests on the absence proof's two facts,
///  so the arm's probe answers `ENOENT` for the name and ends the parent's listing at once.
struct TheCloneWasDestroyed;

impl DatasetReader for TheCloneWasDestroyed {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        let _ = dataset;
        return Err(ReadFailure {
            said: String::from("no such dataset"),
            errno: Some(libc::ENOENT),
        });
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Ok(None);
    }
}

/// The GUID the record under the claim names,
/// which is another clone of the same origin at the same slot.
const THE_SECOND_CLONES_GUID: u64 = 9_876_543_210_987_654_321;

/// What:
///  A binding rewritten between the records' proof and the one under the claim refuses with
///  the GUID the claim was taken by and the one the records name now,
///  and acts on nothing.
/// Why:
///  The claim was taken by the GUID the first proof read,
///  so a record naming another clone under that claim is the disagreement the comparison exists for:
///  a second act rewrote the slot's records while the first command's claim stood,
///  and acting on them would reverse a removal the claim does not cover.
///  Plant q04 of the alpha.47 release pass dropped that comparison and every test of
///  `removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::` stayed green,
///  because no control rewrote the binding between the two proofs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = rewritingClaim(binding, anotherCloneGuid);
/// expect(cancelTheRemoval(input)).rejects.toMatchObject({ kind: 'the-records-disagree', first: '12345678901234567890', second: other });
/// ```
#[test]
fn a_binding_rewritten_under_the_claim_refuses_with_the_two_guids() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-guid-under-the-claim");
    let before: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    // The clone a second act left at the same name:
    // another GUID, the same origin and the same own request.
    let after: ScriptedPool = before.copy().with(
        CLONE,
        DatasetIdentity {
            stats: the_stats(
                THE_SECOND_CLONES_GUID,
                false,
                CLONE_CREATETXG,
                0,
                ORIGIN_SNAPSHOT,
            ),
            properties: an_intent_property(&MountIntent {
                operation: MountOperation::Unmount,
                nonce: a_nonce(),
            }),
        },
    );
    let plan: DestructionPlan = a_plan_with_a_destroyed_snapshot(&repository);
    let home: PathBuf = fixture("cancel-command-guid-under-the-claim-home");
    let order = an_order();
    let switched: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Ok(an_whole_answer(repository.slot_path.as_path(), 11)),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: RewritingClaim = RewritingClaim {
        order: order.clone(),
        binding_path: home_folder(repository.common_dir.as_path()).join(binding_name(SLOT)),
        lines: the_binding_naming_another_clone(
            repository.common_dir.as_path(),
            SLOT,
            THE_SECOND_CLONES_GUID,
        ),
        switched: Rc::clone(&switched),
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATable = at_its_slot();
    let pool: TwoClones<'_> = TwoClones {
        before: &before,
        after: &after,
        switched: Rc::clone(&switched),
    };
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    let refusal: CancelRefusal = cancel_the_removal(&input)
        .expect_err("a record rewritten under the claim is a disagreement, not an act");
    match &refusal {
        CancelRefusal::TheRecordsDisagree {
            what,
            first,
            second,
        } => {
            assert!(
                what.contains("rewritten between the records' proof and the one under the claim"),
                "the sentence names what happened: {what}"
            );
            assert_eq!(
                first,
                &guid(CLONE_GUID).file_name(),
                "the first GUID is the one the claim was taken by"
            );
            assert_eq!(
                second,
                &guid(THE_SECOND_CLONES_GUID).file_name(),
                "the second is the one the records name under the claim"
            );
        }
        other => {
            panic!("a rewritten binding refuses as the two GUIDs' disagreement, not {other:?}")
        }
    }
    assert_eq!(
        steps(&order),
        vec![format!("claim:{SLOT}")],
        "nothing follows the claim: no request, no staging settlement"
    );
    assert!(
        plans_folder(repository.common_dir.as_path())
            .join(plan.facts.clone_guid.file_name())
            .exists(),
        "the plan the first proof read stands"
    );
}

/// What:
///  A reversal whose mount came back leaves an unremoved staging folder open,
///  and the command still ends with status zero and says what stayed open.
/// Why:
///  A person reads the mount being back as success,
///  while the kept staging evidence is a record the report must name.
#[test]
fn a_reversal_with_a_kept_staging_folder_exits_zero_and_names_it() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-staged-kept");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let _plan: DestructionPlan = a_plan_with_a_destroyed_snapshot(&repository);
    let home: PathBuf = fixture("cancel-command-staged-kept-home");
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Ok(an_whole_answer(repository.slot_path.as_path(), 11)),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::Retained {
            step: String::from("mount"),
            said: String::from("a row of this process's mount table names the folder"),
        },
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: None,
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATable = at_its_slot();
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    let outcome: TheCancellation = cancel_the_removal(&input)
        .expect("the mount is back and the command reports the open folder");
    let report = outcome.report();
    assert_eq!(report.exit_code(), 0);
    let text: String = report.lines().join("\n");
    assert!(text.contains("Still open:"), "{text}");
    assert!(text.contains("staging folder"), "{text}");
    assert!(text.contains("mounted at its slot"), "{text}");
}

/// What:
///  A reversal whose request time-out happened after the mount had already come back
///  ends with status zero and names the request that still stands and the records not settled.
/// Why:
///  The mount is what the person needed back;
///  the unanswered request and unsettled records are reported rather than made a failure.
#[test]
fn a_reversal_whose_mount_is_back_after_a_deadline_exits_zero_and_names_what_is_open() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-timeout-mounted");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let _plan: DestructionPlan = a_plan_with_a_destroyed_snapshot(&repository);
    let home: PathBuf = fixture("cancel-command-timeout-mounted-home");
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Err(CancelRefusal::NoAnswerAtTheDeadline {
            said: String::from("The mount request still stands on the clone."),
        }),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: None,
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATable = at_its_slot();
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    let outcome: TheCancellation =
        cancel_the_removal(&input).expect("the mount is back so the command succeeds");
    let report = outcome.report();
    assert_eq!(report.exit_code(), 0);
    let text: String = report.lines().join("\n");
    assert!(text.contains("back at its slot"), "{text}");
    assert!(text.contains("Still open:"), "{text}");
    assert!(text.contains("mount request still stands"), "{text}");
    assert!(text.contains("staging folder was not settled"), "{text}");
}

/// What:
///  A reversal whose request timed out while the clone is still nowhere
///  refuses with status one and says what is still open.
/// Why:
///  The mount did not come back,
///  so this is a failure whose sentence must name the standing request and kept records.
#[test]
fn a_reversal_whose_mount_never_came_back_refuses_and_names_what_is_open() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-timeout-unmounted");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Unmount);
    let _plan: DestructionPlan = a_plan_with_a_destroyed_snapshot(&repository);
    let home: PathBuf = fixture("cancel-command-timeout-unmounted-home");
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Err(CancelRefusal::NoAnswerAtTheDeadline {
            said: String::from("The mount request still stands on the clone."),
        }),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: None,
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATable = nowhere();
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    let refusal: CancelRefusal =
        cancel_the_removal(&input).expect_err("the mount did not come back");
    assert_eq!(refusal.exit_code(), 1);
    let text: String = refusal.message();
    assert!(text.contains("mount request still stands"), "{text}");
    assert!(text.contains("every record is kept"), "{text}");
}

#[test]
fn a_second_cancellation_moves_the_entries_aside_and_requests_the_mount_again() {
    let (repository, checkout): (RemovalFixture, PathBuf) =
        a_repository_with_its_pointer("cancel-command-second");
    std::fs::write(repository.slot_path.join("notes.txt").as_path(), b"keep me")
        .expect("a person's file in the bare slot folder");
    let pool: ScriptedPool = a_pool_carrying(&repository, MountOperation::Mount);
    let home: PathBuf = fixture("cancel-command-second-home");
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Ok(an_whole_answer(repository.slot_path.as_path(), 11)),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: None,
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let table: ATableThatMounts = ATableThatMounts {
        reads: RefCell::new(0),
    };
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    let outcome: TheCancellation = cancel_the_removal(&input)
        .expect("the second cancellation goes on where the first stopped");
    let report = outcome.report();
    let kept = report
        .entries_set_aside
        .as_ref()
        .expect("the person's file moved into a kept folder");
    assert_eq!(
        std::fs::read(kept.join("notes.txt").as_path()).expect("the file is kept"),
        b"keep me"
    );
    assert!(!repository.slot_path.join("notes.txt").exists());
    let text: String = report.lines().join("\n");
    assert!(text.contains(kept.to_string_lossy().as_ref()), "{text}");
    assert!(
        steps(&order)
            .iter()
            .any(|step| return step.starts_with("request:mount:")),
        "the clone's mount is requested again: {:?}",
        steps(&order)
    );
}

/// The nonce the controls' fixture binding holds,
/// which is the add's own mount request.
const THE_BINDING_NONCE: &str = "00112233445566778899aabbccddeeff";

/// A mount table that answers nowhere until the request writer mounts the clone.
struct ATableThatMountsWhenAsked {
    mounted: Rc<Cell<bool>>,
}

impl TheSlotMount for ATableThatMountsWhenAsked {
    fn where_the_clone_stands(
        &self,
        _clone_dataset: &str,
        _slot_path: &Path,
    ) -> CloneMount {
        if self.mounted.get() {
            return CloneMount::AtItsSlot;
        }
        return CloneMount::Nowhere;
    }
}

/// A request writer that puts the clone at its slot when it answers the mount request.
struct AMountRequestThatMounts {
    order: TheOrder,
    mounted: Rc<Cell<bool>>,
    answer: MountAnswer,
}

impl TheMountRequest for AMountRequestThatMounts {
    fn request_the_mount(
        &self,
        intent: &MountIntent,
    ) -> Result<MountAnswer, CancelRefusal> {
        self.order.borrow_mut().push(format!(
            "request:{}:{}",
            intent.operation.word(),
            intent.nonce.as_str()
        ));
        self.mounted.set(true);
        return Ok(MountAnswer {
            nonce: intent.nonce.clone(),
            ..self.answer.clone()
        });
    }
}

/// What:
///  One whole command run over a filled clone whose own mount request carries
///  either the add's own nonce or a fresh one,
///  with the clone mounted at its slot or nowhere.
/// Why:
///  The four states are the whole rule the filled clone's own request is judged by,
///  and the table follows the request so the clone stands mounted only after it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = aFilledClonesMountCase('case', ownNonce, mounted);
/// ```
fn a_filled_clones_mount_case(
    name: &str,
    own_nonce: bool,
    mounted: bool,
) -> (
    Result<TheCancellation, CancelRefusal>,
    Vec<String>,
    Option<PathBuf>,
    Option<Vec<u8>>,
    bool,
) {
    let (repository, checkout): (RemovalFixture, PathBuf) = a_repository_with_its_pointer(name);
    std::fs::write(repository.slot_path.join("notes.txt").as_path(), b"keep me")
        .expect("a person's file in the bare slot folder");
    let binding_nonce: RequestNonce =
        RequestNonce::parse(THE_BINDING_NONCE).expect("the binding's nonce");
    let intent_nonce: RequestNonce = match own_nonce {
        true => binding_nonce,
        false => a_nonce(),
    };
    let intent: MountIntent = MountIntent {
        operation: MountOperation::Mount,
        nonce: intent_nonce,
    };
    let pool: ScriptedPool = repository.healthy_pool().with(
        CLONE,
        DatasetIdentity {
            stats: the_stats(CLONE_GUID, false, CLONE_CREATETXG, 0, ORIGIN_SNAPSHOT),
            properties: an_intent_property(&intent),
        },
    );
    let home: PathBuf = fixture(&format!("{name}-home"));
    let order = an_order();
    let mounted_flag: Rc<Cell<bool>> = Rc::new(Cell::new(mounted));
    let table: ATableThatMountsWhenAsked = ATableThatMountsWhenAsked {
        mounted: mounted_flag.clone(),
    };
    let request: AMountRequestThatMounts = AMountRequestThatMounts {
        order: order.clone(),
        mounted: mounted_flag,
        answer: an_whole_answer(repository.slot_path.as_path(), 11),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::NoStagedFolder,
    };
    let claim: ScriptedClaim = ScriptedClaim {
        order: order.clone(),
        refusal: None,
    };
    let slot: CancelRequest = CancelRequest {
        slot: String::from(SLOT),
    };
    let input: TheCancelCommand<'_> = a_run(
        &repository,
        checkout.as_path(),
        home.as_path(),
        &pool,
        &table,
        &NeverRead,
        &request,
        &staged,
        &claim,
        &slot,
    );
    let outcome: Result<TheCancellation, CancelRefusal> = cancel_the_removal(&input);
    let kept: Option<PathBuf> = match &outcome {
        Ok(cancellation) => cancellation.report().entries_set_aside.clone(),
        Err(_) => None,
    };
    let kept_file: Option<Vec<u8>> = kept
        .as_ref()
        .and_then(|folder| return std::fs::read(folder.join("notes.txt").as_path()).ok());
    let stray_stands: bool = repository.slot_path.join("notes.txt").exists();
    return (outcome, steps(&order), kept, kept_file, stray_stands);
}

#[test]
fn a_filled_clones_own_mount_request_at_its_slot_is_not_being_removed() {
    let (outcome, taken, kept, _kept_file, stray_stands): (
        Result<TheCancellation, CancelRefusal>,
        Vec<String>,
        Option<PathBuf>,
        Option<Vec<u8>>,
        bool,
    ) = a_filled_clones_mount_case("filled-own-mounted", true, true);
    let refusal: CancelRefusal =
        outcome.expect_err("a worktree nobody removes is the caller's mistake");
    assert_eq!(refusal.exit_code(), 2);
    let text: String = refusal.message();
    assert!(text.contains("is not being removed"), "{text}");
    assert!(
        !taken.iter().any(|step| return step.starts_with("request:")),
        "no request is written: {taken:?}"
    );
    assert!(kept.is_none(), "nothing is moved aside: {kept:?}");
    assert!(stray_stands, "the person's file stays where it was");
}

#[test]
fn a_filled_clones_own_mount_request_when_unmounted_is_mounted_and_its_entries_moved_aside() {
    let (outcome, taken, kept, kept_file, stray_stands): (
        Result<TheCancellation, CancelRefusal>,
        Vec<String>,
        Option<PathBuf>,
        Option<Vec<u8>>,
        bool,
    ) = a_filled_clones_mount_case("filled-own-unmounted", true, false);
    let cancellation: TheCancellation =
        outcome.expect("an unmounted filled clone under the add's own nonce is mounted back");
    let report = cancellation.report();
    assert_eq!(report.exit_code(), 0);
    assert!(report.never_removed, "the clone never was being removed");
    assert!(
        !report.already_cancelled,
        "nothing was cancelled before this run"
    );
    let folder = kept.expect("the person's file moved into a kept folder");
    assert_eq!(kept_file.expect("the file is kept"), b"keep me");
    assert!(
        !stray_stands,
        "the bare folder's file no longer stands before the clone"
    );
    let text: String = report.lines().join("\n");
    assert!(text.contains("was not being removed"), "{text}");
    assert!(text.contains("mounted its clone"), "{text}");
    assert!(!text.contains("was already cancelled"), "{text}");
    assert!(!text.contains("cancelled the removal of"), "{text}");
    assert!(text.contains(folder.to_string_lossy().as_ref()), "{text}");
    assert!(text.contains("were moved to"), "{text}");
    assert!(
        taken
            .iter()
            .any(|step| return step.starts_with("request:mount:")),
        "the mount is requested: {taken:?}"
    );
}

#[test]
fn a_fresh_mount_request_at_its_slot_is_reported_as_already_cancelled() {
    let (outcome, taken, kept, _kept_file, stray_stands): (
        Result<TheCancellation, CancelRefusal>,
        Vec<String>,
        Option<PathBuf>,
        Option<Vec<u8>>,
        bool,
    ) = a_filled_clones_mount_case("filled-fresh-mounted", false, true);
    let cancellation: TheCancellation =
        outcome.expect("a mount request on a mounted filled clone is reported");
    let report = cancellation.report();
    assert!(
        report.already_cancelled,
        "a fresh mounting nonce is an already-cancelled removal"
    );
    assert!(
        !report.never_removed,
        "a fresh nonce marks a removal's own cancellation"
    );
    let text: String = report.lines().join("\n");
    assert!(text.contains("was already cancelled"), "{text}");
    assert!(
        !taken.iter().any(|step| return step.starts_with("request:")),
        "no request is written: {taken:?}"
    );
    assert!(kept.is_none(), "nothing is moved aside: {kept:?}");
    assert!(stray_stands, "the person's file stays where it was");
}

#[test]
fn a_fresh_mount_request_when_unmounted_moves_the_entries_and_requests_the_mount() {
    let (outcome, taken, kept, kept_file, stray_stands): (
        Result<TheCancellation, CancelRefusal>,
        Vec<String>,
        Option<PathBuf>,
        Option<Vec<u8>>,
        bool,
    ) = a_filled_clones_mount_case("filled-fresh-unmounted", false, false);
    let cancellation: TheCancellation =
        outcome.expect("an unfinished cancellation finishes mounting the clone back");
    let report = cancellation.report();
    assert_eq!(report.exit_code(), 0);
    assert!(
        !report.never_removed,
        "a fresh nonce marks a removal's own cancellation"
    );
    assert!(!report.already_cancelled, "the mount came back in this run");
    let folder = kept.expect("the person's file moved into a kept folder");
    assert_eq!(kept_file.expect("the file is kept"), b"keep me");
    assert!(
        !stray_stands,
        "the bare folder's file no longer stands before the clone"
    );
    let text: String = report.lines().join("\n");
    assert!(text.contains("cancelled the removal of"), "{text}");
    assert!(text.contains(folder.to_string_lossy().as_ref()), "{text}");
    assert!(
        taken
            .iter()
            .any(|step| return step.starts_with("request:mount:")),
        "the mount is requested: {taken:?}"
    );
}
