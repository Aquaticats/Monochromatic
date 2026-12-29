//! What:
//!  Everything one whole removal drives,
//!  as named seams:
//!  the entry,
//!  the pool reads,
//!  the unmount,
//!  the clock,
//!  the two readers,
//!  the two devices,
//!  the holder scan,
//!  the settle,
//!  the forced arm,
//!  the byte budget and the moment.
//! Why:
//!  A control answers each seam without a pool,
//!  a namespace or a repository,
//!  and the batch reads and writes through one device,
//!  the head through another,
//!  the holder scan through a third,
//!  and the settle through a fourth,
//!  so a control can make any one of them refuse and leave the rest real.
//!  The value holds the seams alone:
//!  the order that drives them is `removal_completion.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Completion = { entry; reads; unmount; clock; check; probe; snapshots; head; holders; settle; budget; now; force; forcedArm };
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::FreshHolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::CompareCloneCleanup;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::RemovalClock;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_head_destroy::DatasetDestroyDevice;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::RegistrationSettle;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::TheRemovalCancelling;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::request_budget::RequestBudget;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
/// What:
///  Everything one whole removal drives,
///  as named seams so a control answers each without a pool,
/// a namespace or a repository.
/// Why:
///  The batch reads and writes through one device,
///  the head through another,
///  the holder scan through a third,
///  and the settle through a fourth,
///  so a control can make any one of them refuse and leave the rest real.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Completion = { entry; reads; unmount; clock; check; probe; snapshots; head; holders; settle; budget; now };
/// ```
pub struct RemovalCompletion<'a> {
    /// The repository and slot this removal is about.
    pub entry: &'a RemovalEntry<'a>,
    /// The pool reads the proofs make.
    pub reads:
        &'a dyn crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads,
    /// The request that takes the clone's mount down.
    pub unmount: &'a dyn RemovalUnmount,
    /// The folder that request's handler binds,
    /// which the wrapper makes before it asks.
    pub staging: &'a dyn RemovalStagingFolder,
    /// The process facts a new plan or an amendment records.
    pub clock: &'a dyn RemovalClock,
    /// The reader the deferred-origin checks read through.
    pub check: &'a dyn DatasetReader,
    /// The reader the absence proofs and the live intent read through.
    pub probe: &'a dyn DatasetReader,
    /// The device the snapshot requests go to.
    pub snapshots: &'a dyn SnapshotDestroyDevice,
    /// The device the head destroy goes to.
    pub head: &'a dyn DatasetDestroyDevice,
    /// The fresh all-namespace scan each destroy is preceded by.
    pub holders: &'a dyn FreshHolderScan,
    /// The cleanup of the comparison clone a proof left behind,
    /// called under the slot's claim before any unmount or destroy.
    pub(crate) compare_clone_cleanup: &'a dyn CompareCloneCleanup,
    /// The Git settle.
    pub settle: &'a dyn RegistrationSettle,
    /// The answer a holder-stopped removal asks to put the clone back,
    /// and nothing for a control that is not about a stop point.
    pub cancelling: Option<&'a dyn TheRemovalCancelling>,
    /// The bytes one snapshot request may carry.
    pub budget: RequestBudget,
    /// The moment this run's records and attempts carry.
    pub now: &'a str,
    /// How many forces the command carried,
    /// which decides the refusals this run passes.
    pub force: RemovalForce,
    /// The arm two forces hand the holders a fresh scan saw,
    /// which is the same seam in a release and in a control.
    pub forced_arm: &'a dyn TheHoldersAForceEnds,
    /// The check made after a wait for the claim or for a holder at the unmount,
    /// and nothing for a removal that makes no check.
    pub(crate) after_a_wait: Option<&'a dyn Fn() -> Result<(), String>>,
}
