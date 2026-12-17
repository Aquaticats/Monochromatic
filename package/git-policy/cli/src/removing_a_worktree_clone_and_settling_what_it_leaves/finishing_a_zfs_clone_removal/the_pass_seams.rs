//! What:
//!  Everything the finish pass reads and writes through,
//!  named as values so a control answers each without a pool,
//! a repository or a registration.
//! Why:
//!  The pass reads the plan folder,
//!  asks the compatibility gate before any request,
//!  proves the clone gone through the typed pool reader,
//!  and settles a registration through the route's own settle,
//!  so each is a seam and the release supplies the live answer
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The finish pass that settles a registration").
//!  Nothing here decides anything:
//!  the order lives in the pass,
//!  and this file only carries what it decides with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pass = { commonDir, folder, gate, probe, settle };
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::BeforeRequests;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_plans_folder::ThePlansFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::RegistrationSettle;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::FreshHolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_owed_clone_destroyer::OwedCloneDestroyer;
use std::path::Path;

/// What:
///  The repository,
/// the folder and the three seams one finish pass runs over.
/// Why:
///  Five arguments at each call would hide which one a control changed,
///  and the live wiring of this pass supplies one value for a whole command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FinishPass = { commonDir; folder; gate; probe; settle };
/// ```
pub struct FinishPass<'a> {
    /// The repository's common Git directory.
    pub common_dir: &'a Path,
    /// The one look the pass takes at the destruction plan folder.
    pub folder: &'a dyn ThePlansFolder,
    /// The compatibility gate every process reads before its first raw request.
    pub gate: &'a dyn BeforeRequests,
    /// The reader the absence proof reads the pool through.
    pub probe: &'a dyn DatasetReader,
    /// The Git settle the list's step 11 runs through.
    pub settle: &'a dyn RegistrationSettle,
    /// The fresh all-namespace holder scan an owed plan is left for.
    pub(crate) holders: &'a dyn FreshHolderScan,
    /// The act that destroys an owed clone and attempts its origin cleanup.
    pub(crate) owed: &'a dyn OwedCloneDestroyer,
}
