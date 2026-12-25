//! What:
//!  The service's removal of one kept leftover folder of a landed worktree,
//!  when every file in it is ignored by main's rules or equals main.
//! Why:
//!  The person's command only records the lookup and returns.
//!  The service compares the folder in the background,
//!  keeps it for a file neither ignored nor equal to main,
//!  a mount point,
//!  subvolume,
//!  nested repository or working process,
//!  and removes it otherwise with the held-handle tree walk that follows no link.
//!  A kill at any step leaves either the queue record for a later service round
//!  or the failed removal record for a later wrapper command to name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdict = deleteTheLeftoverFolderWith(given, item, procRoot);
//! ```

/// Import the verdict a service handler answers.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
/// Import the queue record type.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
/// Import the Git setup type and the service's Git resolver.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_git_and_pool::the_service_git;
/// Import the sight a removal the service makes by itself carries.
/// What:
///  `SightOfEveryProgram` is proof that the service asked whether it sees every program.
/// Why:
///  This handler removes a folder by the service's own judgement,
/// so it takes the proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SightOfEveryProgram } from './whether_this_service_sees_every_program';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::SightOfEveryProgram;
/// Import the folder standing reader and its four answers.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::{
    LeftoverStanding,
    standing_of_leftover,
};
/// Import the notice a later command shows for a removed leftover folder.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_notices::record_leftover_removed;
/// Import the folder comparison and its inputs.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_folder_comparison::{
    LeftoverLook,
    LeftoverLookResult,
    look_at_leftover_folder,
};
/// Import the proof record the service updates after each look.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::{
    LeftoverBlocker,
    LeftoverProof,
    stamp_with_holder,
    leftover_identity_matches_object,
    remove_proof,
    write_proof,
};
/// Import the descriptor-root open and the safe whole-tree removal.
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::{
    Removal,
    remove_tree_beneath_noting_what_stayed,
};
/// Import the fault points and the debug log of the service.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::{
    log,
    warn,
};
/// Import owned and borrowed paths.
use std::path::{
    Path,
    PathBuf,
};

/// The fault point after the first comparison and before the removal's own look.
/// Why:
///  A control changes a file between the look and removal here and proves the second look keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFTOVER_FOLDER_CHECKED = 'leftover-folder-checked';
/// ```
pub(crate) const LEFTOVER_FOLDER_CHECKED: &str = "leftover-folder-checked";

/// The fault point after the second comparison and before the removal's own identity reading.
/// Why:
///  A control replaces the folder here and proves the removal keeps the replacement rather than taking it for the compared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFTOVER_FOLDER_COMPARED = 'leftover-folder-compared';
/// ```
pub(crate) const LEFTOVER_FOLDER_COMPARED: &str = "leftover-folder-compared";

/// What:
///  Record in the small proof folder what one look compared with and the entry that kept the folder.
/// Why:
///  A later command asks only that entry and the commit of main before queueing another look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordLook(item: WorkItem, result: LeftoverLookResult): void
/// ```
fn record_look(
    item: &WorkItem,
    result: &LeftoverLookResult,
) {
    let proof: LeftoverProof = LeftoverProof {
        target: item.parent.clone(),
        identity: item.oid.clone(),
        main: result.main.clone(),
        blocker: result.blocker.clone(),
    };
    if let Err(reason) = write_proof(item.git_dir.as_path(), &proof) {
        warn(format!("the proof of the leftover folder could not be written: {reason}").as_str());
    }
}

/// What:
///     keep a look whose deletion failed,
///     naming the entry that stayed as its blocker.
///     `Option<PathBuf>` is that entry,
///     absent where the walk stopped before it reached one,
///     which stands for the folder itself.
/// Why:
///     What kept the deletion from succeeding is what a later look waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordLookAtWhatStayed(item, result, target: string, stayedAt?: string): void
/// ```
fn record_look_at_what_stayed(
    item: &WorkItem,
    result: &LeftoverLookResult,
    target: &Path,
    stayed_at: Option<PathBuf>,
) {
    // What:     `strip_prefix` asks for the path below the folder and `.ok()` turns "not below it" into absent;
    //           an empty one stands for the folder itself.
    // Why:      A blocker is stored by its path below the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relative = stayedAt ? path.relative(target, stayedAt) : '';
    // ```
    let below: Option<&Path> = match stayed_at.as_deref() {
        Some(entry) => entry.strip_prefix(target).ok(),
        None => None,
    };
    let relative: Vec<u8> = match below {
        Some(found) => found.as_os_str().as_encoded_bytes().to_vec(),
        None => Vec::new(),
    };
    let blocker: LeftoverBlocker = LeftoverBlocker {
        stamp: stamp_with_holder(target, relative.as_slice()),
        relative,
    };
    // What:     `LeftoverLookResult { .. }` builds a second result with this blocker; `.clone()` copies the commit's name.
    // Why:      The look itself found nothing to keep the folder for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // recordLook(item, { ...result, blocker });
    // ```
    record_look(
        item,
        &LeftoverLookResult {
            main: result.main.clone(),
            blocker: Some(blocker),
            why: None,
            complete: None,
        },
    );
}
/// What:
///  The service's delete of one leftover folder record.
///  `given` is the Git setup a control hands in,
///  and `None` resolves this process's own Git.
/// Why:
///  The handler is handed the record alone,
///  so it resolves the repository here.
///  The sight carries the process table,
///  and a table that can no longer be read leaves the record queued with no proof written.
///  A folder that is gone is done;
///  one that is another object,
///  registered or has a pointer is skipped;
///  one whose comparison finds a reason is skipped and left exactly as it was;
///  one that passes both looks is removed and its removed notice written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteTheLeftoverFolderWith(given: GitContext | undefined, item: WorkItem, sight: SightOfEveryProgram): Verdict
/// ```
pub(crate) fn delete_the_leftover_folder_with(
    given: Option<&GitContext>,
    item: &WorkItem,
    sight: &SightOfEveryProgram,
) -> Verdict {
    // What: the folder path the record names.
    // Why: the record must name an absolute path a person's command can act on.
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = item.parent;
    // ```
    let target: PathBuf = PathBuf::from(item.parent.as_str());
    if !target.is_absolute() {
        return Verdict::Failed(format!(
            "the leftover-folder record names no absolute path: {}",
            item.parent
        ));
    }
    // What: what stands at the path now.
    // Why: only the recorded folder with no pointer and no registration is this item's to remove.
    // In TS you'd write (pseudocode):
    // ```ts
    // const standing = standingOfLeftover(item.gitDir, item);
    // ```
    let standing: LeftoverStanding = standing_of_leftover(item.git_dir.as_path(), item);
    match standing {
        LeftoverStanding::Gone => {
            remove_proof(item.git_dir.as_path(), item.parent.as_str());
            return Verdict::Done;
        }
        LeftoverStanding::NotThisFolder => {
            remove_proof(item.git_dir.as_path(), item.parent.as_str());
            return Verdict::Skipped(String::from(
                "the folder is not the recorded leftover, or the repository registers or points to a worktree there",
            ));
        }
        LeftoverStanding::StillLeftover => {}
    }
    // What: the Git setup this removal runs its queries in.
    // Why: the service resolves its own Git unless a control hands in the fixture's.
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = theServiceGit(given, item);
    // ```
    let context: GitContext = match the_service_git(given, item) {
        Ok(found) => found,
        Err(reason) => return Verdict::Retry(reason),
    };
    // What: the inputs of one comparison.
    // Why: the look reads main from the common directory and processes from the given table.
    // In TS you'd write (pseudocode):
    // ```ts
    // const look = { context, commonDir: item.gitDir, sight };
    // ```
    let look: LeftoverLook<'_> = LeftoverLook {
        context: &context,
        common_dir: item.git_dir.as_path(),
        sight,
    };
    // What: why the first comparison keeps the folder, or nothing when it is removable.
    // Why: one reason keeps the folder and is logged for the service's journal.
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = whyTheLeftoverFolderStays(look, target);
    // ```
    let first: LeftoverLookResult = look_at_leftover_folder(&look, target.as_path());
    if let Some(why) = first.why.clone() {
        // What: `if let Some(lost)` runs when the walk could not read the process table.
        // Why:  a proof written now would settle the record for a look that saw no program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sight.lost() !== undefined) return leftForAServiceThatSees(sight.lost());
        // ```
        if let Some(lost) = sight.lost() {
            return Verdict::LeftForAServiceThatSees(lost);
        }
        record_look(item, &first);
        log(format!("the leftover folder {} stays: {why}", target.display()).as_str());
        // What: the complete list of processes that kept the folder, written once to the service's log.
        // Why:  the person's message names only a few, and the journal still holds every process once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (first.complete !== undefined) log(`the complete list of processes keeping the leftover folder ${target}: ${first.complete}`);
        // ```
        if let Some(every) = first.complete.as_ref() {
            log(format!(
                "the complete list of processes keeping the leftover folder {}: {every}",
                target.display()
            )
            .as_str());
        }
        return Verdict::Skipped(why);
    }
    // What: the instant after the first comparison and before the removal's final look.
    // Why: a control changes a file here, and the second comparison must keep it.
    // In TS you'd write (pseudocode):
    // ```ts
    // reach('leftover-folder-checked');
    // ```
    service_fault::reach(LEFTOVER_FOLDER_CHECKED);
    // What: why the second comparison keeps the folder, or nothing when it still may go.
    // Why: a file changed between the look and the removal must not be lost.
    // In TS you'd write (pseudocode):
    // ```ts
    // const again = whyTheLeftoverFolderStays(look, target);
    // ```
    let second: LeftoverLookResult = look_at_leftover_folder(&look, target.as_path());
    if let Some(why) = second.why.clone() {
        // The second look loses the table as the first can.
        if let Some(lost) = sight.lost() {
            return Verdict::LeftForAServiceThatSees(lost);
        }
        record_look(item, &second);
        log(format!(
            "the leftover folder {} stays after the second look: {why}",
            target.display()
        )
        .as_str());
        // What: the complete list of processes that kept the folder, written once to the service's log.
        // Why:  the person's message names only a few, and the journal still holds every process once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (second.complete !== undefined) log(`the complete list of processes keeping the leftover folder ${target}: ${second.complete}`);
        // ```
        if let Some(every) = second.complete.as_ref() {
            log(format!(
                "the complete list of processes keeping the leftover folder {}: {every}",
                target.display()
            )
            .as_str());
        }
        return Verdict::Skipped(why);
    }
    service_fault::reach(LEFTOVER_FOLDER_COMPARED);
    // What: the parent folder's held descriptor.
    // Why: the removal names one plain entry below it and never resolves a path again.
    // In TS you'd write (pseudocode):
    // ```ts
    // const parentPath = dirname(target); const parent = openRoot(parentPath);
    // ```
    let parent_path: &Path = match target.parent() {
        Some(found) => found,
        None => {
            return Verdict::Skipped(format!(
                "{} names no parent folder a removal can hold",
                target.display()
            ));
        }
    };
    let parent = match open_root(parent_path) {
        Ok(opened) => opened,
        Err(error) => {
            return Verdict::Retry(format!(
                "the folder that holds {} cannot be opened without following a link ({error})",
                target.display()
            ));
        }
    };
    // What: the plain name of the folder below its parent.
    // Why: the removal removes that one entry and nothing above it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = basename(target);
    // ```
    let Some(name) = target.file_name() else {
        return Verdict::Skipped(format!("{} names no folder", target.display()));
    };
    // What: the identity of the folder as it stands now.
    // Why: the removal verifies the object it opens is this same folder.
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = identityAt(parent, name);
    // ```
    let expected = match identity_at(&parent, name) {
        Ok(found) => found,
        Err(error) => {
            return Verdict::Retry(format!(
                "the identity of {} cannot be read ({error})",
                target.display()
            ));
        }
    };
    // What: whether the opened entry is still the recorded folder the comparison read.
    // Why: the removal must take the object that was compared and never a folder that took its place after the second look.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (leftoverIdentityOf(target, expected.device, expected.inode) !== item.oid) return skipped('folder changed');
    // ```
    let still_the_recorded: bool = leftover_identity_matches_object(
        item.oid.as_str(),
        PathBuf::from(item.parent.as_str()).as_path(),
        expected.device,
        expected.inode,
        expected.birth,
    );
    if !still_the_recorded {
        return Verdict::Skipped(format!(
            "the folder {} changed after it was compared, so nothing is removed",
            target.display()
        ));
    }
    // What: the result of the held-handle tree walk.
    // Why: it refuses any mount, subvolume or link it meets and removes the whole folder only on success.
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = removeTreeBeneath(parentPath, parent, name, expected);
    // ```
    // Filled with the entry the first refusal is met at.
    let mut stayed_at: Option<PathBuf> = None;
    match remove_tree_beneath_noting_what_stayed(
        parent_path,
        &parent,
        name,
        Some(expected),
        &mut stayed_at,
    ) {
        Ok(Removal::Removed) | Ok(Removal::Absent) => {
            if let Err(reason) = record_leftover_removed(item.git_dir.as_path(), item) {
                warn(
                    format!("the removed leftover folder's notice could not be written: {reason}")
                        .as_str(),
                );
            }
            remove_proof(item.git_dir.as_path(), item.parent.as_str());
            return Verdict::Done;
        }
        Err(reason) => {
            // The look is kept with main's commit and the entry that stayed, so later commands queue it again only after
            // one of them changes and not each time one runs.
            record_look_at_what_stayed(item, &second, target.as_path(), stayed_at);
            return Verdict::Retry(format!(
                "the leftover folder {} cannot be removed ({reason})",
                target.display()
            ));
        }
    }
}

/// Controls of the service's leftover folder removal.
#[cfg(test)]
#[path = "worktree_removal_leftover_folder_tests.rs"]
mod tests;
