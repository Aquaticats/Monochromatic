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
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::a_worktrees_cleanliness_sentence::a_worktrees_cleanliness_sentence;
use super::worktree_removal_of_a_bound_clone_proof::with_set_aside_line;
use super::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    TheSlotRemoval,
};
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::BindingReading;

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
