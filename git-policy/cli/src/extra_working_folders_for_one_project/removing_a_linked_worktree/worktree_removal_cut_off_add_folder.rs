//! What:
//!  Remove the folder of a registered worktree whose add was cut off before its index,
//!  and its registration,
//!  through the descriptors the removal already holds.
//! Why:
//!  Git's own removal compares every tracked file of the branch with the missing index and refuses the worktree as if
//!  every file were deleted (issue 7002),
//!  so this exact state is removed here,
//!  entry by entry.
//!  The folder is emptied through its held descriptor and the root removed by name from the held parent,
//!  so no path is resolved again and a link or a volume put at its name cannot redirect the removal.
//!  The destroy is recorded before the entries go and marked once they are gone,
//!  so a command killed between them leaves a record the next command finishes,
//!  as a subvolume destroy does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = removeTheFolderOfTheCutOffAdd(request, held, registration); // RemovedFileByFile | Incomplete | Refused
//! ```

// What:     `use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;`
//           imports the unlink of one plain name below a held directory.
// Why:      The emptied root is removed by one plain name below the held parent and never through a resolved path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { removeAt } from '../fs_beneath';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
// What:     `use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::emptying_a_held_folder_step_by_step::{empty_directory, verify_below};`
//           imports the proof that a held folder holds no nested subvolume or mount point and the emptying that follows it.
// Why:      The held tree is refused before one entry is unlinked when a volume appeared in it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { emptyDirectory, verifyBelow } from '../subvolume_remove_walk';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::emptying_a_held_folder_step_by_step::{
    empty_directory,
    verify_below,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_clears_the_registration::finish;`
//           imports the step that removes the registration once the worktree folder is gone.
// Why:      The registration is emptied and removed through the descriptors the removal holds, as after a destroy.
//
// In TS you'd write (pseudocode):
// ```ts
// import { finish } from './worktree_remove_clears_the_registration';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_clears_the_registration::finish;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_folder_a_removal_left::a_folder_a_removal_left_keeps_it_unfinished;`
//           imports the look at the freed name for a folder a writer of this wrapper put back.
// Why:      A removal this program performs answers for the name it freed, as the destroy's ending does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aFolderARemovalLeftKeepsItUnfinished } from './worktree_removal_the_folder_a_removal_left';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_folder_a_removal_left::a_folder_a_removal_left_keeps_it_unfinished;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::{forget_destroy, record_destroy, record_destroyed};`
//           imports the destroy record and its mark.
// Why:      A command killed between the folder's removal and the registration's leaves a state the next command finishes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { forgetDestroy, recordDestroy, recordDestroyed } from './worktree_removal_interrupted_destroy';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::{
    forget_destroy,
    record_destroy,
    record_destroyed,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::stopped_around_report;`
//           imports the words for a removal that deleted entries and stopped before its registration went.
// Why:      A step that fails halfway leaves files gone and a registration standing, and the person reads which happened.
//
// In TS you'd write (pseudocode):
// ```ts
// import { stoppedAroundReport } from './worktree_removal_goes_around_a_foreign_volume_reports';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::stopped_around_report;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{RemoveRequest, TAG};`
//           imports the plan, repository and tag the removal steps share.
// Why:      This step answers for the worktree the person named and writes the subject's one tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TAG, type RemoveRequest } from './worktree_remove_request_and_last_look';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{
    RemoveRequest,
    TAG,
};
// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;`
//           imports the warning sink.
// Why:      A step that could not finish and a refused folder are reported to the person on standard error.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — the package's own logger, called by tag.
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
use std::path::Path;

/// What:
///  Remove the held folder of a worktree whose add was cut off before its index,
///  mark its destroy record,
///  remove its registration,
///  and answer how that ended.
/// Why:
///  Every guard already passed and the destroy is decided:
///  the entries go one by one through the held descriptor,
///  the empty root goes by name from the held parent,
///  and the registration is cleared the same way a destroy clears it.
///  A folder that could not be verified,
///  emptied or removed keeps the registration and says what stopped it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = removeTheFolderOfTheCutOffAdd(request, held, registration);
/// ```
pub(crate) fn remove_the_folder_of_the_cut_off_add(
    request: &RemoveRequest<'_>,
    held: &Held,
    registration: &Registration,
) -> RemoveOutcome {
    let target: &Path = request.plan.target.as_path();
    if let Err(reason) = record_destroy(
        request.common_dir,
        registration.id.as_os_str(),
        &held.admin_identity,
        target,
    ) {
        warn(
            TAG,
            format!(
                "the removal of {} is not recorded, so a command that dies before its registration is removed leaves it to `git worktree prune`: {reason}",
                target.display()
            )
            .as_str(),
        );
    }
    if let Err(error) = verify_below(&held.target, target) {
        forget_destroy(request.common_dir, registration.id.as_os_str());
        let report: String = format!(
            "monochromatic-git-policy-cli: nothing was removed from {}: its folder holds something this removal does not delete ({error}), so it stays registered. Remove that entry and run the same removal again.",
            target.display()
        );
        warn(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    if let Err(error) = empty_directory(&held.target, target) {
        forget_destroy(request.common_dir, registration.id.as_os_str());
        let report: String = stopped_around_report(target, error.to_string().as_str());
        warn(TAG, report.as_str());
        return RemoveOutcome::Incomplete(report);
    }
    if let Err(error) = remove_at(&held.parent, held.name.as_os_str(), true) {
        let reason: String = format!("{} cannot be removed ({error})", target.display());
        let report: String = stopped_around_report(target, reason.as_str());
        warn(TAG, report.as_str());
        return RemoveOutcome::Incomplete(report);
    }
    record_destroyed(request.common_dir, registration.id.as_os_str());
    let outcome: RemoveOutcome = finish(held, registration, request);
    if outcome != RemoveOutcome::Removed {
        return outcome;
    }
    if let Some(unfinished) =
        a_folder_a_removal_left_keeps_it_unfinished(held, registration, request)
    {
        return unfinished;
    }
    warn(
        TAG,
        format!(
            "removed the cut-off folder {} and its registration",
            target.display()
        )
        .as_str(),
    );
    return RemoveOutcome::RemovedFileByFile;
}
