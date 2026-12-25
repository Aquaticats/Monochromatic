//! What:
//!  Controls for when the pool's answers date a clone's files and when they do not.
//! Why:
//!  The second this answers lets a removal take files,
//!  so every answer about another object,
//!  and every disagreement of the clocks,
//!  has to answer nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(secondTheOriginSnapshotWasTaken(pool, binding, registered, now)).toBe(taken);
//! ```

use super::second_the_origin_snapshot_was_taken;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::the_stats;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    NvList,
};
use std::path::Path;

/// The second the fixture's snapshot says it was taken.
const TAKEN: i64 = 1_800_000_000;

/// The second the fixture's add finished.
const FINISHED: i64 = TAKEN + 5;

/// The second of the look.
const NOW: i64 = TAKEN + 3600;

/// What the fixture's pool says of the clone and of the snapshot,
/// each of which a control can break.
struct Pool {
    binding: BindingRecord,
    clone_guid: u64,
    clone_origin: String,
    origin_guid: u64,
    creation: Option<i64>,
    answers: bool,
}

fn number(guid: Option<DatasetGuid>) -> u64 {
    return guid
        .expect("the fixture records the GUID")
        .file_name()
        .parse()
        .expect("a GUID is a number");
}

fn pool() -> Pool {
    let binding: BindingRecord = record_naming(
        Phase::Filled,
        Path::new("/fixture/slot"),
        Path::new("/fixture/.git/worktrees/slot"),
        None,
    );
    return Pool {
        clone_guid: number(binding.clone_guid),
        clone_origin: binding.origin_snapshot.clone(),
        origin_guid: number(binding.origin_snapshot_guid),
        creation: Some(TAKEN),
        answers: true,
        binding,
    };
}

impl RemovalPoolReads for Pool {
    fn pool_guid(
        &self,
        pool: &str,
    ) -> Result<DatasetGuid, String> {
        return Err(format!("the control asks no pool GUID of {pool}"));
    }

    fn identity(
        &self,
        name: &str,
    ) -> Result<DatasetIdentity, String> {
        if !self.answers {
            return Err(format!("{name} does not answer the pool"));
        }
        if name == self.binding.clone_dataset {
            return Ok(DatasetIdentity {
                stats: the_stats(self.clone_guid, false, 2, 0, self.clone_origin.as_str()),
                properties: NvList::new(),
            });
        }
        assert_eq!(
            name, self.binding.origin_snapshot,
            "no other object is asked"
        );
        let mut properties: NvList = NvList::new();
        if let Some(creation) = self.creation {
            let mut property: NvList = NvList::new();
            property.add_u64("value", u64::try_from(creation).expect("a time after 1970"));
            properties.add_nvlist("creation", property);
        }
        return Ok(DatasetIdentity {
            stats: the_stats(self.origin_guid, true, 1, 1, ""),
            properties,
        });
    }

    fn snapshots_of(
        &self,
        dataset: &str,
        _dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return Err(format!("the control lists nothing of {dataset}"));
    }

    fn bookmarks_of(
        &self,
        dataset: &str,
        _dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return Err(format!("the control lists nothing of {dataset}"));
    }
}

fn answer(pool: &Pool) -> Result<i64, String> {
    return second_the_origin_snapshot_was_taken(pool, &pool.binding, FINISHED, NOW);
}

fn refused(
    pool: &Pool,
    words: &str,
) {
    let found: Result<i64, String> = answer(pool);
    assert!(
        matches!(&found, Err(reason) if reason.contains(words)),
        "{found:?}"
    );
}

#[test]
fn the_recorded_clone_and_snapshot_answer_the_second_it_was_taken() {
    assert_eq!(answer(&pool()), Ok(TAKEN));
}

#[test]
fn a_pool_that_does_not_answer_dates_nothing() {
    let mut broken: Pool = pool();
    broken.answers = false;
    refused(&broken, "does not answer the pool");
}

#[test]
fn another_dataset_under_the_clones_name_dates_nothing() {
    let mut broken: Pool = pool();
    broken.clone_guid += 1;
    refused(&broken, "is not the clone the add made");
}

#[test]
fn a_clone_of_another_snapshot_dates_nothing() {
    let mut broken: Pool = pool();
    broken.clone_origin = String::from("tank/other@later");
    refused(&broken, "does not name the add's snapshot as its origin");
}

#[test]
fn another_snapshot_under_the_recorded_name_dates_nothing() {
    let mut broken: Pool = pool();
    broken.origin_guid += 1;
    refused(&broken, "is not the one the add took");
}

#[test]
fn a_snapshot_without_a_creation_time_dates_nothing() {
    let mut broken: Pool = pool();
    broken.creation = None;
    refused(&broken, "does not say when");
}

#[test]
fn a_creation_time_in_the_future_dates_nothing() {
    let mut broken: Pool = pool();
    broken.creation = Some(NOW + 1);
    refused(&broken, "later than now");
}

#[test]
fn a_creation_time_after_the_add_finished_dates_nothing() {
    let mut broken: Pool = pool();
    broken.creation = Some(FINISHED + 1);
    refused(&broken, "after the add had finished");
}
