//! What:
//!  The pool questions and acts one proof-refused settle asks,
//!  named so a control answers them with the package's scripted pool.
//! Why:
//!  The settle reads the clone's identity,
//!  proves the clone's tree,
//!  lists the clone's own snapshots,
//!  destroys those snapshots and then the clone and origin snapshot.
//!  Every one is a seam:
//!  the release answers with this machine's typed ZFS device and the add's own proof,
//!  and a control puts the clone in the state found on 2026-12-23 without a pool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface SettlingClonePool {
//!   cloneAtName(name): { guid; createtxg; origin } | null;
//!   proveTheCloneHoldsOnlyTheAddsChanges(request): void;
//!   listedSnapshots(clone): Array<{ name; createtxg }>;
//!   destroySnapshots(pool, names): void;
//!   destroyClone(record): void;
//!   destroyOriginSnapshot(record): void;
//! }
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::Path;

/// What:
///  What the clone's name answers on the pool right now.
/// Why:
///  The settle compares every family fact with the binding before it proves or destroys,
///  so another dataset at the recorded name is refused rather than destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CloneAtName = { guid; createtxg; origin };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CloneAtName {
    /// The live GUID.
    pub(crate) guid: DatasetGuid,
    /// The live creation transaction group.
    pub(crate) createtxg: u64,
    /// The snapshot the clone came from.
    pub(crate) origin: String,
}

/// What:
///  One snapshot the pool lists under the clone.
/// Why:
///  The creation transaction group says whether the snapshot is the clone's own
///  or inherited from the history the clone came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedSnapshot = { name; createtxg };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ListedSnapshot {
    /// The snapshot's name without the dataset prefix.
    pub(crate) name: String,
    /// The transaction group that created it.
    pub(crate) createtxg: u64,
}

/// What:
///  Where and what the proof reads.
/// Why:
///  The proof reads the binding,
///  the fill proof,
///  the slot path and the mounting device,
///  and all of them travel as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSettleProofRequest = { commonDir; home; slot; record; baseline };
/// ```
pub(crate) struct TheSettleProofRequest<'a> {
    /// The repository's common Git directory.
    pub(crate) common_dir: &'a Path,
    /// The wrapper's clone record home.
    pub(crate) home: &'a Path,
    /// The slot name.
    pub(crate) slot: &'a str,
    /// The binding that names the clone.
    pub(crate) record: &'a BindingRecord,
    /// The tree digest the settle marker recorded,
    /// when it holds one.
    pub(crate) baseline: Option<&'a str>,
}

/// What:
///  The pool side of one proof-refused settle.
/// Why:
///  A control answers each question without opening a device,
///  and the release carries the add's own proof and identity checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface SettlingClonePool {
///   cloneAtName(name: string): CloneAtName | null;
///   proveTheCloneHoldsOnlyTheAddsChanges(request: TheSettleProofRequest): void;
///   listedSnapshots(clone: string): ListedSnapshot[];
///   destroySnapshots(pool: string, names: string[]): void;
///   destroyClone(record: BindingRecord): void;
///   destroyOriginSnapshot(record: BindingRecord): void;
/// }
/// ```
pub(crate) trait SettlingClonePool {
    /// What the clone's name answers,
    /// or nothing when the name is absent.
    ///
    /// # Errors
    /// The pool refused the read.
    fn clone_at_name(
        &self,
        name: &str,
    ) -> Result<Option<CloneAtName>, String>;

    /// Prove that the clone's tree holds only what the add wrote,
    /// mounting it first when it is unmounted.
    ///
    /// # Errors
    /// The proof refused,
    /// naming what is missing or different.
    fn prove_the_clone_holds_only_the_adds_changes(
        &self,
        request: TheSettleProofRequest<'_>,
    ) -> Result<(), String>;

    /// Every snapshot the pool lists under the clone.
    ///
    /// # Errors
    /// The pool refused the listing.
    fn listed_snapshots(
        &self,
        clone: &str,
    ) -> Result<Vec<ListedSnapshot>, String>;

    /// Destroy these snapshots of one pool,
    /// by the names the pool listed.
    ///
    /// # Errors
    /// The pool refused the destroy.
    fn destroy_snapshots(
        &self,
        pool: &str,
        names: &[String],
    ) -> Result<(), String>;

    /// Destroy the clone the record names,
    /// after checking its recorded identity.
    ///
    /// # Errors
    /// The clone answers another identity or the pool refused.
    fn destroy_clone(
        &self,
        record: &BindingRecord,
    ) -> Result<(), String>;

    /// Destroy the origin snapshot the record names,
    /// after checking its identity.
    ///
    /// # Errors
    /// The snapshot answers another identity or the pool refused.
    fn destroy_origin_snapshot(
        &self,
        record: &BindingRecord,
    ) -> Result<(), String>;

    /// Destroy the origin snapshot of a clone an add gave up,
    /// whose records are filed under `key` in `home`:
    /// a second copy a killed comparison left there is removed first,
    /// because it keeps the snapshot.
    ///
    /// # Errors
    /// The second copy cannot be removed,
    /// or the snapshot cannot be destroyed.
    fn destroy_the_origin_snapshot_of_a_given_up_clone(
        &self,
        _home: &Path,
        _key: &str,
        record: &BindingRecord,
    ) -> Result<(), String> {
        // A pool a control answers keeps no second copy.
        return self.destroy_origin_snapshot(record);
    }
}
