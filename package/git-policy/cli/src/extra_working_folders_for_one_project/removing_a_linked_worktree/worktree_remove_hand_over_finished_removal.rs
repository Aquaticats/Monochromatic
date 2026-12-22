//! What:
//!  The finish of one service removal after its own path proved the worktree gone:
//!  forget the begun record,
//!  clear the worktree's held record,
//!  take its shadow pool,
//!  and answer done.
//! Why:
//!  Both the ordinary and the managed-clone route end here,
//!  and the service removal file had reached the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdict = finishedRemoving(item, pool);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::forget_begun;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_worktrees::clear_the_held_record_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
use std::path::{
    Path,
    PathBuf,
};

/// Finish the work item only after its own removal path reports success.
pub(super) fn finished_removing(
    item: &WorkItem,
    pool: Option<(PathBuf, PathBuf)>,
    branch: &str,
) -> Verdict {
    forget_begun(item.git_dir.as_path(), item.id().as_str());
    clear_the_held_record_of(item.git_dir.as_path(), Path::new(item.parent.as_str()));
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::forget_kept(
        item.git_dir.as_path(),
        Path::new(item.parent.as_str()),
    );
    if item.branch_ref
        == crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE
    {
        let extra: Vec<String> =
            crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_removed_notices::take_removal_extra(
                item.git_dir.as_path(),
                item.id().as_str(),
            );
        if let Err(reason) =
            crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_removed_notices::record_removed_worktree(
                item.git_dir.as_path(),
                Path::new(item.parent.as_str()),
                branch,
                "",
                extra.as_slice(),
            )
        {
            warn(reason.as_str());
        }
    }
    // A pool names the worktree it serves in every member's config and sits in the common Git directory, which Git's removal
    //  leaves alone, so the removal that just proved the worktree is gone takes it (`worktree_removal_clears_the_pool.rs`).
    if let Some((common, admin)) = pool {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_pool::clear_the_pool_of_a_removed_worktree(
            common.as_path(),
            admin.as_path(),
        );
    }
    return Verdict::Done;
}
