//! What:
//!  The commit service's deletion of the renamed folder of an ordinary worktree.
//! Why:
//!  The person's command hands the folder over by one rename and answers;
//!  this handler deletes that folder later with the held-parent walk,
//!  at idle I/O priority and within the process's slow-work budget,
//!  after proving the opened folder is the object the record names.

// What:     `Verdict` is what a service handler answers the queue.
// Why:      The drain settles the record with this answer and reports a failure.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Verdict } from '../work_item_kinds_and_their_names';
// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
// What:     `WorkItem` is one queued job.
// Why:      The handler reads the hidden path and recorded identity from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WorkItem } from '../work_item_record';
// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;

/// What:
///  The service's deletion of one renamed plain worktree folder.
/// Why:
///   This stub lets the controls of this change compile and fail before the held-parent walk and priority are wired.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteThePlainFolderOf(item: WorkItem): Verdict
/// ```
pub(crate) fn delete_the_plain_folder_of(_item: &WorkItem) -> Verdict {
    return Verdict::Failed(String::from(
        "the plain folder's service delete is not wired yet",
    ));
}
