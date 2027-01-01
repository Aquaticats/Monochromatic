//! Controls for the compare-clone cleanup's kill points and its plan.

use super::super::add_proof_compare_clone_cleanup_operations::TheCompareCloneCleanup;
use super::{
    CleansUpTheCompareClone,
    CompareCloneSeam,
    NoCompareCloneStop,
    TheCompareCloneCleanupRun,
    TheCompareCloneRun,
    clean_up_the_compare_clone,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_fresh_clone::the_clone_holds_only_the_adds_changes_with_cleanup;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_fresh_clone_cleanup_outcome::clear_the_compare_clone_before_the_kept_tree_shortcut;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_kept_path::{
    KeptPathFact,
    publish_kept_path,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_origin_tree_walk::entry_of_path;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentity;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::the_plan_naming_the_clone;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::staging_claim_path;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::CleanupByFunction;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ClearingDevice,
    EpochProbe,
    LivePool,
    ORIGIN_OWN_NAME,
    ScriptedHead,
    ScriptedHolders,
    ScriptedSettle,
    TheCompletion,
    a_clear_scan,
    a_fixture,
    complete_with_the_compare_clone_cleanup_and_force,
    the_budget,
    the_checks_pool,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE_GUID,
    RemovalFixture,
    SLOT,
    guid,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

/// One compare clone's fixture with its record,
/// slot and fake pool.
struct ACompareCloneFixture {
    root: PathBuf,
    common: PathBuf,
    home: PathBuf,
    worktrees_parent: PathBuf,
    slot: String,
    record: BindingRecord,
    clone: String,
    temp_slot_path: PathBuf,
    guid: DatasetGuid,
}

/// One fake cleanup over a mounted clone that can be destroyed.
struct ATestCleanup {
    mounted: Rc<Cell<bool>>,
    destroyed: Rc<Cell<bool>>,
    snapshot: String,
    guid: DatasetGuid,
}

/// The fake unmount that clears the fake mount when the hook lets it answer.
struct ATestUnmount {
    mounted: Rc<Cell<bool>>,
    guid: DatasetGuid,
}

/// Stop at one seam,
/// or go on.
struct StopAt(CompareCloneSeam);

fn an_empty_fixture(name: &str) -> ACompareCloneFixture {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join(".git");
    let home: PathBuf = root.join("home");
    let worktrees_parent: PathBuf = root.join(".claude").join("worktrees");
    std::fs::create_dir_all(common.as_path()).expect("common");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::create_dir_all(worktrees_parent.as_path()).expect("worktrees");
    let slot: String = String::from("topic");
    let slot_path: PathBuf = worktrees_parent.join(slot.as_str());
    let registration: PathBuf = common.join("worktrees").join(slot.as_str());
    let mut record: BindingRecord = record_naming(
        Phase::Settling,
        slot_path.as_path(),
        registration.as_path(),
        None,
    );
    record.repository = common.as_os_str().as_encoded_bytes().to_vec();
    let temp_slot: String =
        super::super::add_proof_compare_clone_record::recovery_slot(slot.as_str());
    let (temp_slot_path, folder) =
        super::super::add_proof_fresh_clone_cleanup::prepare_the_recovery_slot(
            &record,
            slot_path.as_path(),
            temp_slot.as_str(),
        )
        .expect("the recovery slot");
    let container: &str = record
        .clone_dataset
        .rsplit_once('/')
        .expect("a container")
        .0;
    let clone: String = format!("{container}/{temp_slot}");
    let text: String = format!(
        "slot={slot}\ntempSlot={temp_slot}\nclone={clone}\nsnapshot={}\nfolder={}\nnonce={}\n",
        record.origin_snapshot,
        folder.encode(),
        record.nonce.as_str()
    );
    let compare_record: PathBuf =
        home.join(super::super::add_proof_compare_clone_record::compare_clone_name(slot.as_str()));
    std::fs::write(compare_record.as_path(), text.as_bytes()).expect("compare record");
    let guid: DatasetGuid = record.clone_guid.expect("fixture clone guid");
    return ACompareCloneFixture {
        root,
        common,
        home,
        worktrees_parent,
        slot,
        record,
        clone,
        temp_slot_path,
        guid,
    };
}

impl ATestCleanup {
    fn new(fixture: &ACompareCloneFixture) -> ATestCleanup {
        return ATestCleanup {
            mounted: Rc::new(Cell::new(true)),
            destroyed: Rc::new(Cell::new(false)),
            snapshot: fixture.record.origin_snapshot.clone(),
            guid: fixture.guid,
        };
    }
}

impl TheCompareCloneRun for StopAt {
    fn stop_at(
        &self,
        point: CompareCloneSeam,
    ) -> Result<(), String> {
        if point == self.0 {
            return Err(format!("killed at {point:?}"));
        }
        return Ok(());
    }
}

impl RemovalStagingFolder for ATestCleanup {
    fn make_the_folder(
        &self,
        clone_guid: DatasetGuid,
        common_dir: &std::path::Path,
        nonce: &str,
    ) -> Result<(), RemovalStop> {
        let path: PathBuf = staging_claim_path(common_dir, clone_guid);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("claim folder");
        }
        std::fs::write(path.as_path(), nonce.as_bytes()).expect("claim file");
        return Ok(());
    }
}

impl TheCompareCloneCleanup for ATestCleanup {
    fn live_clone(
        &self,
        _clone: &str,
    ) -> Result<Option<ObjectIdentity>, String> {
        if self.destroyed.get() {
            return Ok(None);
        }
        return Ok(Some(ObjectIdentity {
            guid: self.guid,
            createtxg: 66,
        }));
    }
    fn origin_of(
        &self,
        _clone: &str,
    ) -> Result<Option<String>, String> {
        return Ok(Some(self.snapshot.clone()));
    }
    fn destroy_clone(
        &self,
        _clone: &str,
        guid: DatasetGuid,
        createtxg: u64,
        snapshot: &str,
    ) -> Result<(), String> {
        assert_eq!(guid, self.guid);
        assert_eq!(createtxg, 66);
        assert_eq!(snapshot, self.snapshot);
        self.destroyed.set(true);
        return Ok(());
    }
    fn open_unmount(
        &self,
        _common_dir: &std::path::Path,
        _clone: &str,
    ) -> Result<Box<dyn RemovalUnmount>, RemovalStop> {
        return Ok(Box::new(ATestUnmount {
            mounted: self.mounted.clone(),
            guid: self.guid,
        }));
    }
    fn release_staging(
        &self,
        common_dir: &std::path::Path,
        clone_guid: DatasetGuid,
    ) -> Vec<String> {
        let path: PathBuf = staging_claim_path(common_dir, clone_guid);
        let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
        if let Some(parent) = path.parent() {
            let _gone: std::io::Result<()> = std::fs::remove_dir(parent);
            if let Some(grandparent) = parent.parent() {
                let _also: std::io::Result<()> = std::fs::remove_dir(grandparent);
            }
        }
        return Vec::new();
    }
    fn wait_for_slot_record_end(
        &self,
        _temp_slot: &str,
    ) -> bool {
        return true;
    }
    fn is_mounted(
        &self,
        _destination: &std::path::Path,
        _clone: &str,
    ) -> Result<bool, String> {
        return Ok(self.mounted.get());
    }
}

impl RemovalUnmount for ATestUnmount {
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        _values: &NvList,
        the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        assert_eq!(the_pools_answer, self.guid);
        assert_eq!(intent.operation, MountOperation::Unmount);
        self.mounted.set(false);
        return Ok(UnmountAnswer {
            dataset: self.guid,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            outcome: ReceiptOutcome::Done,
            mount_id: Some(9),
            failed_step: None,
            errno: None,
            said: None,
        });
    }
}

fn run_the_cleanup(
    fixture: &ACompareCloneFixture,
    cleanup: &ATestCleanup,
    seams: &dyn TheCompareCloneRun,
) -> Result<(), String> {
    let run: TheCompareCloneCleanupRun<'_> = TheCompareCloneCleanupRun {
        common_dir: fixture.common.as_path(),
        home: fixture.home.as_path(),
        slot: fixture.slot.as_str(),
        record: &fixture.record,
        worktrees_parent: fixture.worktrees_parent.as_path(),
        cleanup,
    };
    return clean_up_the_compare_clone(&run, seams);
}

fn assert_no_compare_clone_left(fixture: &ACompareCloneFixture) {
    assert!(
        !fixture
            .home
            .join(
                super::super::add_proof_compare_clone_record::compare_clone_name(
                    fixture.slot.as_str(),
                )
            )
            .exists(),
        "no compare record remains"
    );
    assert!(
        !fixture.temp_slot_path.exists(),
        "no recovery slot folder remains"
    );
    assert!(
        !plans_folder(fixture.common.as_path()).exists(),
        "no plan folder remains"
    );
    assert!(
        !staging_claim_path(fixture.common.as_path(), fixture.guid).exists(),
        "no claim remains"
    );
}

fn the_plan_and_claim_name_the_same_request(fixture: &ACompareCloneFixture) {
    let claim: String = std::fs::read_to_string(
        staging_claim_path(fixture.common.as_path(), fixture.guid).as_path(),
    )
    .expect("the claim file stands");
    let plan = read_the_plan(fixture.common.as_path(), fixture.guid).expect("the plan parses");
    assert_eq!(plan.facts.unmount_nonce.as_str(), claim.as_str());
    let found = the_plan_naming_the_clone(
        fixture.common.as_path(),
        Some(fixture.guid),
        fixture.clone.as_str(),
    )
    .expect("the handler reads the plan")
    .expect("the plan names this clone");
    assert_eq!(found.unmount_nonce, claim);
}

fn kills_then_the_next_cleanup_clears(
    seam: CompareCloneSeam,
    name: &str,
) {
    let fixture: ACompareCloneFixture = an_empty_fixture(name);
    let cleanup: ATestCleanup = ATestCleanup::new(&fixture);
    let stopped: Result<(), String> = run_the_cleanup(&fixture, &cleanup, &StopAt(seam));
    assert!(stopped.is_err(), "the seam {seam:?} must stop the cleanup");
    assert!(
        fixture
            .home
            .join(
                super::super::add_proof_compare_clone_record::compare_clone_name(
                    fixture.slot.as_str(),
                )
            )
            .exists(),
        "the compare record stays after a kill at {seam:?}"
    );
    let cleared: Result<(), String> = run_the_cleanup(&fixture, &cleanup, &NoCompareCloneStop);
    assert!(
        cleared.is_ok(),
        "the next cleanup clears {seam:?}: {cleared:?}"
    );
    assert!(cleanup.destroyed.get());
    assert!(!cleanup.mounted.get());
    assert_no_compare_clone_left(&fixture);
    remove(fixture.root.as_path());
}

/// A kill when the staging claim stands clears on the next cleanup.
#[test]
fn a_kill_when_the_staging_claim_stands_clears_on_the_next_cleanup() {
    kills_then_the_next_cleanup_clears(
        CompareCloneSeam::StagingClaimStands,
        "compare-clone-kill-claim",
    );
}

/// A kill when the plan stands clears on the next cleanup,
/// and the plan names the request's nonce before the handler is asked.
#[test]
fn a_kill_when_the_plan_stands_clears_on_the_next_cleanup() {
    let fixture: ACompareCloneFixture = an_empty_fixture("compare-clone-kill-plan");
    let cleanup: ATestCleanup = ATestCleanup::new(&fixture);
    let stopped: Result<(), String> =
        run_the_cleanup(&fixture, &cleanup, &StopAt(CompareCloneSeam::PlanStands));
    assert!(stopped.is_err());
    the_plan_and_claim_name_the_same_request(&fixture);
    let cleared: Result<(), String> = run_the_cleanup(&fixture, &cleanup, &NoCompareCloneStop);
    assert!(cleared.is_ok(), "{cleared:?}");
    assert_no_compare_clone_left(&fixture);
    remove(fixture.root.as_path());
}

/// A kill when the request is written clears on the next cleanup.
#[test]
fn a_kill_when_the_request_is_written_clears_on_the_next_cleanup() {
    let fixture: ACompareCloneFixture = an_empty_fixture("compare-clone-kill-request");
    let cleanup: ATestCleanup = ATestCleanup::new(&fixture);
    let stopped: Result<(), String> = run_the_cleanup(
        &fixture,
        &cleanup,
        &StopAt(CompareCloneSeam::RequestWritten),
    );
    assert!(stopped.is_err());
    assert!(
        cleanup.mounted.get(),
        "the request before its answer left the clone mounted"
    );
    the_plan_and_claim_name_the_same_request(&fixture);
    let cleared: Result<(), String> = run_the_cleanup(&fixture, &cleanup, &NoCompareCloneStop);
    assert!(cleared.is_ok(), "{cleared:?}");
    assert_no_compare_clone_left(&fixture);
    remove(fixture.root.as_path());
}

/// A kill when the handler answered clears on the next cleanup.
#[test]
fn a_kill_when_the_handler_answered_clears_on_the_next_cleanup() {
    let fixture: ACompareCloneFixture = an_empty_fixture("compare-clone-kill-answer");
    let cleanup: ATestCleanup = ATestCleanup::new(&fixture);
    let stopped: Result<(), String> = run_the_cleanup(
        &fixture,
        &cleanup,
        &StopAt(CompareCloneSeam::HandlerAnswered),
    );
    assert!(stopped.is_err());
    assert!(!cleanup.mounted.get());
    the_plan_and_claim_name_the_same_request(&fixture);
    let cleared: Result<(), String> = run_the_cleanup(&fixture, &cleanup, &NoCompareCloneStop);
    assert!(cleared.is_ok(), "{cleared:?}");
    assert_no_compare_clone_left(&fixture);
    remove(fixture.root.as_path());
}

/// A kill when the staging claim is cleaned clears on the next cleanup.
#[test]
fn a_kill_when_the_staging_claim_is_cleaned_clears_on_the_next_cleanup() {
    kills_then_the_next_cleanup_clears(
        CompareCloneSeam::StagingCleaned,
        "compare-clone-kill-staging",
    );
}

/// A kill when the handler's slot record ended clears on the next cleanup.
#[test]
fn a_kill_when_the_handler_record_ended_clears_on_the_next_cleanup() {
    kills_then_the_next_cleanup_clears(
        CompareCloneSeam::HandlerRecordEnded,
        "compare-clone-kill-record",
    );
}

/// A kill when the recovery slot folder is removed clears on the next cleanup.
#[test]
fn a_kill_when_the_recovery_slot_is_removed_clears_on_the_next_cleanup() {
    kills_then_the_next_cleanup_clears(
        CompareCloneSeam::RecoverySlotRemoved,
        "compare-clone-kill-slot",
    );
}

/// A kill when the compare clone is destroyed clears on the next cleanup.
#[test]
fn a_kill_when_the_clone_is_destroyed_clears_on_the_next_cleanup() {
    kills_then_the_next_cleanup_clears(
        CompareCloneSeam::CloneDestroyed,
        "compare-clone-kill-destroy",
    );
}

/// A compare record left before its clone existed clears on the next cleanup.
#[test]
fn a_compare_record_before_its_clone_clears_on_the_next_cleanup() {
    let fixture: ACompareCloneFixture = an_empty_fixture("compare-clone-no-clone");
    let cleanup: ATestCleanup = ATestCleanup::new(&fixture);
    cleanup.destroyed.set(true);
    let cleared: Result<(), String> = run_the_cleanup(&fixture, &cleanup, &NoCompareCloneStop);
    assert!(cleared.is_ok(), "{cleared:?}");
    assert_no_compare_clone_left(&fixture);
    remove(fixture.root.as_path());
}

/// What:
///  The compare-clone fixture over a whole removal's own repository,
///  so the removal's slot,
///  records and paths are the ones the comparison clone's cleanup reads.
/// Why:
///  The removal finds the comparison clone through the same binding record the add wrote,
///  so a fixture on another repository would leave the removal looking at a slot with no comparison clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const compare = aCompareCloneOverRemoval(removalFixture);
/// ```
fn a_compare_clone_over_removal(fixture: &RemovalFixture) -> ACompareCloneFixture {
    let root: PathBuf = fixture
        .common_dir
        .parent()
        .expect("the common directory's repository")
        .to_path_buf();
    let home: PathBuf = home_folder(fixture.common_dir.as_path());
    let slot: String = String::from(SLOT);
    let record: BindingRecord =
        read_binding(home.as_path(), slot.as_str()).expect("the removal fixture's binding reads");
    let temp_slot: String =
        super::super::add_proof_compare_clone_record::recovery_slot(slot.as_str());
    let (temp_slot_path, folder) =
        super::super::add_proof_fresh_clone_cleanup::prepare_the_recovery_slot(
            &record,
            fixture.slot_path.as_path(),
            temp_slot.as_str(),
        )
        .expect("the recovery slot");
    let container: &str = record
        .clone_dataset
        .rsplit_once('/')
        .expect("a container")
        .0;
    let clone: String = format!("{container}/{temp_slot}");
    let text: String = format!(
        "slot={slot}\ntempSlot={temp_slot}\nclone={clone}\nsnapshot={}\nfolder={}\nnonce={}\n",
        record.origin_snapshot,
        folder.encode(),
        record.nonce.as_str()
    );
    let compare_record: PathBuf =
        home.join(super::super::add_proof_compare_clone_record::compare_clone_name(slot.as_str()));
    std::fs::write(compare_record.as_path(), text.as_bytes()).expect("compare record");
    let compare_guid: DatasetGuid = guid(CLONE_GUID + 1);
    let worktrees_parent: PathBuf = fixture
        .slot_path
        .parent()
        .expect("the slot's worktrees folder")
        .to_path_buf();
    return ACompareCloneFixture {
        root,
        common: fixture.common_dir.clone(),
        home,
        worktrees_parent,
        slot,
        record,
        clone,
        temp_slot_path,
        guid: compare_guid,
    };
}

/// A removal clears the comparison clone an add's own cleanup failed to clear,
/// leaving no compare record,
/// recovery slot folder,
/// plan,
/// claim or live comparison clone.
fn a_removal_clears_the_comparison_clone_its_failed_cleanup_left_behind_for(
    force: RemovalForce,
    name: &str,
) {
    let fixture: RemovalFixture = a_fixture(name);
    let compare: ACompareCloneFixture = a_compare_clone_over_removal(&fixture);
    let cleanup: ATestCleanup = ATestCleanup::new(&compare);
    let stopped: Result<(), String> =
        run_the_cleanup(&compare, &cleanup, &StopAt(CompareCloneSeam::PlanStands));
    assert!(
        stopped.is_err(),
        "the add's cleanup failed and left the comparison clone behind"
    );
    assert!(
        compare
            .home
            .join(
                super::super::add_proof_compare_clone_record::compare_clone_name(
                    compare.slot.as_str()
                )
            )
            .exists(),
        "the compare record stands before the removal"
    );
    assert!(
        compare.temp_slot_path.exists(),
        "the recovery slot folder stands before the removal"
    );
    assert!(
        the_plan_naming_the_clone(
            compare.common.as_path(),
            Some(compare.guid),
            compare.clone.as_str(),
        )
        .expect("the plan is readable")
        .is_some(),
        "the compare clone's plan stands before the removal"
    );
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let called: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let call = |common_dir: &std::path::Path, slot: &str| -> Result<(), String> {
        assert_eq!(common_dir, compare.common.as_path());
        assert_eq!(slot, compare.slot.as_str());
        called.set(true);
        return run_the_cleanup(&compare, &cleanup, &NoCompareCloneStop);
    };
    let adapter: CleanupByFunction<'_> = CleanupByFunction {
        call: &call,
    };
    let done = complete_with_the_compare_clone_cleanup_and_force(
        &TheCompletion {
            fixture: &fixture,
            pool: &pool,
            check: &probe,
            probe: &probe,
            device: &device,
            head: &head,
            holders: &holders,
            settle: &settle,
            cancelling: None,
            budget: the_budget(),
        },
        &adapter,
        force,
    )
    .expect("the removal clears the comparison clone and finishes");
    assert!(
        called.get(),
        "the removal asked for the comparison clone's cleanup"
    );
    assert!(cleanup.destroyed.get(), "the comparison clone is destroyed");
    assert!(!cleanup.mounted.get(), "the comparison clone is unmounted");
    assert_no_compare_clone_left(&compare);
    assert_eq!(
        done.head,
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord::Gone
    );
    assert!(
        device.sent.borrow().len() >= 2,
        "the removal destroyed the clone's snapshots and the origin snapshot"
    );
    remove(compare.root.as_path());
}

/// A removal without force clears the comparison clone an interrupted add left behind.
#[test]
fn a_removal_without_force_clears_the_comparison_clone_left_behind() {
    a_removal_clears_the_comparison_clone_its_failed_cleanup_left_behind_for(
        RemovalForce::none(),
        "compare-clone-removal-no-force",
    );
}

/// A removal with one force clears the comparison clone an interrupted add left behind.
#[test]
fn a_removal_with_one_force_clears_the_comparison_clone_left_behind() {
    a_removal_clears_the_comparison_clone_its_failed_cleanup_left_behind_for(
        RemovalForce::of_count(1),
        "compare-clone-removal-one-force",
    );
}

/// What:
///  A cleanup seam a host control answers with the fake pool of one fixture.
/// Why:
///  The shortcut test drives the real cleanup with the fixture's fake clone and records.
struct CleanTheFixtureWithTheFake<'a> {
    cleanup: &'a ATestCleanup,
}

impl CleansUpTheCompareClone for CleanTheFixtureWithTheFake<'_> {
    fn clear_the_compare_clone(
        &self,
        common_dir: &std::path::Path,
        home: &std::path::Path,
        slot: &str,
        record: &BindingRecord,
        worktrees_parent: &std::path::Path,
        _device: &OpenedDevice,
    ) -> Result<(), String> {
        let run: TheCompareCloneCleanupRun<'_> = TheCompareCloneCleanupRun {
            common_dir,
            home,
            slot,
            record,
            worktrees_parent,
            cleanup: self.cleanup,
        };
        return clean_up_the_compare_clone(&run, &NoCompareCloneStop);
    }
}

/// What:
///  A cleanup seam that always refuses with one sentence.
/// Why:
///  A kept tree must name the cleanup failure beside its own reason.
struct RefusingCleanup;

impl CleansUpTheCompareClone for RefusingCleanup {
    fn clear_the_compare_clone(
        &self,
        _common_dir: &std::path::Path,
        _home: &std::path::Path,
        _slot: &str,
        _record: &BindingRecord,
        _worktrees_parent: &std::path::Path,
        _device: &OpenedDevice,
    ) -> Result<(), String> {
        return Err(String::from("the clone is held by another namespace"));
    }
}

/// A device handle over a plain file that no step here asks.
fn unused_device(fixture: &ACompareCloneFixture) -> OpenedDevice {
    let device_file: PathBuf = fixture.root.join("a-file-opened-as-the-device");
    std::fs::write(device_file.as_path(), b"no pool call is made").expect("the device file");
    return OpenedDevice {
        device: monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice::open_at(
            device_file.as_path(),
        )
        .expect("the device file opens"),
    };
}

/// Write one kept-path record for a path that differs from the fresh copy.
fn publish_a_kept_path_for_a_draft(fixture: &ACompareCloneFixture) -> PathBuf {
    let clone_root: PathBuf = fixture.worktrees_parent.join(fixture.slot.as_str());
    std::fs::create_dir_all(clone_root.as_path()).expect("the clone root");
    std::fs::write(clone_root.join("note.txt"), b"a person's draft\n").expect("the draft");
    let entry = entry_of_path(clone_root.as_path(), b"note.txt")
        .expect("the entry reads")
        .expect("the entry stands");
    let kept: KeptPathFact = KeptPathFact {
        path: b"note.txt".to_vec(),
        facts: Some(entry.facts),
    };
    publish_kept_path(
        fixture.home.as_path(),
        fixture.slot.as_str(),
        &fixture.record.nonce,
        &kept,
    )
    .expect("the kept path record writes");
    return clone_root;
}

/// A command that keeps the recorded tree clears what a killed cleanup left before it answers.
#[test]
fn a_kept_tree_clears_the_compare_clone_a_killed_cleanup_left() {
    let fixture: ACompareCloneFixture =
        an_empty_fixture("compare-clone-kept-path-clears-leftovers");
    let cleanup: ATestCleanup = ATestCleanup::new(&fixture);
    let clone_root: PathBuf = publish_a_kept_path_for_a_draft(&fixture);
    let stopped: Result<(), String> = run_the_cleanup(
        &fixture,
        &cleanup,
        &StopAt(CompareCloneSeam::RequestWritten),
    );
    assert!(
        stopped.is_err(),
        "the cleanup stops after the request is written"
    );
    assert!(
        cleanup.mounted.get(),
        "the killed request left the clone mounted"
    );
    let device: OpenedDevice = unused_device(&fixture);
    let cleaner: CleanTheFixtureWithTheFake = CleanTheFixtureWithTheFake {
        cleanup: &cleanup,
    };
    let refused: String = match the_clone_holds_only_the_adds_changes_with_cleanup(
        fixture.common.as_path(),
        fixture.home.as_path(),
        fixture.slot.as_str(),
        &fixture.record,
        clone_root.as_path(),
        &device,
        false,
        &cleaner,
    ) {
        Ok(_proof) => panic!("the recorded kept path keeps the tree"),
        Err(reason) => reason,
    };
    assert!(refused.contains("note.txt"), "{refused}");
    assert!(cleanup.destroyed.get(), "the killed cleanup is resumed");
    assert!(!cleanup.mounted.get(), "the compare clone was unmounted");
    assert_no_compare_clone_left(&fixture);
    assert!(
        super::super::add_proof_kept_path::read_kept_path(
            fixture.home.as_path(),
            fixture.slot.as_str(),
            &fixture.record.nonce,
        )
        .is_some(),
        "the kept path record stays for later commands"
    );
    remove(fixture.root.as_path());
}

/// A cleanup that fails beside a kept path names both the kept path and the cleanup failure.
#[test]
fn a_kept_tree_names_a_cleanup_that_fails() {
    let fixture: ACompareCloneFixture = an_empty_fixture("compare-clone-kept-path-clean-refused");
    let clone_root: PathBuf = publish_a_kept_path_for_a_draft(&fixture);
    let device: OpenedDevice = unused_device(&fixture);
    let refused: String = clear_the_compare_clone_before_the_kept_tree_shortcut(
        &RefusingCleanup,
        fixture.common.as_path(),
        fixture.home.as_path(),
        fixture.slot.as_str(),
        &fixture.record,
        clone_root.as_path(),
        fixture.worktrees_parent.as_path(),
        &device,
    )
    .expect_err("a cleanup failure keeps the tree");
    assert!(refused.contains("note.txt"), "{refused}");
    assert!(refused.contains("another namespace"), "{refused}");
    assert!(
        refused.contains("could not be removed after the comparison"),
        "{refused}"
    );
    remove(fixture.root.as_path());
}

/// The plan the compare clone wrote before its request is valid for the handler's read.
#[test]
fn the_compare_plan_parses_and_names_the_clone_and_nonce() {
    let fixture: ACompareCloneFixture = an_empty_fixture("compare-clone-plan-read");
    let cleanup: ATestCleanup = ATestCleanup::new(&fixture);
    let stopped: Result<(), String> = run_the_cleanup(
        &fixture,
        &cleanup,
        &StopAt(CompareCloneSeam::RequestWritten),
    );
    assert!(stopped.is_err());
    the_plan_and_claim_name_the_same_request(&fixture);
    let plan = read_the_plan(fixture.common.as_path(), fixture.guid).expect("the plan parses");
    assert_eq!(plan.facts.clone_dataset, fixture.clone);
    assert_eq!(plan.facts.clone_guid, fixture.guid);
    remove(fixture.root.as_path());
}
