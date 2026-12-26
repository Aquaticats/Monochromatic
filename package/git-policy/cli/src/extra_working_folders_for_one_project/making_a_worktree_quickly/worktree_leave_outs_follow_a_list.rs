//! What:
//!  The shapes of the route that follows the kept list an earlier add wrote beside its slot's record:
//!  the pool questions it asks,
//!  what following a list answered,
//!  and how many lists it tries and reads before it walks.
//! Why:
//!  The route itself is in `worktree_leave_outs_follow_a_list_route.rs`,
//!  and the pool and the timing record read these shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const followed = followAnEarlierList({ home, to, pool, tree, elapsedMs });
//! // { way: 'list', answer: { kind: 'from-list', ... } } | { way: 'walk', answer: { kind: 'walk', reason } }
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::DifferenceWork;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    SnapshotIdentity,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    DifferenceRefusal,
    DiffRecord,
    ObjectsOfTwoSnapshots,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::LeaveOutAnswer;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_candidates::Candidate;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::KeptList;

/// How many lists an add tries before it walks.
/// Why:
///  a few damaged or gone newest lists should not turn every add into a scan of every record;
/// three covers the latest lists of the usual slots.
pub(crate) const LISTS_TRIED_AT_MOST: usize = 3;

/// How many list files an add reads before it walks.
/// Why:
///  a list passed over for its rules version or tracked-folder digest costs one small read,
///  and an upgrade or a changed tracked set can leave many such lists beside earlier slots;
/// sixty-four covers the latest lists of a usual record folder without scanning every record.
pub(crate) const LISTS_READ_AT_MOST: usize = 64;

/// The pool questions the kept-list route asks.
pub(crate) trait EarlierListPool: ObjectsOfTwoSnapshots {
    /// The earlier snapshot's name when that identity still stands on this checkout's dataset.
    fn snapshot_that_stands(
        &mut self,
        slot: &str,
        snapshot: SnapshotIdentity,
    ) -> Result<Option<String>, String>;

    /// The pool's range records between the two snapshots.
    fn difference_records(
        &mut self,
        earlier: &str,
        later: &str,
    ) -> Result<(Vec<DiffRecord>, DifferenceWork), DifferenceRefusal>;
}

/// What following an earlier list answered,
/// with what the timing record needs.
#[derive(Debug)]
pub(crate) struct Followed {
    /// The leave-outs or the reason the walk must run.
    pub(crate) answer: LeaveOutAnswer,
    /// `list` or `walk`,
    /// the way the leave-outs were chosen.
    pub(crate) way: &'static str,
    /// The slot whose list was used or attempted.
    pub(crate) list_slot: Option<String>,
    /// How old the list used or attempted was,
    /// in milliseconds.
    pub(crate) list_age_ms: Option<u64>,
    /// What the pool's difference cost.
    pub(crate) pool_work: DifferenceWork,
    /// How long the add spent asking the pool,
    /// in milliseconds.
    pub(crate) asking_ms: u64,
    /// One note for the timing record when asking was refused or skipped.
    pub(crate) note: Option<String>,
}

/// What:
///  The earlier snapshot's name when the kept list's snapshot still stands in the pool,
///  or the sentence saying why the list cannot serve this add.
/// Why:
///  A snapshot that no longer stands or cannot be checked answers the walk with a reason naming the kept list and snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const snapshotThatStands = (pool, candidate, list) => pool.snapshotThatStands(candidate.slot, list.snapshot); // throws the walk's reason
/// ```
pub(super) fn the_earlier_snapshot_that_stands(
    pool: &mut dyn EarlierListPool,
    candidate: &Candidate,
    list: &KeptList,
) -> Result<String, String> {
    return match pool.snapshot_that_stands(candidate.slot.as_str(), list.snapshot) {
        Ok(Some(name)) => Ok(name),
        Ok(None) => Err(format!(
            "the snapshot {} at transaction group {} of the kept list in {} no longer stands",
            list.snapshot.guid,
            list.snapshot.creation_txg,
            candidate.path.display()
        )),
        Err(reason) => Err(format!(
            "the snapshot of the kept list in {} cannot be checked ({reason})",
            candidate.path.display()
        )),
    };
}

/// Controls stay out of the released executable.
#[cfg(test)]
#[path = "worktree_leave_outs_follow_a_list_tests.rs"]
mod tests;
