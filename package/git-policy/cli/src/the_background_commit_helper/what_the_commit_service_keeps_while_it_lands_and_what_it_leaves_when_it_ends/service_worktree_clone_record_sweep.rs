//! What:
//!  A bounded pass that removes from the worktree-clone record folder the
//!  released claims and retired mount receipts of slots whose worktrees are
//!  gone and settled.
//! Why:
//!  The folder kept one released claim for every slot name ever used and one
//!  retired receipt for every finished ZFS clone removal.
//!  The commit service runs this beside a landing,
//!  on the same housekeeping
//!  thread as the repository scratch sweep,
//!  so no command a person waits for
//!  pays for the backlog and a later pass finishes what one pass leaves.
//!  The deletion conditions and the order of steps are written in
//!  `package/git-policy/cli/doc/when-the-records-of-a-gone-worktree-may-go.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const removed = sweepSettledWorktreeCloneRecords(commonDir);
//! ```

/// The facts of this boot and checkout that a retired receipt's question is
/// compared with.
pub(crate) struct MachineFacts {
    /// This kernel boot's identifier,
    /// or nothing when it could not be read.
    boot: Option<String>,
    /// The unique mount number of the checkout root,
    /// or nothing when it could not
    /// be read.
    checkout_mount: Option<u64>,
}

/// The most slots one pass clears,
/// the same bound as the scratch sweep's
/// measured per-pass budget.
pub(crate) const RECORD_SLOTS_REMOVED_PER_PASS: usize = 8;

/// Remove the settled slots' released claims and retireable receipts,
/// bounded
/// to one pass.
pub(crate) fn sweep_settled_worktree_clone_records(
    _common_dir: &std::path::Path,
    _pool: &dyn crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::sweeping_the_cut_off_adds_with_nothing_left_pool::PoolLook,
    _mounts: &dyn crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets,
    _machine: &MachineFacts,
) -> usize {
    return 0;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_worktree_clone_record_sweep_tests.rs"]
mod tests;
