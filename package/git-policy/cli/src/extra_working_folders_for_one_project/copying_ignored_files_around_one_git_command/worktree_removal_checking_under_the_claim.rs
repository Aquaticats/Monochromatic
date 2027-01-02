//! What:
//!  The typed removal's check after a wait,
//!  made under the slot's claim before an unmount or before the next unmount try after a holder,
//!  and the check that answers the refusals the first check makes.
//! Why:
//!  The check before the claim can pass while another removal holds the claim,
//!  a cancel mounts the copy back,
//!  or a program writes in the worktree;
//!  the unmount can also wait for a holder that writes a file before it leaves.
//!  A removal that waited for nothing makes no second look:
//!  the short window between its first check and its claim is accepted because it costs what it costs today,
//!  and only a wait opens time for a change a person can make in the slot.
//!  After a wait the binding and the mount are read under the claim,
//!  the first check's refusals are asked again with the person's force,
//!  and an unforced removal also asks what Git work its destroy would destroy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const check = () => theRefusalsAfterAWait(request, slot, mounts);
//! completeTheBoundClonesRemoval(commonDir, slot, cancelling, force, forcedArm, check, cleanup);
//! ```

use super::a_bound_slots_removal_refusals::refusals_before_the_removal;
use super::the_removals_cancelling;
use super::worktree_removal_of_a_bound_clone_types::TheSlotRemoval;
use super::worktree_removal_said_before_it_runs::TheRemovalToRun;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::{
    git_work_it_would_destroy,
    typed_refusal,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::{
    CloneMount,
    clone_mount_of,
    read_mount_rows,
    slot_mount_of,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::{
    BindingReading,
    read_binding_reading,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::{
    TheRemovalAnswer,
    complete_the_bound_clones_removal,
};
use std::path::Path;

/// What:
///  Whether the binding record's clone stands mounted at its own slot,
///  read from the mount table under the removal's claim,
///  or why nobody can tell.
/// Why:
///  A removal that waited for another removal or a cancel must see the mount left now,
///  so a copy mounted back while it waited is read as a worktree.
///  A table that cannot be read says nothing about a file written meanwhile,
///  so the removal refuses instead of taking the clone for unmounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// whetherTheCloneIsMountedAtTheSlot(binding, mounts, slot) // true | false, throws the reason
/// ```
pub(super) fn whether_the_clone_is_mounted_at_the_slot(
    binding: &BindingReading,
    mounts: &dyn MountedDatasets,
    slot: &Path,
) -> Result<bool, String> {
    let BindingReading::Record(record) = binding else {
        return Ok(false);
    };
    return match clone_mount_of(
        &read_mount_rows(mounts),
        &slot_mount_of(mounts, slot),
        record.clone_dataset.as_str(),
        slot,
    ) {
        CloneMount::AtItsSlot => Ok(true),
        CloneMount::Unreadable {
            reason,
        } => Err(format!(
            "monochromatic-git-policy-cli: refusing to remove the worktree {}: this command waited, and the list of mounted folders could not be read afterwards ({reason}), so nobody looked for a file written meanwhile. Nothing was removed. Run the same command again.",
            slot.display()
        )),
        _somewhere_else => Ok(false),
    };
}

/// What:
///  The refusals a typed removal makes after a wait,
///  reading its binding and its mount under the claim.
/// Why:
///  The check before the claim can pass while another removal holds the claim,
///  and a cancel can mount the copy back,
///  so the same refusals are asked again with the binding and mount read now.
///  An unforced removal also asks what Git work its destroy would destroy,
///  so a commit made on a detached `HEAD` during the wait is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theRefusalsAfterAWait(request, slot, mounts) // throws the reason
/// ```
pub(crate) fn the_refusals_after_a_wait(
    request: &TheSlotRemoval<'_>,
    slot: &str,
    mounts: &dyn MountedDatasets,
) -> Result<(), String> {
    if request.force.is_given() {
        return Ok(());
    }
    let binding: BindingReading =
        read_binding_reading(home_folder(request.common_dir).as_path(), slot);
    let mounted_at_slot: bool =
        whether_the_clone_is_mounted_at_the_slot(&binding, mounts, request.target)?;
    if let Some(answer) =
        refusals_before_the_removal(request, mounted_at_slot, &binding, slot, &None)
    {
        return Err(answer.stderr.trim_end_matches('\n').to_string());
    }
    if !mounted_at_slot {
        return Ok(());
    }
    let BindingReading::Record(record) = &binding else {
        return Ok(());
    };
    let Some(registration) = record.registration_path() else {
        return Ok(());
    };
    let Some(context) = request.cleanliness.git_context() else {
        return Ok(());
    };
    if let Some(why) = git_work_it_would_destroy(
        context,
        request.common_dir,
        request.target,
        registration.as_path(),
        false,
    ) {
        return Err(typed_refusal(request.target, why.as_str()));
    }
    return Ok(());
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
    /// The mount table read under the claim.
    pub(super) mounts: &'sources dyn MountedDatasets,
}

impl TheRemovalToRun for CompleteTheBoundClonesRemoval<'_, '_, '_> {
    fn run(&self) -> TheRemovalAnswer {
        let check =
            || return the_refusals_after_a_wait(self.request, self.slot.as_str(), self.mounts);
        return complete_the_bound_clones_removal(
            self.request.common_dir,
            self.slot.as_str(),
            the_removals_cancelling(),
            self.request.force,
            self.request.forced_arm,
            &check,
            self.request.compare_clone_cleanup,
        );
    }
}
