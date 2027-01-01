//! What:
//!  Controls for destroying a clone whose destruction a plan marks owed:
//!  the clone's live own snapshots are destroyed,
//!  inherited history is left alone,
//!  and the head goes after them.
//! Why:
//!  Hourly snapshots rotate while an owed clone waits for its last holder,
//!  so a plan's recorded names can all be gone while new own snapshots stand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(destroyAnOwedCloneWith(device, probe, plan)).toEqual(undefined);
//! expect(destroyedSnaps).toEqual(['tank/wt/fix-flaky-test@autosnap-after', 'tank/wt/fix-flaky-test@autosnap-later']);
//! ```

use super::attempt_the_origin_cleanup_now_with;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_zfs_calls_an_owed_destroy_makes::OwedCloneDevice;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_owed_clone_destroyer::{
    OwedDestruction,
    destroy_an_owed_clone_with,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_fixtures::a_plan_for;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_records_end::RecordsGone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::SettleAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::ClaimEnd;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    POOL,
    RemovalFixture,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::line_of_a_destruction;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_fixtures::{
    ORIGIN_DATASET,
    OWN,
    VisiblePool,
    an_owed_record,
    guid,
    the_bytes,
    the_full_name,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::{
    CleanupBlock,
    OriginCleanupRecord,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::request_budget::the_removals_request_budget;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_plan::plan_requests;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_destroy_request::encoded_request_bytes;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN;
use monochromatic_zfs_request_to_openzfs_kernel_device::requests::ElementError;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    DeviceError,
    Error,
    NvList,
    Operation,
};
use std::cell::{
    Cell,
    RefCell,
};
use std::os::unix::fs::PermissionsExt;
use std::rc::Rc;

/// The recorded clone's parent pinning it under the pool.
const PARENT: &str = "tank/wt";
/// The name a cloned child answers after a rename.
const RENAMED: &str = "tank/wt/renamed-clone";
/// A GUID that is not the plan's clone GUID.
const ANOTHER_GUID: u64 = CLONE_GUID + 1;

/// One dataset identity reply carrying `guid`.
fn identity_of(guid: u64) -> DatasetIdentity {
    return DatasetIdentity {
        stats: the_stats(guid, false, CLONE_CREATETXG, 0, ""),
        properties: NvList::new(),
    };
}

/// The pool's answer when a dataset name is absent.
fn no_such_dataset() -> ReadFailure {
    return ReadFailure {
        said: String::from("no such dataset"),
        errno: Some(libc::ENOENT),
    };
}

/// The renamed child the pinned parent lists.
fn listed_renamed_child() -> ListedChild {
    return ListedChild {
        name: String::from(RENAMED),
        identity: None,
        cursor: 1,
    };
}

/// The fake device writes every snapshot request's names and the head destroy to this log.
struct FakeDevice {
    /// Every snapshot name and creation transaction group the clone lists.
    listed: Vec<(String, u64)>,
    /// Every name whose snapshots were listed.
    listed_for: RefCell<Vec<String>>,
    /// The snapshot destroy requests,
    /// in order.
    destroyed_snaps: RefCell<Vec<Vec<String>>>,
    /// Every head name whose destroy was sent.
    destroyed_heads: Rc<RefCell<Vec<String>>>,
    /// The order of snapshot and head requests for one arm.
    events: RefCell<Vec<String>>,
    /// Whether the head destroy was sent.
    head_destroyed: Rc<Cell<bool>>,
}

impl SnapshotDestroyDevice for FakeDevice {
    fn destroy_snaps(
        &self,
        _pool: &str,
        names: &[&str],
    ) -> Result<Option<NvList>, DeviceError> {
        self.destroyed_snaps.borrow_mut().push(
            names
                .iter()
                .map(|name| return String::from(*name))
                .collect(),
        );
        self.events.borrow_mut().push(String::from("snapshots"));
        return Ok(None);
    }
}

impl OwedCloneDevice for FakeDevice {
    fn listed_snapshots(
        &self,
        clone: &str,
    ) -> Result<Vec<(String, u64)>, DeviceError> {
        self.listed_for.borrow_mut().push(String::from(clone));
        return Ok(self.listed.clone());
    }

    fn destroy(
        &self,
        name: &str,
        _defer: bool,
    ) -> Result<(), DeviceError> {
        self.destroyed_heads.borrow_mut().push(String::from(name));
        self.head_destroyed.set(true);
        self.events.borrow_mut().push(String::from("head"));
        return Ok(());
    }
}

/// A probe that answers the clone's recorded identity until the head is destroyed,
/// and then proves its absence from an empty parent.
struct FakeProbe {
    /// Whether the head has been destroyed.
    head_destroyed: Rc<Cell<bool>>,
}

impl DatasetReader for FakeProbe {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset == POOL || dataset == PARENT {
            return Ok(identity_of(CLONE_GUID));
        }
        if dataset == CLONE && !self.head_destroyed.get() {
            return Ok(identity_of(CLONE_GUID));
        }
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

#[test]
fn an_owed_clone_destroys_its_current_own_snapshots_not_the_plans_rotated_names() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-live-snapshots");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let inherited: String = format!("{CLONE}@inherited-before-the-clone");
    let after: String = format!("{CLONE}@autosnap-after-the-plan");
    let later: String = format!("{CLONE}@autosnap-later");
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let device: FakeDevice = FakeDevice {
        listed: vec![
            (inherited, CLONE_CREATETXG - 1),
            (later.clone(), CLONE_CREATETXG + 2),
            (after.clone(), CLONE_CREATETXG + 1),
        ],
        listed_for: RefCell::new(Vec::new()),
        destroyed_snaps: RefCell::new(Vec::new()),
        destroyed_heads: Rc::new(RefCell::new(Vec::new())),
        events: RefCell::new(Vec::new()),
        head_destroyed: Rc::clone(&head_destroyed),
    };
    let probe: FakeProbe = FakeProbe {
        head_destroyed: Rc::clone(&head_destroyed),
    };
    let outcome = destroy_an_owed_clone_with(&device, &probe, &plan);
    assert!(
        outcome.is_ok(),
        "the clone is destroyed: {:?}",
        outcome.err().map(|refusal| match refusal {
            OwedDestruction::Refused {
                said,
            } => return said,
            _ => return String::from("another refusal"),
        })
    );
    assert_eq!(
        device.destroyed_snaps.borrow().as_slice(),
        &[vec![after, later]],
        "only the current live own snapshots are destroyed, in name order"
    );
    assert!(head_destroyed.get(), "the head destroy is sent");
    assert_eq!(
        device.events.borrow().as_slice(),
        &[String::from("snapshots"), String::from("head")],
        "the snapshots go before the head"
    );
}

#[test]
fn an_owed_clone_splits_snapshot_destroys_by_the_request_budget() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-split-requests");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let budget = the_removals_request_budget();
    let sample: String = format!("{CLONE}@autosnap-0000");
    let another: String = format!("{CLONE}@autosnap-0001");
    let one_bytes: usize = encoded_request_bytes(POOL, std::slice::from_ref(&sample))
        .expect("the sample request encodes");
    let two_bytes: usize =
        encoded_request_bytes(POOL, &[sample, another]).expect("the two-name request encodes");
    let per_name_bytes: usize = two_bytes - one_bytes;
    let count: usize = (budget.input_bytes() * 2) / per_name_bytes + 2;
    let mut listed: Vec<(String, u64)> = Vec::new();
    for index in 0..count {
        listed.push((format!("{CLONE}@autosnap-{index:04}"), CLONE_CREATETXG + 1));
    }
    let names: Vec<String> = listed.iter().map(|(name, _)| return name.clone()).collect();
    let expected = plan_requests(POOL, names.as_slice(), budget).expect("the split plans");
    assert!(
        expected.chunks().len() > 1,
        "the control's set needs more than one request"
    );
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let device: FakeDevice = FakeDevice {
        listed,
        listed_for: RefCell::new(Vec::new()),
        destroyed_snaps: RefCell::new(Vec::new()),
        destroyed_heads: Rc::new(RefCell::new(Vec::new())),
        events: RefCell::new(Vec::new()),
        head_destroyed: Rc::clone(&head_destroyed),
    };
    let probe: FakeProbe = FakeProbe {
        head_destroyed: Rc::clone(&head_destroyed),
    };
    let outcome = destroy_an_owed_clone_with(&device, &probe, &plan);
    assert!(outcome.is_ok(), "the clone is destroyed");
    assert_eq!(
        device.destroyed_snaps.borrow().as_slice(),
        expected.chunks(),
        "each budget chunk is its own snapshot request"
    );
    for chunk in expected.chunks() {
        let size: usize =
            encoded_request_bytes(POOL, chunk.as_slice()).expect("each planned chunk encodes");
        assert!(
            size <= budget.input_bytes(),
            "each request fits the removal budget"
        );
    }
    assert!(
        head_destroyed.get(),
        "the head destroy is sent after the chunks"
    );
}

/// A probe whose every identity read refuses with one reason.
struct RefusingProbe {
    /// What the pool answered.
    said: String,
}

impl DatasetReader for RefusingProbe {
    fn identity(
        &self,
        _dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return Err(ReadFailure {
            said: self.said.clone(),
            errno: Some(libc::EIO),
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

#[test]
fn a_refused_absence_proof_reports_the_pools_own_reason() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-refusal-reason");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let device: FakeDevice = FakeDevice {
        listed: Vec::new(),
        listed_for: RefCell::new(Vec::new()),
        destroyed_snaps: RefCell::new(Vec::new()),
        destroyed_heads: Rc::new(RefCell::new(Vec::new())),
        events: RefCell::new(Vec::new()),
        head_destroyed: Rc::clone(&head_destroyed),
    };
    let probe: RefusingProbe = RefusingProbe {
        said: String::from("the pool refused the read"),
    };
    let outcome = destroy_an_owed_clone_with(&device, &probe, &plan);
    let said: String = match outcome {
        Err(OwedDestruction::Refused {
            said,
        }) => said,
        _ => panic!("the refused absence proof returns a refusal"),
    };
    assert!(
        said.contains("the pool refused the read"),
        "the refusal keeps the pool's own words: {said}"
    );
    assert!(
        said.contains("the clone's identity could not be proved before its destroy"),
        "the refusal says which proof failed: {said}"
    );
    assert!(
        !head_destroyed.get(),
        "no destroy is sent on a refused proof"
    );
}

/// What one owed destruction came to,
/// as words a failed assertion prints.
fn said_of(outcome: OwedDestruction) -> String {
    return match outcome {
        OwedDestruction::Refused {
            said,
        } => said,
        OwedDestruction::StillBusy => String::from("still busy"),
        OwedDestruction::CloneNotVisible => String::from("clone not visible"),
        OwedDestruction::Destroyed {
            ..
        } => String::from("destroyed"),
    };
}

/// What one owed destruction call came to,
/// as words a failed assertion prints.
fn outcome_words(outcome: Result<(), OwedDestruction>) -> String {
    return match outcome {
        Ok(()) => String::from("destroyed"),
        Err(refusal) => said_of(refusal),
    };
}

/// One device that records listing and head names through shared state a probe can read.
fn a_recording_device(
    listed: Vec<(String, u64)>,
    head_destroyed: Rc<Cell<bool>>,
    destroyed_heads: Rc<RefCell<Vec<String>>>,
) -> FakeDevice {
    return FakeDevice {
        listed,
        listed_for: RefCell::new(Vec::new()),
        destroyed_snaps: RefCell::new(Vec::new()),
        destroyed_heads,
        events: RefCell::new(Vec::new()),
        head_destroyed,
    };
}

/// A probe that has the recorded name absent and the clone under a renamed child.
struct RenamedProbe {
    /// The head names already destroyed.
    destroyed_heads: Rc<RefCell<Vec<String>>>,
}

impl RenamedProbe {
    /// Whether the renamed clone still answers.
    fn the_clone_is_there(&self) -> bool {
        return !self
            .destroyed_heads
            .borrow()
            .iter()
            .any(|name| return name == RENAMED);
    }
}

impl DatasetReader for RenamedProbe {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset == POOL || dataset == PARENT {
            return Ok(identity_of(CLONE_GUID));
        }
        if dataset == RENAMED && self.the_clone_is_there() {
            return Ok(identity_of(CLONE_GUID));
        }
        return Err(no_such_dataset());
    }

    fn next_child(
        &self,
        parent: &str,
        cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        if parent == PARENT && cursor == 0 && self.the_clone_is_there() {
            return Ok(Some(listed_renamed_child()));
        }
        return Ok(None);
    }
}

/// A probe whose renamed child answers the plan's GUID until one read,
/// then another GUID.
struct ANameThatChanges {
    /// How many reads of the renamed name happened.
    reads: Cell<usize>,
    /// The read number at which the name answers another GUID.
    changes_from: usize,
}

impl ANameThatChanges {
    /// The probe answers the plan's GUID before `changes_from` and another GUID after.
    fn changing_from(changes_from: usize) -> ANameThatChanges {
        return ANameThatChanges {
            reads: Cell::new(0),
            changes_from,
        };
    }
}

impl DatasetReader for ANameThatChanges {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset == POOL || dataset == PARENT {
            return Ok(identity_of(CLONE_GUID));
        }
        if dataset == RENAMED {
            let read: usize = self.reads.get() + 1;
            self.reads.set(read);
            if read >= self.changes_from {
                return Ok(identity_of(ANOTHER_GUID));
            }
            return Ok(identity_of(CLONE_GUID));
        }
        return Err(no_such_dataset());
    }

    fn next_child(
        &self,
        parent: &str,
        cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        if parent == PARENT && cursor == 0 {
            return Ok(Some(listed_renamed_child()));
        }
        return Ok(None);
    }
}

/// A probe whose recorded name now answers another dataset's GUID.
struct ReusedNameProbe;

impl DatasetReader for ReusedNameProbe {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset == POOL || dataset == PARENT {
            return Ok(identity_of(CLONE_GUID));
        }
        if dataset == CLONE {
            return Ok(identity_of(ANOTHER_GUID));
        }
        return Err(no_such_dataset());
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Ok(None);
    }
}

#[test]
fn a_renamed_clone_is_listed_and_destroyed_by_the_name_that_carries_its_guid() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-renamed");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let destroyed_heads: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let own: String = format!("{RENAMED}@autosnap-after");
    let device: FakeDevice = a_recording_device(
        vec![(own.clone(), CLONE_CREATETXG + 1)],
        Rc::clone(&head_destroyed),
        Rc::clone(&destroyed_heads),
    );
    let probe: RenamedProbe = RenamedProbe {
        destroyed_heads: Rc::clone(&destroyed_heads),
    };
    let outcome = destroy_an_owed_clone_with(&device, &probe, &plan);
    if let Err(refusal) = outcome {
        panic!("the renamed clone is destroyed: {}", said_of(refusal));
    }
    assert_eq!(
        device.listed_for.borrow().as_slice(),
        &[String::from(RENAMED)],
        "the snapshots are listed under the name that carries the plan's GUID"
    );
    assert_eq!(
        device.destroyed_snaps.borrow().as_slice(),
        &[vec![own]],
        "the live own snapshot of the renamed clone is destroyed"
    );
    assert_eq!(
        destroyed_heads.borrow().as_slice(),
        &[String::from(RENAMED)],
        "the head is destroyed under the name that carries the plan's GUID"
    );
    assert!(head_destroyed.get(), "the head destroy was sent");
}

#[test]
fn a_name_that_changes_before_snapshots_are_listed_is_refused_with_both_names_and_guids() {
    let fixture: RemovalFixture =
        RemovalFixture::healthy("destroying-owed-clone-changed-before-list");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let destroyed_heads: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let device: FakeDevice = a_recording_device(
        Vec::new(),
        Rc::clone(&head_destroyed),
        Rc::clone(&destroyed_heads),
    );
    let probe: ANameThatChanges = ANameThatChanges::changing_from(2);
    let said: String = match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::Refused {
            said,
        }) => said,
        other => panic!("the changed name is refused: {}", outcome_words(other)),
    };
    assert!(
        said.contains(CLONE),
        "the refusal names the plan's recorded name: {said}"
    );
    assert!(
        said.contains(RENAMED),
        "the refusal names the acted name: {said}"
    );
    assert!(
        said.contains(CLONE_GUID.to_string().as_str()),
        "the refusal names the plan's GUID: {said}"
    );
    assert!(
        said.contains(ANOTHER_GUID.to_string().as_str()),
        "the refusal names the live GUID: {said}"
    );
    assert!(
        device.listed_for.borrow().is_empty(),
        "no snapshots are listed"
    );
    assert!(
        device.destroyed_snaps.borrow().is_empty(),
        "no snapshot is destroyed"
    );
    assert!(destroyed_heads.borrow().is_empty(), "no head is destroyed");
}

#[test]
fn a_name_that_changes_before_the_head_destroy_is_refused_with_both_names_and_guids() {
    let fixture: RemovalFixture =
        RemovalFixture::healthy("destroying-owed-clone-changed-before-head");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let destroyed_heads: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let own: String = format!("{RENAMED}@autosnap-after");
    let device: FakeDevice = a_recording_device(
        vec![(own.clone(), CLONE_CREATETXG + 1)],
        Rc::clone(&head_destroyed),
        Rc::clone(&destroyed_heads),
    );
    let probe: ANameThatChanges = ANameThatChanges::changing_from(4);
    let said: String = match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::Refused {
            said,
        }) => said,
        other => panic!("the changed name is refused: {}", outcome_words(other)),
    };
    assert!(
        said.contains(CLONE),
        "the refusal names the plan's recorded name: {said}"
    );
    assert!(
        said.contains(RENAMED),
        "the refusal names the acted name: {said}"
    );
    assert!(
        said.contains(CLONE_GUID.to_string().as_str()),
        "the plan's GUID is named: {said}"
    );
    assert!(
        said.contains(ANOTHER_GUID.to_string().as_str()),
        "the live GUID is named: {said}"
    );
    assert_eq!(
        device.destroyed_snaps.borrow().as_slice(),
        &[vec![own]],
        "the first snapshot chunk went"
    );
    assert!(
        destroyed_heads.borrow().is_empty(),
        "the head is not destroyed"
    );
}

#[test]
fn a_name_that_changes_between_snapshot_requests_is_refused_before_the_next_request() {
    let fixture: RemovalFixture =
        RemovalFixture::healthy("destroying-owed-clone-changed-between-chunks");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let budget = the_removals_request_budget();
    let sample: String = format!("{RENAMED}@autosnap-0000");
    let another: String = format!("{RENAMED}@autosnap-0001");
    let one_bytes: usize =
        encoded_request_bytes(POOL, std::slice::from_ref(&sample)).expect("one name encodes");
    let two_bytes: usize =
        encoded_request_bytes(POOL, &[sample, another]).expect("two names encode");
    let per_name_bytes: usize = two_bytes - one_bytes;
    let count: usize = (budget.input_bytes() * 2) / per_name_bytes + 2;
    let mut listed: Vec<(String, u64)> = Vec::new();
    for index in 0..count {
        listed.push((
            format!("{RENAMED}@autosnap-{index:04}"),
            CLONE_CREATETXG + 1,
        ));
    }
    let names: Vec<String> = listed.iter().map(|(name, _)| return name.clone()).collect();
    let expected = plan_requests(POOL, names.as_slice(), budget).expect("the split plans");
    assert!(
        expected.chunks().len() > 1,
        "the control's set needs more than one request"
    );
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let destroyed_heads: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let device: FakeDevice = a_recording_device(
        listed,
        Rc::clone(&head_destroyed),
        Rc::clone(&destroyed_heads),
    );
    let probe: ANameThatChanges = ANameThatChanges::changing_from(4);
    let said: String = match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::Refused {
            said,
        }) => said,
        other => panic!("the changed name is refused: {}", outcome_words(other)),
    };
    assert!(
        said.contains(CLONE),
        "the refusal names the plan's recorded name: {said}"
    );
    assert!(
        said.contains(RENAMED),
        "the refusal names the acted name: {said}"
    );
    assert_eq!(
        device.destroyed_snaps.borrow().as_slice(),
        &expected.chunks()[..1],
        "only the first snapshot chunk went before the next GUID check refused"
    );
    assert!(destroyed_heads.borrow().is_empty(), "no head is destroyed");
}

#[test]
fn a_reused_name_refuses_with_both_guids() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-reused-name");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let destroyed_heads: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let device: FakeDevice = a_recording_device(
        Vec::new(),
        Rc::clone(&head_destroyed),
        Rc::clone(&destroyed_heads),
    );
    let probe: ReusedNameProbe = ReusedNameProbe;
    let said: String = match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::Refused {
            said,
        }) => said,
        other => panic!("the reused name is refused: {}", outcome_words(other)),
    };
    assert!(
        said.contains(CLONE),
        "the refusal names the cloned dataset: {said}"
    );
    assert!(
        said.contains(CLONE_GUID.to_string().as_str()),
        "the plan's GUID is named: {said}"
    );
    assert!(
        said.contains(ANOTHER_GUID.to_string().as_str()),
        "the live GUID is named: {said}"
    );
    assert!(
        device.listed_for.borrow().is_empty(),
        "no snapshots are listed"
    );
    assert!(
        device.destroyed_snaps.borrow().is_empty(),
        "no snapshot is destroyed"
    );
    assert!(destroyed_heads.borrow().is_empty(), "no head is destroyed");
}

/// A probe whose every read answers `ENOENT`,
/// as a process that cannot see the pool sees it.
struct UnseenPoolProbe;

impl DatasetReader for UnseenPoolProbe {
    fn identity(
        &self,
        _dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return Err(no_such_dataset());
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Err(String::from("no such dataset (os error 2)"));
    }
}

#[test]
fn an_owed_clone_in_a_pool_the_process_cannot_see_returns_the_quiet_outcome() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-unseen-pool");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let destroyed_heads: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let device: FakeDevice = a_recording_device(
        Vec::new(),
        Rc::clone(&head_destroyed),
        Rc::clone(&destroyed_heads),
    );
    let probe: UnseenPoolProbe = UnseenPoolProbe;
    match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::CloneNotVisible) => {}
        other => panic!("the unseen pool is quiet: {}", outcome_words(other)),
    }
    assert!(
        device.listed_for.borrow().is_empty(),
        "no snapshots are listed"
    );
    assert!(
        device.destroyed_snaps.borrow().is_empty(),
        "no snapshot is destroyed"
    );
    assert!(destroyed_heads.borrow().is_empty(), "no head is destroyed");
}

/// A probe whose pool answers but whose clone parent is truly missing.
struct MissingParentProbe;

impl DatasetReader for MissingParentProbe {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset == POOL {
            return Ok(identity_of(CLONE_GUID));
        }
        return Err(no_such_dataset());
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Ok(None);
    }
}

#[test]
fn a_missing_parent_in_a_pool_this_process_can_read_still_refuses() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-missing-parent");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let destroyed_heads: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let device: FakeDevice = a_recording_device(
        Vec::new(),
        Rc::clone(&head_destroyed),
        Rc::clone(&destroyed_heads),
    );
    let probe: MissingParentProbe = MissingParentProbe;
    let said: String = match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::Refused {
            said,
        }) => said,
        other => panic!("the missing parent is refused: {}", outcome_words(other)),
    };
    assert!(
        said.contains("could not be proved"),
        "the refusal says the clone's identity was not proved: {said}"
    );
    assert!(
        said.contains(PARENT),
        "the refusal names the missing parent: {said}"
    );
    assert!(
        device.listed_for.borrow().is_empty(),
        "no snapshots are listed"
    );
    assert!(
        device.destroyed_snaps.borrow().is_empty(),
        "no snapshot is destroyed"
    );
    assert!(destroyed_heads.borrow().is_empty(), "no head is destroyed");
}

/// The snapshot-destroy failure one answering device returns.
enum SnapshotFailure {
    /// The whole call failed with this error number.
    Call(i32),
    /// This request failed with a per-name element error.
    Elements(i32),
}

/// A device that lists a set,
/// answers snapshot destruction with `failure`,
/// and records the head.
struct AFailingDevice {
    /// The snapshot names and creation transaction groups the clone lists.
    listed: Vec<(String, u64)>,
    /// The failure `destroy_snaps` answers with.
    failure: SnapshotFailure,
    /// Whether a snapshot request reached the device.
    sent: Cell<bool>,
    /// Whether a head destroy reached the device.
    head_destroyed: Cell<bool>,
}

impl SnapshotDestroyDevice for AFailingDevice {
    fn destroy_snaps(
        &self,
        pool: &str,
        names: &[&str],
    ) -> Result<Option<NvList>, DeviceError> {
        self.sent.set(true);
        return match self.failure {
            SnapshotFailure::Call(errno) => Err(DeviceError::Request {
                source: Error::Call {
                    operation: Operation::DestroySnaps,
                    target: pool.to_string(),
                    errno,
                },
            }),
            SnapshotFailure::Elements(errno) => Err(DeviceError::Request {
                source: Error::Elements {
                    operation: Operation::DestroySnaps,
                    target: pool.to_string(),
                    errno,
                    elements: names
                        .iter()
                        .map(|name| {
                            return ElementError {
                                name: String::from(*name),
                                errno,
                            };
                        })
                        .collect(),
                },
            }),
        };
    }
}

impl OwedCloneDevice for AFailingDevice {
    fn listed_snapshots(
        &self,
        _clone: &str,
    ) -> Result<Vec<(String, u64)>, DeviceError> {
        return Ok(self.listed.clone());
    }

    fn destroy(
        &self,
        _name: &str,
        _defer: bool,
    ) -> Result<(), DeviceError> {
        self.head_destroyed.set(true);
        return Ok(());
    }
}

#[test]
fn a_snapshot_name_over_the_budget_is_refused_before_any_request() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-over-budget");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let budget = the_removals_request_budget();
    let huge: String = format!("{CLONE}@{}", "x".repeat(budget.input_bytes()));
    let device: AFailingDevice = AFailingDevice {
        listed: vec![(huge, CLONE_CREATETXG + 1)],
        failure: SnapshotFailure::Call(libc::EACCES),
        sent: Cell::new(false),
        head_destroyed: Cell::new(false),
    };
    let probe: FakeProbe = FakeProbe {
        head_destroyed: Rc::new(Cell::new(false)),
    };
    let said: String = match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::Refused {
            said,
        }) => said,
        other => panic!("an over-budget name is refused: {}", outcome_words(other)),
    };
    assert!(
        said.contains("could not be planned"),
        "the refusal says planning failed: {said}"
    );
    assert!(!device.sent.get(), "no snapshot request reached the device");
    assert!(!device.head_destroyed.get(), "no head destroy was sent");
}

#[test]
fn a_busy_snapshot_chunk_leaves_the_plan_standing() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-busy-chunk");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let own: String = format!("{CLONE}@autosnap-after");
    let device: AFailingDevice = AFailingDevice {
        listed: vec![(own, CLONE_CREATETXG + 1)],
        failure: SnapshotFailure::Call(libc::EBUSY),
        sent: Cell::new(false),
        head_destroyed: Cell::new(false),
    };
    let probe: FakeProbe = FakeProbe {
        head_destroyed: Rc::new(Cell::new(false)),
    };
    match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::StillBusy) => {}
        other => panic!("the busy chunk is still busy: {}", outcome_words(other)),
    }
    assert!(device.sent.get(), "the snapshot chunk reached the device");
    assert!(!device.head_destroyed.get(), "no head destroy was sent");
}

#[test]
fn a_per_name_snapshot_refusal_is_refused_before_the_head() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-refused-name");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let own: String = format!("{CLONE}@autosnap-after");
    let device: AFailingDevice = AFailingDevice {
        listed: vec![(own, CLONE_CREATETXG + 1)],
        failure: SnapshotFailure::Elements(libc::EACCES),
        sent: Cell::new(false),
        head_destroyed: Cell::new(false),
    };
    let probe: FakeProbe = FakeProbe {
        head_destroyed: Rc::new(Cell::new(false)),
    };
    let said: String = match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::Refused {
            said,
        }) => said,
        other => panic!("the refused name is refused: {}", outcome_words(other)),
    };
    assert!(
        said.contains("was refused with errno"),
        "the refusal names the refused outcome: {said}"
    );
    assert!(device.sent.get(), "the snapshot request reached the device");
    assert!(!device.head_destroyed.get(), "no head destroy was sent");
}

#[test]
fn a_whole_snapshot_failure_without_names_is_refused_before_the_head() {
    let fixture: RemovalFixture = RemovalFixture::healthy("destroying-owed-clone-unknown-name");
    let plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    let own: String = format!("{CLONE}@autosnap-after");
    let device: AFailingDevice = AFailingDevice {
        listed: vec![(own, CLONE_CREATETXG + 1)],
        failure: SnapshotFailure::Call(libc::EPERM),
        sent: Cell::new(false),
        head_destroyed: Cell::new(false),
    };
    let probe: FakeProbe = FakeProbe {
        head_destroyed: Rc::new(Cell::new(false)),
    };
    let said: String = match destroy_an_owed_clone_with(&device, &probe, &plan) {
        Err(OwedDestruction::Refused {
            said,
        }) => said,
        other => panic!("the unknown outcome is refused: {}", outcome_words(other)),
    };
    assert!(
        said.contains("answered unknown"),
        "the refusal names the unknown outcome: {said}"
    );
    assert!(device.sent.get(), "the snapshot request reached the device");
    assert!(!device.head_destroyed.get(), "no head destroy was sent");
}

/// The moment the deferred origin controls record.
const DEFERRED_NOW: &str = "2026-11-25T09:12:44-05:00";
/// A record mode the cleanup reader refuses because another account may write it.
const A_RECORD_MODE_THE_READER_REFUSES: u32 = 0o664;

/// One deferred plan whose origin snapshot has the record name grammar.
fn a_deferred_origin_plan(name: &str) -> (RemovalFixture, DestructionPlan) {
    let fixture: RemovalFixture =
        RemovalFixture::healthy(name).with_origin_snapshot(the_full_name().as_str());
    let mut plan: DestructionPlan = a_plan_for(&fixture, HeadWord::Owed);
    plan.facts.origin_snapshot = the_full_name();
    return (fixture, plan);
}

/// A device that records the snapshot names it destroys and clears the pool's listed flag.
struct OneOriginDestroy {
    /// The pool's listed flag,
    /// which a successful destroy clears.
    present: Rc<Cell<bool>>,
    /// Every name the device was asked to destroy.
    sent: RefCell<Vec<String>>,
}

impl SnapshotDestroyDevice for OneOriginDestroy {
    fn destroy_snaps(
        &self,
        _pool: &str,
        names: &[&str],
    ) -> Result<Option<NvList>, DeviceError> {
        self.sent
            .borrow_mut()
            .extend(names.iter().map(|name| return String::from(*name)));
        self.present.set(false);
        return Ok(None);
    }
}

/// A pool reader that runs one action at its first origin dataset identity read.
struct AWriterDuringTheDeferredOriginAttempt<'a> {
    /// The pool whose answers the attempt reads.
    inner: &'a VisiblePool,
    /// What another record writer does during the attempt.
    action: &'a dyn Fn(),
    /// Whether the action ran.
    fired: &'a Cell<bool>,
}

impl RemovalPoolReads for AWriterDuringTheDeferredOriginAttempt<'_> {
    fn pool_guid(
        &self,
        pool: &str,
    ) -> Result<DatasetGuid, String> {
        return self.inner.pool_guid(pool);
    }

    fn identity(
        &self,
        name: &str,
    ) -> Result<DatasetIdentity, String> {
        if !self.fired.get() && name == ORIGIN_DATASET {
            self.fired.set(true);
            (self.action)();
        }
        return self.inner.identity(name);
    }

    fn snapshots_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return self.inner.snapshots_of(dataset, dataset_guid);
    }

    fn bookmarks_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return self.inner.bookmarks_of(dataset, dataset_guid);
    }
}

/// The deferred cleanup keeps a record that names another identity and destroys nothing on its word.
#[test]
fn the_deferred_cleanup_keeps_a_record_that_names_another_identity() {
    let (fixture, plan) = a_deferred_origin_plan("deferred-origin-mismatch");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let mut standing: OriginCleanupRecord = an_owed_record();
    standing.clone_guid = Some(guid(ANOTHER_GUID));
    let path = folder
        .publish(&standing)
        .expect("the standing record is written");
    let standing_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let pool: VisiblePool = VisiblePool::free();
    let device: OneOriginDestroy = OneOriginDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let outcome: OriginCleanupDone = attempt_the_origin_cleanup_now_with(
        fixture.common(),
        &plan,
        || return Ok(pool),
        &device,
        DEFERRED_NOW,
    );
    assert!(
        matches!(outcome, OriginCleanupDone::NoRecord { .. }),
        "the mismatched record is left for its own owner: {outcome:?}"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the standing record remains"),
        standing_bytes,
        "the deferred cleanup left the mismatched record untouched"
    );
    assert!(
        device.sent.borrow().is_empty(),
        "the origin snapshot was not destroyed"
    );
    assert!(device.present.get(), "the origin snapshot remains");
}

/// A record published before the deferred cleanup's own write is kept and not overwritten.
#[test]
fn the_deferred_cleanup_does_not_overwrite_a_record_published_before_its_own_write() {
    let (fixture, plan) = a_deferred_origin_plan("deferred-origin-published-before-write");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path = folder.path().join(OWN);
    let mut replacement: OriginCleanupRecord = an_owed_record();
    replacement.clone_guid = Some(guid(ANOTHER_GUID));
    let replacement_bytes: Vec<u8> = replacement.encode().expect("the replacement encodes");
    let fired: Cell<bool> = Cell::new(false);
    AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(move || {
            if fired.get() {
                return Ok(());
            }
            fired.set(true);
            folder
                .publish(&replacement)
                .expect("the concurrent writer publishes its record");
            return Ok(());
        }));
    });
    let pool: VisiblePool = VisiblePool::free();
    let device: OneOriginDestroy = OneOriginDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let outcome: OriginCleanupDone = attempt_the_origin_cleanup_now_with(
        fixture.common(),
        &plan,
        || return Ok(pool),
        &device,
        DEFERRED_NOW,
    );
    AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| *hook.borrow_mut() = None);
    assert!(
        matches!(outcome, OriginCleanupDone::NoRecord { .. }),
        "the concurrent record is left for its own owner: {outcome:?}"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the concurrent record remains"),
        replacement_bytes,
        "the deferred cleanup did not overwrite the concurrent record"
    );
    assert!(
        device.sent.borrow().is_empty(),
        "the origin snapshot was not destroyed"
    );
    assert!(device.present.get(), "the origin snapshot remains");
}

/// A pending lookup holding the record's claim keeps the deferred cleanup from attempting it.
#[test]
fn a_pending_lookup_holding_the_record_keeps_the_deferred_cleanup_from_attempting_it() {
    let (fixture, plan) = a_deferred_origin_plan("deferred-origin-locked");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let holder: std::fs::File =
        std::fs::File::open(path.as_path()).expect("the lookup opens the record");
    holder
        .try_lock()
        .expect("the pending lookup holds this record's inode");
    let pool: VisiblePool = VisiblePool::free();
    let device: OneOriginDestroy = OneOriginDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let outcome: OriginCleanupDone = attempt_the_origin_cleanup_now_with(
        fixture.common(),
        &plan,
        || return Ok(pool),
        &device,
        DEFERRED_NOW,
    );
    drop(holder);
    assert!(
        matches!(outcome, OriginCleanupDone::NoRecord { .. }),
        "the claimed record is left to its own writer: {outcome:?}"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the claimed record stands"),
        record_bytes,
        "the deferred cleanup did not remove the record another lookup holds"
    );
    assert!(
        device.sent.borrow().is_empty(),
        "the origin snapshot was not destroyed"
    );
    assert!(device.present.get(), "the origin snapshot remains");
}

/// A replacement published during a finished deferred attempt is kept.
#[test]
fn the_deferred_cleanup_does_not_remove_a_replacement_published_during_a_finished_attempt() {
    let (fixture, plan) = a_deferred_origin_plan("deferred-origin-replacement-finished");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
    let replacement: OriginCleanupRecord = an_owed_record().blocked(
        CleanupBlock {
            reason: BlockReason::Dependency,
            errno: 0,
            clones: 2,
            holds: 0,
        },
        DEFERRED_NOW,
    );
    let replacement_bytes: Vec<u8> = replacement.encode().expect("the replacement encodes");
    let pool: VisiblePool = VisiblePool::free();
    let device: OneOriginDestroy = OneOriginDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let writer = || {
        folder
            .remove(OWN)
            .expect("the concurrent writer retires the old record");
        folder
            .publish(&replacement)
            .expect("the concurrent writer publishes its replacement");
    };
    let fired: Cell<bool> = Cell::new(false);
    let reads = AWriterDuringTheDeferredOriginAttempt {
        inner: &pool,
        action: &writer,
        fired: &fired,
    };
    let outcome: OriginCleanupDone = attempt_the_origin_cleanup_now_with(
        fixture.common(),
        &plan,
        || return Ok(reads),
        &device,
        DEFERRED_NOW,
    );
    assert!(
        matches!(outcome, OriginCleanupDone::Finished { .. }),
        "the current slot's origin cleanup still reports its own finished choice: {outcome:?}"
    );
    assert!(
        fired.get(),
        "the concurrent writer ran during the origin attempt"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the replacement stands"),
        replacement_bytes,
        "the deferred cleanup left the replacement it did not acquire"
    );
    assert!(!device.present.get(), "the origin snapshot was destroyed");
}

/// A retired or replaced record stays as the other writer left it after a blocked deferred attempt.
#[test]
fn the_deferred_cleanup_keeps_a_retired_or_replaced_record_after_a_blocked_attempt() {
    for (case, replacement) in [
        ("retired", None),
        (
            "replaced",
            Some(an_owed_record().blocked(
                CleanupBlock {
                    reason: BlockReason::Deferred,
                    errno: 0,
                    clones: 2,
                    holds: 1,
                },
                DEFERRED_NOW,
            )),
        ),
    ] {
        let (fixture, plan) =
            a_deferred_origin_plan(format!("deferred-origin-blocked-{case}").as_str());
        let folder: CleanupFolder =
            CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
        let path = folder
            .publish(&an_owed_record())
            .expect("the origin cleanup record stands");
        let replacement_bytes: Option<Vec<u8>> = replacement
            .as_ref()
            .map(|held| return held.encode().expect("the replacement encodes"));
        let pool: VisiblePool = VisiblePool::pinned();
        let device: OneOriginDestroy = OneOriginDestroy {
            present: Rc::clone(&pool.present),
            sent: RefCell::new(Vec::new()),
        };
        let writer = || {
            folder
                .remove(OWN)
                .expect("the concurrent writer retires the old record");
            if let Some(next) = replacement.as_ref() {
                folder
                    .publish(next)
                    .expect("the concurrent writer publishes its replacement");
            }
        };
        let fired: Cell<bool> = Cell::new(false);
        let reads = AWriterDuringTheDeferredOriginAttempt {
            inner: &pool,
            action: &writer,
            fired: &fired,
        };
        let outcome: OriginCleanupDone = attempt_the_origin_cleanup_now_with(
            fixture.common(),
            &plan,
            || return Ok(reads),
            &device,
            DEFERRED_NOW,
        );
        assert!(
            matches!(
                outcome,
                OriginCleanupDone::Blocked {
                    line: None,
                    ..
                }
            ),
            "{case}: the current slot reports its own blocked choice without a line for a record it did not publish: {outcome:?}"
        );
        assert!(
            fired.get(),
            "{case}: the concurrent writer ran during the origin attempt"
        );
        match replacement_bytes {
            Some(bytes) => assert_eq!(
                std::fs::read(path.as_path()).expect("{case}: the replacement stands"),
                bytes,
                "{case}: the deferred cleanup left the replacement it did not acquire"
            ),
            None => assert!(
                std::fs::symlink_metadata(path.as_path()).is_err(),
                "{case}: the deferred cleanup left the retired record absent"
            ),
        }
        assert!(
            device.sent.borrow().is_empty(),
            "{case}: the snapshot was blocked"
        );
        assert!(device.present.get(), "{case}: the origin snapshot remains");
    }
}

/// A finished report carries the lines for the origin outcome it is given.
fn a_finished_report_with(origin: OriginCleanupDone) -> TheRemovalDone {
    return TheRemovalDone {
        slot: String::from("fix-flaky-test"),
        dataset: String::from(CLONE),
        destroyed: Vec::new(),
        bookmarks: Vec::new(),
        remaining: Vec::new(),
        head: HeadWord::Gone,
        holder_reads_unfinished: 0,
        origin,
        settle: SettleAnswer {
            wrote_the_lost_lock: false,
            released_the_lock: true,
            removed_the_registration: true,
            removed_the_underlay: true,
            lines: Vec::new(),
        },
        records: RecordsGone {
            files: Vec::new(),
            plan_removed: true,
            folder_removed: true,
        },
        claim: ClaimEnd::Released,
        forced: ForcedActs::nothing(),
        plan_path: std::path::PathBuf::from("/unused/plan"),
        requests: Vec::new(),
    };
}

/// A deferred cleanup whose destroyed origin loses its record keeps the destruction line.
#[test]
fn the_deferred_cleanup_keeps_a_destruction_line_when_removing_its_record_fails() {
    let (fixture, plan) = a_deferred_origin_plan("deferred-origin-destroyed-record-fails");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let pool: VisiblePool = VisiblePool::free();
    let device: OneOriginDestroy = OneOriginDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let change: std::path::PathBuf = path.clone();
    let writer = || {
        std::fs::set_permissions(
            change.as_path(),
            std::fs::Permissions::from_mode(A_RECORD_MODE_THE_READER_REFUSES),
        )
        .expect("the record's mode changes during the origin attempt");
    };
    let fired: Cell<bool> = Cell::new(false);
    let reads = AWriterDuringTheDeferredOriginAttempt {
        inner: &pool,
        action: &writer,
        fired: &fired,
    };
    let outcome: OriginCleanupDone = attempt_the_origin_cleanup_now_with(
        fixture.common(),
        &plan,
        || return Ok(reads),
        &device,
        DEFERRED_NOW,
    );
    assert!(fired.get(), "the action ran during the origin attempt");
    let full_name: String = the_full_name();
    let destruction: String = line_of_a_destruction(full_name.as_str());
    assert!(
        matches!(
            &outcome,
            OriginCleanupDone::Finished {
                snapshot: Some(snapshot),
                line: Some(line),
                ..
            } if snapshot == &full_name && line == &destruction
        ),
        "the deferred outcome keeps its destruction line: {outcome:?}"
    );
    let text: String = a_finished_report_with(outcome).text();
    assert!(text.contains(destruction.as_str()), "{text}");
    assert!(text.contains("could not be removed"), "{text}");
    assert!(text.contains(path.display().to_string().as_str()), "{text}");
    let refusal: String = format!(
        "not-this-accounts on `file`: mode {:04o}",
        A_RECORD_MODE_THE_READER_REFUSES
    );
    assert!(text.contains(refusal.as_str()), "{text}");
    let lower: String = text.to_ascii_lowercase();
    assert!(!lower.contains("nothing was destroyed"), "{text}");
    assert!(!text.contains("could not be read"), "{text}");
    assert!(!device.present.get(), "the origin snapshot was destroyed");
    assert_eq!(
        std::fs::read(path.as_path()).expect("the record remains"),
        record_bytes
    );
}

/// A deferred cleanup with an absent origin reports that absence without a destruction line.
#[test]
fn the_deferred_cleanup_reports_an_absent_snapshot_when_removing_its_record_fails() {
    let (fixture, plan) = a_deferred_origin_plan("deferred-origin-absent-record-fails");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let pool: VisiblePool = VisiblePool {
        present: Rc::new(Cell::new(false)),
        ..VisiblePool::free()
    };
    let device: OneOriginDestroy = OneOriginDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let change: std::path::PathBuf = path.clone();
    let writer = || {
        std::fs::set_permissions(
            change.as_path(),
            std::fs::Permissions::from_mode(A_RECORD_MODE_THE_READER_REFUSES),
        )
        .expect("the record's mode changes during the origin attempt");
    };
    let fired: Cell<bool> = Cell::new(false);
    let reads = AWriterDuringTheDeferredOriginAttempt {
        inner: &pool,
        action: &writer,
        fired: &fired,
    };
    let outcome: OriginCleanupDone = attempt_the_origin_cleanup_now_with(
        fixture.common(),
        &plan,
        || return Ok(reads),
        &device,
        DEFERRED_NOW,
    );
    assert!(fired.get(), "the action ran during the origin attempt");
    assert!(
        matches!(
            &outcome,
            OriginCleanupDone::Finished {
                snapshot: None,
                line: None,
                ..
            }
        ),
        "the deferred outcome reports the absent snapshot without a destruction line: {outcome:?}"
    );
    let full_name: String = the_full_name();
    let destruction: String = line_of_a_destruction(full_name.as_str());
    let text: String = a_finished_report_with(outcome).text();
    assert!(text.contains("already absent"), "{text}");
    assert!(text.contains("could not be removed"), "{text}");
    assert!(text.contains(path.display().to_string().as_str()), "{text}");
    let refusal: String = format!(
        "not-this-accounts on `file`: mode {:04o}",
        A_RECORD_MODE_THE_READER_REFUSES
    );
    assert!(text.contains(refusal.as_str()), "{text}");
    assert!(!text.contains(destruction.as_str()), "{text}");
    assert!(
        !text.to_ascii_lowercase().contains("nothing was destroyed"),
        "{text}"
    );
    assert!(!text.contains("could not be read"), "{text}");
    assert!(
        device.sent.borrow().is_empty(),
        "no destroy request was sent"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the record remains"),
        record_bytes
    );
}

/// A failed blocked-record rewrite keeps the true blocked outcome.
#[test]
fn the_deferred_cleanup_reports_a_record_write_that_fails() {
    let (fixture, plan) = a_deferred_origin_plan("deferred-origin-write-failure");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let pool: VisiblePool = VisiblePool::pinned();
    let device: OneOriginDestroy = OneOriginDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(|| {
            return Err(std::io::Error::other("the disk refused the write"));
        }));
    });
    let outcome: OriginCleanupDone = attempt_the_origin_cleanup_now_with(
        fixture.common(),
        &plan,
        || return Ok(pool),
        &device,
        DEFERRED_NOW,
    );
    AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| *hook.borrow_mut() = None);
    assert!(
        matches!(&outcome, OriginCleanupDone::Blocked { .. }),
        "the failed blocked-record write keeps the blocked outcome: {outcome:?}"
    );
    let text: String = a_finished_report_with(outcome).text();
    assert!(text.contains("still pinned"), "{text}");
    assert!(
        text.contains("1 clone(s) and 0 hold(s) pin the snapshot"),
        "{text}"
    );
    assert!(text.contains("could not be written"), "{text}");
    assert!(text.contains(path.display().to_string().as_str()), "{text}");
    assert!(
        text.contains("the disk refused the write"),
        "the failure keeps the writer's own reason: {text}"
    );
    assert!(
        !text.to_ascii_lowercase().contains("nothing was destroyed"),
        "{text}"
    );
    assert!(!text.contains("could not be read"), "{text}");
    assert!(
        device.sent.borrow().is_empty(),
        "the snapshot stayed blocked"
    );
    assert!(device.present.get(), "the origin snapshot remains");
    assert_eq!(
        std::fs::read(path.as_path()).expect("the record remains"),
        record_bytes
    );
}

/// A malformed or incomplete standing record is reported and left byte for byte.
#[test]
fn the_deferred_cleanup_refuses_a_malformed_or_incomplete_record_and_leaves_it() {
    let other: String = String::from("git-worktree-clone-origin-00112233445566778899aabbccddeeff");
    let missing_key: Vec<u8> = the_bytes()
        .lines()
        .filter(|line| return !line.starts_with("originSnapshotGuid="))
        .map(|line| return format!("{line}\n"))
        .collect::<String>()
        .into_bytes();
    let mut mismatched: OriginCleanupRecord = an_owed_record();
    mismatched.origin_snapshot = other;
    let mismatched_bytes: Vec<u8> = mismatched.encode().expect("the mismatched record encodes");
    let cases: [(&str, Vec<u8>); 3] = [
        ("malformed", b"not a record\n".to_vec()),
        ("missing-key", missing_key),
        ("name-mismatch", mismatched_bytes),
    ];
    for (case, bytes) in cases {
        let (fixture, plan) =
            a_deferred_origin_plan(format!("deferred-origin-refused-{case}").as_str());
        let folder: CleanupFolder =
            CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
        let path = folder.path().join(OWN);
        folder
            .publish(&an_owed_record())
            .expect("the record is written");
        std::fs::write(path.as_path(), bytes.as_slice()).expect("the record is rewritten");
        std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o600))
            .expect("the rewritten record has the private mode");
        let pool: VisiblePool = VisiblePool::free();
        let device: OneOriginDestroy = OneOriginDestroy {
            present: Rc::clone(&pool.present),
            sent: RefCell::new(Vec::new()),
        };
        let outcome: OriginCleanupDone = attempt_the_origin_cleanup_now_with(
            fixture.common(),
            &plan,
            || return Ok(pool),
            &device,
            DEFERRED_NOW,
        );
        assert!(
            matches!(outcome, OriginCleanupDone::Unreadable { .. }),
            "{case}: the bad record is refused: {outcome:?}"
        );
        assert_eq!(
            std::fs::read(path.as_path()).expect("{case}: the record is left"),
            bytes,
            "{case}: the record is unchanged"
        );
        assert!(
            device.sent.borrow().is_empty(),
            "{case}: nothing was attempted"
        );
        assert!(device.present.get(), "{case}: the origin snapshot remains");
    }
}
