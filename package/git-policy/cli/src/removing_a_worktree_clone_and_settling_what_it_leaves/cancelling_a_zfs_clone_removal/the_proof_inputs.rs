//! What:
//!  What the removal command's proof reads,
//!  and everything one proof establishes:
//!  the repository's pinned parent,
//!  its common Git directory,
//!  the account's home,
//!  the slot,
//!  the pool reads and the absence probe,
//!  and the values the act and the report read afterwards.
//! Why:
//!  The claim is taken between the records' proof and the act,
//!  and the caller repeats these reads under it,
//!  so one value carries the records,
//!  the plan and the settled destroyed set
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  its "The proof" section).
//!  A control answers the pool reads and the absence probe and leaves the records real,
//!  so the proof's order is the same code with a scripted pool.
//!  These are the values alone,
//!  and the reads that fill or refuse them sit in the file beside this one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Proof = { checkout; commonDir; home; slot; reads; absence };
//! type Proved = { recorded; slotPath; plan?; intent; destroyed };
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountIntent;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::RecordedBinding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_slot_mount::TheSlotMount;
use std::path::{
    Path,
    PathBuf,
};

/// The folder this repository's worktrees live in,
/// below its pinned parent.
pub const WORKTREES_FOLDER: &str = ".claude/worktrees";

/// What:
///  Everything the proof reads.
/// Why:
///  A control answers the pool reads and the absence probe and leaves the records real,
///  so the proof's order is the same code with a scripted pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Proof = { checkout; commonDir; home; slot; reads; absence };
/// ```
pub struct TheRecordsProof<'a> {
    /// The repository's pinned parent,
    /// the checkout the slot's pointer must name a registration of.
    pub checkout: &'a Path,
    /// The repository's common Git directory.
    pub common_dir: &'a Path,
    /// The account's home,
    /// where a staging record's presence marks a removal.
    pub home: &'a Path,
    /// The slot the command was given.
    pub slot: &'a str,
    /// The pool reads the clone's identity and snapshots.
    pub reads: &'a dyn RemovalPoolReads,
    /// The reader the clone's absence is proved through,
    /// which is the same device in the release.
    pub absence: &'a dyn DatasetReader,
    /// Where the clone stands,
    /// read from this process's mount table.
    pub(crate) mounts: &'a dyn TheSlotMount,
}

/// What:
///  Everything one proof establishes,
///  together with the reads the act needs.
/// Why:
///  The claim is taken between the records' proof and the act,
///  and the caller repeats these reads under it,
///  so one value carries the records,
///  the plan and the settled destroyed set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Proved = { recorded; slotPath; plan?; intent; destroyed };
/// ```
#[derive(Debug)]
pub struct WhatTheRecordsProve {
    /// The identities the add recorded,
    /// which the act and the report read.
    pub recorded: RecordedBinding,
    /// The slot's own folder.
    pub slot_path: PathBuf,
    /// The plan that stands,
    /// where one does.
    pub plan: Option<DestructionPlan>,
    /// The request the clone's own property carried.
    pub intent: MountIntent,
    /// The snapshots the plan's tuples prove destroyed.
    pub destroyed: Vec<String>,
    /// Whether the clone is a filled worktree nobody was removing,
    /// whose own mount request is the add's own.
    pub(crate) never_removed: bool,
}
