//! What:
//!  The two values the staged-folder recovery is written in:
//!  what one later sweep reads,
//!  and what the recovery answered.
//! Why:
//!  Four files of this route name them,
//!  and a file that only reads a sweep must not reach the turn that acts on it,
//!  because a loop between two files of one folder is refused by the package's
//!  lint
//!  (`AGENTS.md`,
//! rule `LYF`).
//!  The values sit at the bottom of the four,
//!  so the reads,
//!  the calls and the turn above them each depend on this file alone.
//! In TS you'd write (pseudocode):
//! ```ts
//! type Sweep = { cache; cachePath; guid; boot; pin; calls };
//! type RecoveryOutcome = { kind: 'finished'; mountId } | { kind: 'bind-removed' } | { kind: 'not-staged' } | { kind: 'refused'; step; said };
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_contract::StagingCalls;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::UserCachePin;
use std::path::Path;

/// What:
///  One later sweep's reading of a record.
/// Why:
///  The sweep opens the folder from the handle and makes the held-descriptor
///  calls,
///  so a fresh process finishes what a killed handler left.
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sweep = { cache; cachePath; guid; boot; pin; calls };
/// ```
pub struct StagedSweep<'a> {
    /// The account's cache descriptor.
    pub cache: &'a std::fs::File,
    /// The account's cache folder.
    pub cache_path: &'a Path,
    /// The clone's GUID.
    pub guid: DatasetGuid,
    /// This boot's identifier.
    pub boot: &'a str,
    /// The `user-cache` pin.
    pub pin: &'a UserCachePin,
    /// The mount calls.
    pub calls: &'a dyn StagingCalls,
}

/// What:
///  What a later run found when it looked for an interrupted unmount.
/// Why:
///  The four kill points leave four distinct states,
///  and the next run must finish each from the record rather than refuse.
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecoveryOutcome = { kind: 'finished'; mountId } | { kind: 'bind-removed' } | { kind: 'not-staged' } | { kind: 'refused'; step; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecoveryOutcome {
    /// The clone is gone and the bind is gone;
    /// a `done` receipt is owed.
    Finished {
        /// The clone's mount number when it was still there,
        /// or zero when the run only found the bind.
        mount_id: u64,
    },
    /// The bind covered an empty folder while the clone stood at its slot;
    /// the bind is now gone and the ordinary turn may bind again.
    BindRemoved,
    /// Nothing is staged.
    /// A record may survive a return to the normal slot.
    NotStaged,
    /// The state could not be finished,
    /// and the step says why.
    Refused {
        /// The step that refused.
        step: String,
        /// What refused.
        said: String,
    },
}
