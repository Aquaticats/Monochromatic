//! What:
//!  The live ZFS pool behind the kept-list route:
//!  checking that an earlier list's snapshot still stands on this checkout's dataset
//!  and opening the pair of snapshots for its difference request.
//! Why:
//!  The earlier snapshot's name lives in its slot's binding record,
//!  and the pool proves both its identity and its dataset,
//!  so a list from another dataset or a destroyed snapshot is never followed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pool = new LiveEarlierListPool(device, home, checkoutDataset);
//! pool.snapshotThatStands(slot, snapshot); // name | undefined
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::DifferenceWork;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::SnapshotIdentity;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_changes::{
    LiveTwoSnapshots,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    DifferenceRefusal,
    DiffRecord,
    ObjectsOfTwoSnapshots,
    PoolObjectFacts,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_follow_a_list::EarlierListPool;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    read_binding,
};
use std::path::Path;

/// The live pool behind the kept-list route,
/// reading one slot's binding to name the earlier snapshot it checks.
pub(crate) struct LiveEarlierListPool<'a> {
    /// The pool device the add already opened behind its gate.
    device: &'a OpenedDevice,
    /// The wrapper's record home,
    /// where each slot's binding stands.
    home: &'a Path,
    /// The checkout dataset the earlier snapshot must belong to.
    checkout_dataset: &'a str,
    /// The open pair of snapshots while one candidate is being asked about.
    live: Option<LiveTwoSnapshots>,
}

impl<'a> LiveEarlierListPool<'a> {
    /// A pool for one add's list route.
    pub(crate) fn new(
        device: &'a OpenedDevice,
        home: &'a Path,
        checkout_dataset: &'a str,
    ) -> LiveEarlierListPool<'a> {
        return LiveEarlierListPool {
            device,
            home,
            checkout_dataset,
            live: None,
        };
    }
}

impl EarlierListPool for LiveEarlierListPool<'_> {
    fn snapshot_that_stands(
        &mut self,
        slot: &str,
        snapshot: SnapshotIdentity,
    ) -> Result<Option<String>, String> {
        let record = match read_binding(self.home, slot) {
            Ok(record) => record,
            Err(RecordRefusalAtTheFile::Missing) => return Ok(None),
            Err(_refusal) => return Ok(None),
        };
        let snapshot_guid_matches: bool = match record.origin_snapshot_guid {
            Some(guid) => guid.value() == snapshot.guid,
            None => false,
        };
        if !snapshot_guid_matches || record.origin_snapshot_createtxg != Some(snapshot.creation_txg)
        {
            return Ok(None);
        }
        let on_dataset: bool = record.origin_dataset.as_deref() == Some(self.checkout_dataset)
            || record
                .origin_snapshot
                .starts_with(format!("{}@", self.checkout_dataset).as_str());
        if !on_dataset {
            return Ok(None);
        }
        let live = match self.device.identity_of(record.origin_snapshot.as_str()) {
            Ok(found) => found,
            Err(_gone) => return Ok(None),
        };
        if live.guid.value() != snapshot.guid || live.createtxg != snapshot.creation_txg {
            return Ok(None);
        }
        return Ok(Some(record.origin_snapshot));
    }

    fn difference_records(
        &mut self,
        earlier: &str,
        later: &str,
    ) -> Result<(Vec<DiffRecord>, DifferenceWork), DifferenceRefusal> {
        let live: LiveTwoSnapshots = match LiveTwoSnapshots::open(earlier, later) {
            Ok(open) => open,
            Err(said) => return Err(DifferenceRefusal::Other(said)),
        };
        let answer = live.difference_records_detailed();
        self.live = Some(live);
        return answer;
    }
}

impl ObjectsOfTwoSnapshots for LiveEarlierListPool<'_> {
    fn facts(
        &mut self,
        later: bool,
        object: u64,
    ) -> Result<Option<PoolObjectFacts>, String> {
        let Some(live) = self.live.as_mut() else {
            return Err(String::from(
                "no snapshot pair is open for the kept-list route",
            ));
        };
        return live.facts(later, object);
    }

    fn next_object(
        &mut self,
        later: bool,
        after: u64,
    ) -> Result<Option<u64>, String> {
        let Some(live) = self.live.as_mut() else {
            return Err(String::from(
                "no snapshot pair is open for the kept-list route",
            ));
        };
        return live.next_object(later, after);
    }

    fn facts_many(
        &mut self,
        asks: &[(bool, u64)],
    ) -> Vec<Result<Option<PoolObjectFacts>, String>> {
        let Some(live) = self.live.as_mut() else {
            return asks
                .iter()
                .map(|_| {
                    return Err(String::from(
                        "no snapshot pair is open for the kept-list route",
                    ));
                })
                .collect();
        };
        return live.facts_many(asks);
    }
}
