//! What:
//!  The removal a service makes around a volume that is not the removal's own,
//!  in the service's own process,
//!  and the words for what was left where a person finds it.
//! Why:
//!  The record a service acts on was written before the volume may have appeared,
//!  and Git must not see a tree holding one:
//!  its removal deletes what is mounted at a mount point and unlinks the files of a nested worktree.
//!  The steps are the person's own removal,
//!  made here with the checks that removal makes,
//!  so the service and the command cannot disagree about which tree may go.
//!  A removal that refuses keeps the worktree and says why,
//!  and one that removed what it could and stopped keeps it too,
//!  with the words for a tree that is partly gone.
//!  It is its own file because the service's own removal reached the repository's length limit with it in it,
//!  and because it is the one answer of that removal that reads the volume report a person sees.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! removeAroundWhatIsNotThisRemovals(context, item, target, registration): Verdict
//! ```

// What:     `use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;` imports the three answers a service call
//           gives: done, try again, or failed with words.
// Why:      The caller of this removal is the service's own record handler, which reads
//           exactly that answer.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Verdict } from '../work_item_kinds_and_their_names';
// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::GitContext;` imports how a removal starts real
//           Git, which the service reads from the repository it serves.
// Why:      The removal makes the person's own checks, and each of them starts Git.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GitContext } from '../transaction_git';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
// What:     `use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item::WorkItem;` imports the durable record of one
//           handed-over removal.
// Why:      The worktree this removal acts on is the one that record names.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WorkItem } from '../work_item';
// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
// What:     `use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;` imports the plan of one
//           `git worktree remove`.
// Why:      The person's removal is made here, so this file builds the plan the command
//           line would build, unforced.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RemovePlan } from './worktree_command_facts';
// ```
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
// What:     `use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::branch_of_registration;` imports the
//           branch a registration has checked out.
// Why:      The record of what was left names the branch, so a person can find it again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { branchOfRegistration } from './worktree_landed_registrations';
// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::branch_of_registration;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::forget_begun;` imports the
//           forget of the record that says a removal of this worktree began.
// Why:      The worktree is gone, so the record of a half-done removal of it goes too.
//
// In TS you'd write (pseudocode):
// ```ts
// import { forgetBegun } from './worktree_remove_hand_over_begun_record';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::forget_begun;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::keep_the_worktree;`
//           imports the notice that says a worktree was kept and why.
// Why:      A refusal keeps the worktree and must say so where the next command reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { keepTheWorktree } from './worktree_remove_hand_over_kept_worktree_notice';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::keep_the_worktree;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;` imports the endings a
//           removal answers with.
// Why:      The handler answers the service differently for each ending.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RemoveOutcome } from './worktree_remove_outcome';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;` imports which worktree
//           registration this is.
// Why:      The removal answers for that registration and for no other.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Registration } from './worktree_remove_registry';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest;` imports what
//           one removal is asked to do.
// Why:      The request this handler builds is the person's own, with no last look.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RemoveRequest } from './worktree_remove_request_and_last_look';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest;
// What:     `use std::path::Path;` imports the borrowed path type.
// Why:      The target is lent to this removal by the caller that read the record.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent, a path is a plain string.
// ```
use std::path::Path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  Remove the worktree around what someone else put inside it,
///  in this service's own process,
///  and say what was left where a person finds it.
/// Why:
///   The record this service acts on was written before the volume may have appeared,
/// and Git must not see a tree holding one:
/// its removal deletes what is mounted at a mount point and unlinks the files of a nested worktree.
/// The steps are the person's own removal,
/// made here with the checks that removal makes,
/// so the service and the command cannot disagree about
///  which tree may go.
/// A removal that refuses keeps the worktree and says why,
/// and a removal that removed what it could and stopped keeps it too,
///  with the words for a tree that is partly gone.
///  `context` is the Git setup the attempt that reached this removal already resolved,
///  handed in so this removal starts the same Git its proofs did
///  and never a second one resolved from this process's own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeAroundWhatIsNotThisRemovals(context, item, target, registration): Verdict
/// ```
pub(crate) fn remove_around_what_is_not_this_removals(
    context: &GitContext,
    item: &WorkItem,
    target: &Path,
    registration: &Registration,
    remote_fetch_is_no_reason: bool,
) -> Verdict {
    let plan: RemovePlan = RemovePlan {
        target: target.to_path_buf(),
        operand: target.as_os_str().to_os_string(),
        force: false,
    };
    let request: RemoveRequest<'_> = RemoveRequest {
        context,
        plan: &plan,
        common_dir: item.git_dir.as_path(),
        last_look: None,
        remote_fetch_is_no_reason,
    };
    match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_when_every_condition_holds::remove_with(
        &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::LinuxOperations,
        &request,
    ) {
        RemoveOutcome::Removed => {
            // The record that says which worktree a half-done removal of this id was belongs to that removal, and the
            // worktree is gone: a later attempt for the name must not read it as its own.
            forget_begun(item.git_dir.as_path(), item.id().as_str());
            return Verdict::Done;
        }
        RemoveOutcome::RemovedAroundNothingLeft => {
            for line in
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::emptied_around_report(target)
                    .lines()
            {
                log(format!("{line}").as_str());
            }
            forget_begun(item.git_dir.as_path(), item.id().as_str());
            return Verdict::Done;
        }
        RemoveOutcome::DestroyedInPlace
        | RemoveOutcome::RemovedFileByFile
        | RemoveOutcome::RenamedAside => {
            // The worktree is gone, and a folder renamed aside has a record of its own; the record that names which worktree a half-done removal of this id
            // was belongs to that removal, so it goes with the worktree.
            forget_begun(item.git_dir.as_path(), item.id().as_str());
            return Verdict::Done;
        }
        RemoveOutcome::RemovedAround(left) => {
            let branch: String = match branch_of_registration(registration.admin.as_path()) {
                Some(branch) => branch,
                None => String::from("a head with no branch"),
            };
            if let Err(reason) =
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_records::record_left_in_place(
                    item.git_dir.as_path(),
                    target,
                    branch.as_str(),
                    left.as_slice(),
                )
            {
                warn(format!(
                    "the worktree {} was removed around what was left in it, and the record of that could not be written: {reason}",
                    target.display()
                ).as_str());
            }
            for line in crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::around_removal_report(
                target,
                left.as_slice(),
            )
            .lines()
            {
                log(format!("{line}").as_str());
            }
            forget_begun(item.git_dir.as_path(), item.id().as_str());
            return Verdict::Done;
        }
        RemoveOutcome::Refused(report) => {
            return keep_the_worktree(
                item,
                target,
                Some(registration.admin.as_path()),
                report.as_str(),
                &[],
            );
        }
        RemoveOutcome::Incomplete(report) => {
            return keep_the_worktree(
                item,
                target,
                Some(registration.admin.as_path()),
                report.as_str(),
                &[],
            );
        }
        // Nothing here was changed and Git's own removal is not this tree's to take, so the worktree stays and the person reads
        //  why. A record that names no removal this program can make must not be read as one that happened.
        RemoveOutcome::LeftToGit | RemoveOutcome::LeftToGitAfterRecording(_) => {
            return keep_the_worktree(
                item,
                target,
                Some(registration.admin.as_path()),
                "a subvolume or mount point that is not this removal's stands inside it, and the removal could not prove it may take the rest",
                &[],
            );
        }
    }
}
