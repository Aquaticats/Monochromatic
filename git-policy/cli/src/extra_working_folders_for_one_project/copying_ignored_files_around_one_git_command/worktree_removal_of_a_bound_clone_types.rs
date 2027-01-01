//! What:
//!  The pool readings,
//!  the request and the answer of one `git worktree remove` of a bound clone's slot.
//! Why:
//!  The removal's checks and the forwarded command share these types,
//!  and they stand in their own file so the checks and the entry use them without a loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const request: TheSlotRemoval = { target, commonDir, force, cleanliness, forcedArm, compareCloneCleanup };
//! const readings: TheRemovalsReadings = { reads, sources };
//! ```

use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotsCleanliness;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::reading_the_live_state_of_one_clone_slot::slot_state_live_read::SlotReadingSources;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::BeforeRequests;
use std::path::Path;

/// What:
///  How one command's refusal reads the pool.
/// Why:
///  The release answer opens the kernel's ZFS device,
///  and a control answers the same three reads without one,
///  so the reading a person meets and the reading a control proves are the same call over one seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reads = { kind: 'live' } | { kind: 'scripted'; pool } | { kind: 'unreadable'; reason };
/// ```
pub enum RemovalReads<'a> {
    /// The release answer:
    /// the device behind the start-time compatibility gate.
    Live,
    /// A pool a control scripts.
    Scripted(&'a dyn RemovalPoolReads),
    /// A pool a control scripts whose dataset reader answers separately.
    ScriptedWithProbe {
        /// The pool's identity and listing answers.
        pool: &'a dyn RemovalPoolReads,
        /// The reader that proves one clone's absence.
        probe: &'a dyn DatasetReader,
        /// The compatibility gate the absence proof asks before it reads the pool.
        gate: &'a dyn BeforeRequests,
    },
    /// A pool that cannot be read,
    /// with the reason its reader answered.
    Unreadable(&'a str),
}

/// What:
///  What one `git worktree remove` of a bound slot names,
///  and the two readings the forwarded path makes over this machine.
/// Why:
///  The command names the worktree and its repository,
///  the force count decides which refusals it passes,
///  and the cleanliness is Git's own reading of the files a destroy would take.
///  A control hands in a cleanliness of its own,
///  so no control reads a person's files.
///
///  The arm arrives here because the crate root builds it and threads it down
///  every frame a forwarded run passes through,
///  and only a removal carrying two forces ever asks it anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSlotRemoval = { target, commonDir, force, cleanliness, forcedArm };
/// ```
pub struct TheSlotRemoval<'a> {
    /// The worktree the command names,
    /// in every spelling Git accepts.
    pub target: &'a Path,
    /// The common Git directory of the command's repository.
    pub common_dir: &'a Path,
    /// How many forces the command carried,
    /// counted the way Git counts them.
    pub force: RemovalForce,
    /// Git's own reading of the files at the slot,
    /// which a removal without force refuses to take.
    pub cleanliness: &'a dyn TheSlotsCleanliness,
    /// The arm a removal carrying two forces hands its holders to.
    pub forced_arm:
        &'a dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
    /// The cleanup of the comparison clone an interrupted proof left behind,
    /// called under the slot's claim before the removal unmounts or destroys anything.
    pub(crate) compare_clone_cleanup: &'a dyn Fn(&Path, &str) -> Result<(), String>,
}

/// What:
///  The pool and the slot readings one decision of a bound slot is made over:
///  the release's live readings,
///  or the ones a host control answers.
/// Why:
///  A control may open neither this machine's ZFS device nor read its mounts,
///  and the release reads both,
///  so the two arrive together as one value and no caller can pair a scripted
///  pool with the live mount table by mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRemovalsReadings = { reads, sources };
/// ```
pub struct TheRemovalsReadings<'a> {
    /// The pool reads this command may make.
    pub reads: RemovalReads<'a>,
    /// The mount table and the clone's intent.
    pub sources: &'a SlotReadingSources<'a>,
}

/// What:
///  What one removal of a bound clone answers instead of running Git:
///  the lines the person reads and the status the command ends in.
/// Why:
///  A finished removal is no failure and no refusal,
///  and the forwarded command path has one shape for "this step answered and Git does not run",
///  so the status travels with the lines
///  (`what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward`,
///  `ForwardedRun::Failed`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BoundSlotRemovalAnswer = { stderr: string; code: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundSlotRemovalAnswer {
    /// The lines the person reads.
    pub stderr: String,
    /// The status the command ends in,
    /// which is `0` for a removal that finished and `1` for one that did not.
    pub code: i32,
}
