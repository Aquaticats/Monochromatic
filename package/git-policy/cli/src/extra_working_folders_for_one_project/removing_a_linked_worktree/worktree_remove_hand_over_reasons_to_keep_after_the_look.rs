//! What:
//!  The worktree a service removal keeps after its second look:
//!  the processes that keep it,
//!  the complete list of them the service's log records,
//!  and the queued landing that no longer stands.
//! Why:
//!  A worktree that stays is named in the repository's kept-worktree notices,
//!  which the next command of any worktree shows,
//!  so nothing is kept in silence.
//!  A look that could not read the process table answers nothing about the worktree,
//!  so its record is left for a service that can see every program.
//!  It is its own file because `worktree_remove_hand_over_service_removal.rs` was at the crate's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! keepTheWorktreeForAReasonAfterTheLook(item, target, registration, creation, look, keptSaid): Verdict | undefined
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::Creation;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry_queued_landing::check_queued_landing;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::keep_the_worktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_second_look::{
    SecondLook,
    why_the_worktree_stays,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use std::path::Path;

/// What:
///  Ask the second look and the queued landing whether this worktree stays,
///  record the complete list of processes that keep it,
///  and answer the verdict that leaves the worktree in place when one of them says so.
/// Why:
///  The service's log keeps every process once while the person's message names only a few,
///  and a record whose queued landing no longer stands keeps the worktree instead of removing it.
///  `None` means nothing kept it,
///  so the removal goes on to the files below the tree and to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheWorktreeForAReasonAfterTheLook(
///   item: WorkItem,
///   target: string,
///   registration: Registration,
///   creation: Creation,
///   look: SecondLook,
///   keptSaid: string[],
/// ): Verdict | undefined
/// ```
pub(crate) fn keep_the_worktree_for_a_reason_after_the_look(
    item: &WorkItem,
    target: &Path,
    registration: &Registration,
    creation: &Creation,
    look: &SecondLook<'_>,
    kept_said: &[String],
) -> Option<Verdict> {
    // What: the complete list of processes that keep this worktree, when processes kept it.
    // Why:  the person's message names only a few, and the service's log keeps every process once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let complete: string | undefined;
    // ```
    let mut complete: Option<String> = None;
    // What: `if let Some(why)` runs the block only when the second look answered a reason to keep the tree.
    // Why:  the reason becomes the repository's kept-worktree notice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = whyTheWorktreeStays(look, target, registration.admin, creation, complete);
    // if (why !== undefined) { ... }
    // ```
    if let Some(why) = why_the_worktree_stays(
        look,
        target,
        registration.admin.as_path(),
        creation,
        &mut complete,
    ) {
        // What: `if let Some(lost)` runs when the walk could not read the process table.
        // Why:  that is no answer about this worktree, so no kept notice settles the record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sight.lost() !== undefined) return leftForAServiceThatSees(sight.lost());
        // ```
        if let Some(lost) = look.sight.lost() {
            // What: `Some(...)` wraps the verdict that leaves the record for a service that sees every program,
            //       because this removal stops here instead of going on to the destroy.
            // Why:  a removed process table says nothing about whether processes work in the worktree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return leftForAServiceThatSees(lost);
            // ```
            return Some(Verdict::LeftForAServiceThatSees(lost));
        }
        // What: the complete list written once to the service's log.
        // Why:  a person reading the journal still finds every process the message counted but did not name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (complete !== undefined) log(`the complete list of processes keeping ${target}: ${complete}`);
        // ```
        if let Some(every) = complete {
            log(format!(
                "the complete list of processes keeping the worktree {}: {every}",
                target.display()
            )
            .as_str());
        }
        // What: `Some(...)` wraps the failing verdict the kept-worktree notice needs.
        // Why:  the worktree stays, so this removal stops before anything of it is destroyed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return keepTheWorktree(item, target, registration.admin, why, keptSaid);
        // ```
        return Some(keep_the_worktree(
            item,
            target,
            Some(registration.admin.as_path()),
            why.as_str(),
            kept_said,
        ));
    }
    // What: `if let Err(reason)` asks whether the queued landing still stands.
    // Why:  a landing that no longer matches the worktree keeps it, in the queued landing's own words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = checkQueuedLanding(look.context, item.gitDir, target, registration.admin);
    // if (failed !== undefined) return keepTheWorktree(...);
    // ```
    if let Err(reason) =
        check_queued_landing(look.context, &item.git_dir, target, &registration.admin)
    {
        // What: `Some(...)` wraps the failing verdict the queued landing's reason needs.
        // Why:  the worktree stays until the landing it was queued for stands again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return keepTheWorktree(item, target, registration.admin, reason, keptSaid);
        // ```
        return Some(keep_the_worktree(
            item,
            target,
            Some(&registration.admin),
            &reason,
            kept_said,
        ));
    }
    // What: `None` says that neither the second look nor the queued landing kept the worktree.
    // Why:  the removal goes on to the volumes below the tree and then to Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
