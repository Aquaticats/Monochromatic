//! What:
//!  The typed removal's second look,
//!  made under the slot's claim through the order's before-removal seam,
//!  and the check that answers the refusals the first check makes.
//! Why:
//!  The check before the claim can pass while another removal holds the claim and a program writes in the worktree,
//!  or starts working there.
//!  The order already asks a check under its claim before it unmounts or destroys anything,
//!  and the commit service uses that seam;
//!  this file gives the typed removal the same seam with the force the person gave,
//!  with the mount read again so a resume of a removal that already destroyed something is not stopped by a check it
//!  would not have met.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const check = () => theRefusalsUnderTheClaim(request, mountedAtSlot, binding, slot);
//! completeTheBoundClonesRemoval(commonDir, slot, cancelling, force, forcedArm, check, cleanup);
//! ```

use super::a_bound_slots_removal_refusals::{
    refusals_before_the_removal,
    the_clone_is_mounted_at_the_slot,
};
use super::the_removals_cancelling;
use super::worktree_removal_of_a_bound_clone_types::TheSlotRemoval;
use super::worktree_removal_said_before_it_runs::TheRemovalToRun;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::BindingReading;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::{
    TheRemovalAnswer,
    complete_the_bound_clones_removal,
};

/// What:
///  The refusals a typed removal makes again under the slot's claim.
/// Why:
///  The check before the claim can pass while another removal holds the claim,
///  and writes or a program work happens;
///  the same check under the claim answers why the worktree stays,
///  and the force the person gave decides which refusals pass here too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theRefusalsUnderTheClaim(request, mountedAtSlot, binding, slot) // throws the reason
/// ```
pub(crate) fn the_refusals_under_the_claim(
    request: &TheSlotRemoval<'_>,
    mounted_at_slot: bool,
    binding: &BindingReading,
    slot: &str,
) -> Result<(), String> {
    return match refusals_before_the_removal(request, mounted_at_slot, binding, slot, &None) {
        Some(answer) => Err(answer.stderr.trim_end_matches('\n').to_string()),
        None => Ok(()),
    };
}

/// What:
///  Complete this bound clone's removal with the slot and options this command read.
/// Why:
///  `TheRemovalSaidBeforeItRuns` takes a named type or a plain closure,
///  not a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CompleteTheBoundClonesRemoval { run() { return completeTheBoundClonesRemoval(this.request, this.slot, this.check); } }
/// ```
pub(super) struct CompleteTheBoundClonesRemoval<'request, 'slot, 'sources> {
    /// The command's request for this slot.
    pub(super) request: &'request TheSlotRemoval<'slot>,
    /// The slot name the records and sentences carry.
    pub(super) slot: String,
    /// The binding the first check read.
    pub(super) binding: BindingReading,
    /// The mount table read again under the claim.
    pub(super) mounts: &'sources dyn MountedDatasets,
}

impl TheRemovalToRun for CompleteTheBoundClonesRemoval<'_, '_, '_> {
    fn run(&self) -> TheRemovalAnswer {
        let mounted_at_slot: bool =
            the_clone_is_mounted_at_the_slot(&self.binding, self.mounts, self.request.target);
        return complete_the_bound_clones_removal(
            self.request.common_dir,
            self.slot.as_str(),
            the_removals_cancelling(),
            self.request.force,
            self.request.forced_arm,
            &|| {
                return the_refusals_under_the_claim(
                    self.request,
                    mounted_at_slot,
                    &self.binding,
                    self.slot.as_str(),
                );
            },
            self.request.compare_clone_cleanup,
        );
    }
}
