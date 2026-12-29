//! What:
//!  The refusals an unforced removal of a mounted clone gives before it reads the worktree's cleanliness:
//!  a trash holding files a writer made,
//!  then the cleanliness proof itself.
//! Why:
//!  The trash is ignored,
//!  so real Git would delete the only copy without a word;
//!  both refusals name what stands in the way and the person's forced command,
//!  and they stand apart from the decision file so each stays under the linter's line bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = refusalsBeforeTheRemoval(request, mountedAtSlot, binding, slot, setAsideLine);
//! ```

use super::a_bound_slots_removal_sentences::written_trash_files_sentence;
use super::a_worktrees_cleanliness_sentence::a_worktrees_cleanliness_sentence;
use super::worktree_removal_of_a_bound_clone_proof::with_set_aside_line;
use super::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    TheSlotRemoval,
};
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::BindingReading;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::{
    MountRows,
    read_mount_rows,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::processes_working_inside_a_folder::worktree_process_inside::process_working_inside;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::processes_working_inside_a_folder::worktree_process_inside_answers::a_process_working_in_the_worktree_report;
use std::path::Path;

/// What:
///  Whether the binding record's clone still stands mounted at its own slot,
///  read again under the removal's claim.
/// Why:
///  A removal that waited for another removal of the slot must see the mount the holder left,
///  so an unmounted clone the holder left for a resume is not read as a worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theCloneIsMountedAtItsSlot(binding, mounts, slot) // true | false
/// ```
pub(super) fn the_clone_is_mounted_at_the_slot(
    binding: &BindingReading,
    mounts: &dyn MountedDatasets,
    slot: &Path,
) -> bool {
    let BindingReading::Record(record) = binding else {
        return false;
    };
    let MountRows::Rows(rows) = read_mount_rows(mounts) else {
        return false;
    };
    for row in &rows {
        if row.dataset == record.clone_dataset
            && row.mount_point == slot
            && row.shows_the_datasets_own_root()
        {
            return true;
        }
    }
    return false;
}

/// What:
///  The refusal an unforced removal of a mounted clone gives when a process is working in its worktree,
///  or nothing when none is.
/// Why:
///  A program working in the worktree keeps it even while every file is unmodified,
///  and the same words the typed removal's first check uses name it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// processWorkingRefusal(request, mountedAtSlot, binding, setAsideLine) // { stderr, code } | undefined
/// ```
fn process_working_refusal(
    request: &TheSlotRemoval<'_>,
    mounted_at_slot: bool,
    binding: &BindingReading,
    set_aside_line: &Option<String>,
) -> Option<BoundSlotRemovalAnswer> {
    if request.force.is_given() || !mounted_at_slot {
        return None;
    }
    let BindingReading::Record(record) = binding else {
        return None;
    };
    let registration = record.registration_path()?;
    return match process_working_inside(
        request.target,
        registration.as_path(),
        Path::new(monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::PROC_ROOT),
    ) {
        Ok(None) => None,
        Ok(Some(working)) => Some(BoundSlotRemovalAnswer {
            stderr: with_set_aside_line(
                set_aside_line,
                a_process_working_in_the_worktree_report(
                    request.target,
                    working.why_with_every_number().as_str(),
                    working.count(),
                ),
            ),
            code: REFUSED_EXIT_CODE,
        }),
        Err(reason) => Some(BoundSlotRemovalAnswer {
            stderr: with_set_aside_line(
                set_aside_line,
                format!(
                    "monochromatic-git-policy-cli: refusing to remove the worktree {}: {reason}. Nothing was removed. Run the command again when the process table can be read; a removal that must take the folder anyway passes `--force`, which deletes the worktree whatever it holds, exactly as real Git does.",
                    request.target.display()
                ),
            ),
            code: REFUSED_EXIT_CODE,
        }),
    };
}

/// What:
///  The refusal an unforced removal of a mounted clone gives when its worktree keeps files a worktree add set aside
///  because somebody wrote them during the fill,
///  or nothing when the removal may go on.
/// Why:
///  The trash is ignored,
///  so real Git would delete the only copy without a word;
///  the refusal names the entries and real Git's own forced command,
///  as an ordinary worktree's typed removal does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = writtenTrashRefusal(request, mountedAtSlot, setAsideLine); // { stderr, code } | undefined
/// ```
fn written_trash_refusal(
    request: &TheSlotRemoval<'_>,
    mounted_at_slot: bool,
    set_aside_line: &Option<String>,
) -> Option<BoundSlotRemovalAnswer> {
    if request.force.is_given() || !mounted_at_slot {
        return None;
    }
    let reason: String =
        crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_kept_trash_files::why_written_trash_files_keep(
            request.target,
        )?;
    return Some(BoundSlotRemovalAnswer {
        stderr: with_set_aside_line(
            set_aside_line,
            written_trash_files_sentence(
                request.target.to_string_lossy().as_ref(),
                reason.as_str(),
            ),
        ),
        code: REFUSED_EXIT_CODE,
    });
}

/// What:
///  The refusals an unforced removal of a mounted clone gives before it reads the worktree's cleanliness:
///  a trash holding files a writer made,
///  then the cleanliness proof itself.
/// Why:
///  The trash is ignored,
///  so real Git would delete the only copy without a word;
///  both refusals name what stands in the way and the person's forced command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = refusalsBeforeTheRemoval(request, mountedAtSlot, binding, slot, setAsideLine);
/// ```
pub(super) fn refusals_before_the_removal(
    request: &TheSlotRemoval<'_>,
    mounted_at_slot: bool,
    binding: &BindingReading,
    slot: &str,
    set_aside_line: &Option<String>,
) -> Option<BoundSlotRemovalAnswer> {
    if let Some(answer) = written_trash_refusal(request, mounted_at_slot, set_aside_line) {
        return Some(answer);
    }
    if let Some(answer) = process_working_refusal(request, mounted_at_slot, binding, set_aside_line)
    {
        return Some(answer);
    }
    if !request.force.is_given()
        && mounted_at_slot
        && let BindingReading::Record(record) = binding
        && let Some(registration) = record.registration_path()
        && let Err(refusal) = request.cleanliness.the_slot_is_clean(
            &crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotToCheck {
                slot: request.target,
                registration: registration.as_path(),
                common_dir: request.common_dir,
            },
        )
    {
        return Some(BoundSlotRemovalAnswer {
            stderr: with_set_aside_line(
                set_aside_line,
                a_worktrees_cleanliness_sentence(slot, &refusal),
            ),
            code: REFUSED_EXIT_CODE,
        });
    }
    return None;
}
