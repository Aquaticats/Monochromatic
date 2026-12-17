//! What:
//!  The act that destroys a clone whose destruction a removal plan marked owed:
//!  its own snapshots,
//!  its head,
//!  and its origin snapshot cleanup.
//! Why:
//!  The finish pass may not write into a plan and may not open a device itself,
//!  so the act lives behind one seam a control answers and the release answers with this machine's typed ZFS device.
//!  A pool that still says the dataset is busy leaves the plan exactly as it is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = destroyer.destroyTheOwedClone({ commonDir, plan, probe });
//! ```
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;

/// What:
///  What one owed destruction came to.
/// Why:
///  A still-busy pool leaves the record unchanged,
///  a destroyed clone carries what happened to its origin snapshot,
///  and a refusal is one line for a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwedDestruction = 'still-busy' | { kind: 'destroyed'; origin } | { kind: 'refused'; said };
/// ```
pub(crate) enum OwedDestruction {
    /// The pool still says the dataset is busy,
    /// so the record stays as it is.
    StillBusy,
    /// The clone is destroyed and its origin cleanup was attempted.
    Destroyed {
        /// What the origin cleanup attempt did.
        origin: OriginCleanupDone,
    },
    /// The destruction was refused and the record stays.
    Refused {
        /// What refused.
        said: String,
    },
}

/// What:
///  The seam one finish pass destroys an owed clone through.
/// Why:
///  A control reaches the pass's order without a ZFS device,
///  and the live answer opens the typed device only when an owed plan reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface OwedCloneDestroyer { destroyTheOwedClone(request): OwedDestruction }
/// ```
pub(crate) trait OwedCloneDestroyer {
    /// Destroy the clone one owed plan names and attempt its origin cleanup.
    fn destroy_the_owed_clone(
        &self,
        common_dir: &std::path::Path,
        plan: &DestructionPlan,
        probe: &dyn DatasetReader,
    ) -> OwedDestruction;

    /// Watch the processes one scan saw holding the clone and take the plan up
    /// when they end,
    /// on a thread of its own that does not keep the service
    /// alive and wakes on each pidfd rather than asking in a loop.
    fn watch_the_owed_holders(
        &self,
        _common_dir: &std::path::Path,
        _plan: &DestructionPlan,
        _holder_tasks: &[std::path::PathBuf],
    ) {
    }
}

/// The release answer over this machine's ZFS device.
pub(crate) struct TheLiveOwedCloneDestroyer {
    /// Whether the service asks for a waiter on the holder processes.
    pub(crate) watch_holders: bool,
    /// The finish pass a waiter runs once its holder processes end.
    pub(super) finish_pass: fn(&std::path::Path) -> Vec<String>,
}
