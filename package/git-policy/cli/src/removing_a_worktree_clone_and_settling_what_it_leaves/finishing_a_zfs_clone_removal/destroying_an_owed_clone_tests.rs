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

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_owed_clone_destroyer::{
    OwedCloneDevice,
    OwedDestruction,
    destroy_an_owed_clone_with,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_fixtures::a_plan_for;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    POOL,
    RemovalFixture,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::request_budget::the_removals_request_budget;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_plan::plan_requests;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_destroy_request::encoded_request_bytes;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    DeviceError,
    NvList,
};
use std::cell::{
    Cell,
    RefCell,
};
use std::rc::Rc;

/// The fake device writes every snapshot request's names and the head destroy to this log.
struct FakeDevice {
    /// Every snapshot name and creation transaction group the clone lists.
    listed: Vec<(String, u64)>,
    /// The snapshot destroy requests,
    /// in order.
    destroyed_snaps: RefCell<Vec<Vec<String>>>,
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
        if dataset == CLONE && !self.head_destroyed.get() {
            return Ok(DatasetIdentity {
                stats: the_stats(CLONE_GUID, false, CLONE_CREATETXG, 0, ""),
                properties: NvList::new(),
            });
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
        destroyed_snaps: RefCell::new(Vec::new()),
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
    let two_bytes: usize = encoded_request_bytes(POOL, &[sample, another])
        .expect("the two-name request encodes");
    let per_name_bytes: usize = two_bytes - one_bytes;
    let count: usize = (budget.input_bytes() * 2) / per_name_bytes + 2;
    let mut listed: Vec<(String, u64)> = Vec::new();
    for index in 0..count {
        listed.push((
            format!("{CLONE}@autosnap-{index:04}"),
            CLONE_CREATETXG + 1,
        ));
    }
    let names: Vec<String> = listed
        .iter()
        .map(|(name, _)| return name.clone())
        .collect();
    let expected = plan_requests(POOL, names.as_slice(), budget).expect("the split plans");
    assert!(
        expected.chunks().len() > 1,
        "the control's set needs more than one request"
    );
    let head_destroyed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let device: FakeDevice = FakeDevice {
        listed,
        destroyed_snaps: RefCell::new(Vec::new()),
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
        let size: usize = encoded_request_bytes(POOL, chunk.as_slice())
            .expect("each planned chunk encodes");
        assert!(
            size <= budget.input_bytes(),
            "each request fits the removal budget"
        );
    }
    assert!(head_destroyed.get(), "the head destroy is sent after the chunks");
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
        destroyed_snaps: RefCell::new(Vec::new()),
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
