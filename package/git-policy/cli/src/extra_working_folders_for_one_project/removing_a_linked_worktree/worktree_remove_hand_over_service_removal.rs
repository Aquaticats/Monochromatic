//! What:
//!  The service's own removal of one worktree a command handed over,
//!  and the choice of which destroy a record asks for.
//! Why:
//!  `git worktree remove` is Git's line:
//!  it deletes what Git ignores and refuses what it would keep,
//!  so a tracked edit or an untracked file stops it and its sentence is what the person reads.
//!  Everything the sweep proved is proved again here,
//!  because the proof was spent when the record was written and this destruction happens later.
//!  The other kind of record names a subvolume a removal already renamed out of the way,
//!  and that one is the kernel's delete,
//!  so one place decides which of the two a record asks for.
//!  A tree that holds a subvolume or a mount point this program did not make is never given to Git,
//!  because Git's own removal deletes what is mounted at a mount point and unlinks the files of a nested worktree,
//!  so this removal answers the removal made around such a volume as one of its own endings
//! (`worktree_remove_hand_over_around_a_foreign_volume.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! deleteSubvolumeOfWith(given, item, procRoot): Verdict // Git's own removal, or the kernel's delete
//! removeTheWorktreeOf(given, item, procRoot): Verdict
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::Creation;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_finished_removal::finished_removing;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_worktrees::held_after_an_attempt;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_second_look::SecondLook;
/// What:
///  `OwnedLanding` is the branch a landing named and the commit that landed,
///  as owned text.
/// Why:
///  The record is read here and lent to the look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OwnedLanding } from './worktree_removal_the_checkout_a_landed_commit_is_compared_in';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_a_landed_commit_is_compared_in::OwnedLanding;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_around_a_foreign_volume::remove_around_what_is_not_this_removals;`
//           imports the removal made around a volume this removal did not make.
// Why:      That answer needs the volume report and the record a person reads, which are
//           its own file's subject, and this file only decides to ask for it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { removeAroundWhatIsNotThisRemovals } from './worktree_remove_hand_over_around_a_foreign_volume';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_around_a_foreign_volume::remove_around_what_is_not_this_removals;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::keep_the_worktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_reasons_to_keep_after_the_look::keep_the_worktree_for_a_reason_after_the_look;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;
/// Import the reference that marks a leftover folder lookup and its handler.
/// Why:
///  The same work kind carries a whole-worktree removal,
/// a renamed subvolume's delete and this lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LEFTOVER_WORKTREE_REFERENCE } from './worktree_removal_leftover_records';
/// import { deleteTheLeftoverFolderWith } from './worktree_removal_leftover_folder';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::LEFTOVER_WORKTREE_REFERENCE;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_folder::delete_the_leftover_folder_with;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_subvolume_delete::destroy_the_subvolume_of;
/// A managed clone must never reach the ordinary Git or subvolume removal paths.
/// Import the finish of a removal a kill cut short.
/// What:
///     `finish_the_cut_short_removal` asks who works in the folder and what is newer before it deletes,
/// and `CUT_SHORT_REMOVAL_REFERENCE` marks the queued record that asks for it.
/// Why:
///     The service makes every late finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { finishTheCutShortRemoval, CUT_SHORT_REMOVAL_REFERENCE } from './finishesARemovalCutShort';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_a_removal_cut_short::{
    CUT_SHORT_REMOVAL_REFERENCE,
    a_late_finish_is_owed,
    finish_the_cut_short_removal,
};
/// Import the worktree a service removal goes on with to its second look.
/// What:
///     `the_worktree_a_second_look_judges` answers the facts of that worktree or the verdict that ends the removal.
/// Why:
///     The path checks,
/// registration and kept commits are read in their fixed order in that step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theWorktreeASecondLookJudges, type AWorktreeForTheSecondLook } from './worktree_remove_hand_over_the_worktree_a_second_look_judges';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_the_worktree_a_second_look_judges::{
    AWorktreeForTheSecondLook,
    the_worktree_a_second_look_judges,
};
#[cfg(target_os = "linux")]
#[path = "worktree_remove_hand_over_managed_clone.rs"]
pub(crate) mod managed_clone;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Delete one handed-over record's folder and,
///  when the record removed a whole worktree folder,
///  tell chromapm that folder is gone.
/// Why:
///  A whole-worktree removal and a cut-short finish name the worktree's original folder,
///  while a record of a renamed subvolume names only its hidden place;
///  this wrapper is the one place the service's finished worktree removal ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = deleteSubvolumeOfWithoutForgetting(given, item, procRoot);
/// if (verdict === 'done' && namesTheWorktreeFolder(item)) forgetTheRemovedFolder(item.parent, item.gitDir);
/// return verdict;
/// ```
pub(crate) fn delete_subvolume_of_with(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
) -> Verdict {
    let verdict: Verdict = delete_subvolume_of_without_forgetting(given, item, proc_root);
    if verdict == Verdict::Done
        && (item.branch_ref == WORKTREE_REMOVAL_REFERENCE
            || item.branch_ref == CUT_SHORT_REMOVAL_REFERENCE
            || item.branch_ref == LEFTOVER_WORKTREE_REFERENCE)
    {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_forgets_the_folder::forget_the_removed_folder(
            Path::new(item.parent.as_str()),
            item.git_dir.as_path(),
        );
    }
    return verdict;
}

/// What:
///  The service's own delete of one handed-over record:
///  Git's own removal of a whole worktree read against `proc_root`,
///  or the kernel's destroy of the renamed subvolume the record names.
///  `given` is the Git setup the caller hands the removal of a whole worktree,
///  and `None` makes the removal resolve this process's own Git as the release does.
/// Why:
///  One kind of record carries both jobs,
///  and the field that names which it is is the reference,
///  so the choice is made once,
///  here,
///  and each destroy says what became of the record.
///  A whole-worktree removal reads the machine's processes to see whether anything works inside it,
///  which a control replaces with a table of its own
///  (issue 6475:
/// a container gate refused a removal over another test's process).
///  It also starts real Git,
///  and a control replaces the Git setup the same way,
///  so its work records what it learned under the fixture's cache place and never this account's
///  (issue 6571).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// deleteSubvolumeOfWith(given, item, procRoot): Verdict
/// ```
fn delete_subvolume_of_without_forgetting(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
) -> Verdict {
    // A plain worktree's renamed folder is deleted by the held-parent walk the leftover route uses.
    if item.branch_ref
        == crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_plain_folder_hand_over::PLAIN_WORKTREE_DELETE_REFERENCE
    {
        return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_plain_folder_for_the_service::delete_the_plain_folder_of(item);
    }
    // A record written for a renamed subvolume is the kernel's delete of a folder a removal already set aside,
    // so it judges no program.
    if item.branch_ref != WORKTREE_REMOVAL_REFERENCE
        && item.branch_ref != LEFTOVER_WORKTREE_REFERENCE
        && item.branch_ref != CUT_SHORT_REMOVAL_REFERENCE
    {
        return destroy_the_subvolume_of(item);
    }
    // A removal cut short before Git ended the registration owes no deletion.
    if item.branch_ref == CUT_SHORT_REMOVAL_REFERENCE
        && !a_late_finish_is_owed(item.git_dir.as_path(), Path::new(item.parent.as_str()))
    {
        return Verdict::Done;
    }
    // A whole worktree is Git's own removal, and a kept leftover folder is compared with main in the background.
    if item.branch_ref == WORKTREE_REMOVAL_REFERENCE {
        return remove_the_worktree_of(given, item, proc_root);
    }
    // A removal a command queued because a kill cut it short; with no record left there is nothing more to do.
    if item.branch_ref == CUT_SHORT_REMOVAL_REFERENCE {
        let target: PathBuf = PathBuf::from(item.parent.as_str());
        return finish_the_cut_short_removal(item.git_dir.as_path(), target.as_path(), proc_root)
            .unwrap_or(Verdict::Done);
    }
    return delete_the_leftover_folder_with(given, item, proc_root);
}

/// What:
///  The service's own removal of one landed worktree a command handed over,
///  with Git's own words as the verdict.
/// Why:
///  `git worktree remove` is Git's line:
///  it deletes what Git ignores and refuses what it would keep,
///  so a tracked edit or an untracked file stops it and its sentence is what the person reads.
///  A path that is gone is nothing to remove:
///  either another attempt removed the worktree,
///  or the person did.
///  A Git that cannot be found or started leaves the record to be tried again,
///  because nothing about the worktree was changed.
///  Everything the sweep proved is proved again here,
///  because the proof was spent when the record was written and this destruction happens later:
///  - the registration the record names is still the repository's registration of that path,
///    and its identity is the one the record was keyed by,
///    so a worktree a person added at the same path meanwhile is not this one and is left alone;
///  - the commit a reference lock holds in it reaches `refs/cli-git/kept/<batch>` of the common Git directory,
///    because the removal deletes the worktree's own reference and Git directory
///    (`worktree_removal_held_commits.rs`);
///  - the record that this program made the worktree is still beside the registration;
///  - and the rest of `worktree_removal_second_look.rs` holds:
///    no registered worktree inside it,
///    no lock,
///    no unfinished operation,
///    no process working in it,
///    read in the process table `proc_root` names,
///    no ignored file the worktree the proof was made from does not hold,
///    and every record of its own Git directory copied into a removal snapshot.
///
/// A worktree that stays is named in the repository's kept-worktree notices,
/// which the next command of any worktree shows,
/// so nothing is kept in silence.
/// A worktree whose registration cannot be read is named that way too,
/// with the reading that failed as its reason and no branch,
/// because the registration is what says which branch the worktree holds
/// (issue 6355).
/// A record that names no absolute path is the one that no notice names,
/// because no notice could name the worktree such a record means.
///
/// `proc_root` is the process table the holder scan reads:
/// the release asks it of this machine's `/proc`,
/// and a control asks it of one of its fixture's own,
/// so a control's verdict is not decided by the programs the machine runs beside it.
///
/// `given` is the Git setup this removal runs its children in,
/// and `None` resolves this process's own Git,
/// which is the one the release's removal starts today;
/// a control hands in the setup of its fixture,
/// whose overlay names the fixture's cache place and turns the system configuration off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeTheWorktreeOf(given, item, procRoot): Verdict
/// ```
pub(crate) fn remove_the_worktree_of(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
) -> Verdict {
    // What:     the worktree this service removal goes on with to its second look, or the verdict that ends it.
    // Why:      the path checks, registration, branch, pool, Git setup, held commits, creation and queued
    //           landing are read in their fixed order in one step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = theWorktreeASecondLookJudges(given, item, procRoot); // throws an ending
    // ```
    let worktree: AWorktreeForTheSecondLook =
        match the_worktree_a_second_look_judges(given, item, proc_root) {
            // What:     `Ok(found)` is the worktree the step answered.
            // Why:      the second look is built from these facts.
            Ok(found) => found,
            // What:     `Err(ending)` is the verdict that stops the removal before the look.
            // Why:      the caller answers it unchanged.
            Err(ending) => return ending,
        };
    // What:     the fields of the worktree the step answered, taken out of the record.
    // Why:      the rest of this removal reads each fact by its own name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { target, registration, branch, pool, context, kept, creation, source, landedOn, remoteFetchIsNoReason } = worktree;
    // ```
    let AWorktreeForTheSecondLook {
        target,
        registration,
        branch,
        pool,
        context,
        kept,
        creation,
        source,
        landed_on,
        remote_fetch_is_no_reason,
    } = worktree;
    // What: the hold that pauses the service's copy of this worktree between its package folders.
    // Why:  the service removal keeps it through its second look and Git's own removal,
    //       so the copy starts no further folder and holds no file open there while the removal runs.
    let _copy_pause: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_identity::CopyPause =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_identity::CopyPause::hold_prewarm_records(
            item.git_dir.as_path(),
            target.as_path(),
        );
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: item.git_dir.as_path(),
        proc_root,
        // What: `as_ref` borrows the owned record and `map` hands it to the named method.
        // Why:  the look borrows both texts.
        landed_on: landed_on.as_ref().map(OwnedLanding::borrowed),
        source: source.as_deref(),
        file_comparison: None,
    };
    #[cfg(target_os = "linux")]
    if matches!(&creation, Creation::Clone(_)) {
        return match managed_clone::remove_the_queued_clone(
            &look,
            item,
            &target,
            &registration.admin,
            &creation,
        ) {
            Ok(()) => finished_removing(item, pool, branch.as_str()),
            Err(why) => match held_after_an_attempt(item.git_dir.as_path(), target.as_path()) {
                Some(said) => keep_the_worktree(
                    item,
                    &target,
                    Some(&registration.admin),
                    said.as_str(),
                    &kept.said,
                ),
                None => {
                    keep_the_worktree(item, &target, Some(&registration.admin), &why, &kept.said)
                }
            },
        };
    }
    // What:     `if let Some(kept_here) = ..` checks the second look and the queued landing, and runs the
    //           block only when one of them keeps the worktree.
    // Why:      both reasons make the repository's kept-worktree notice, and the removal stops before anything
    //           of the worktree is destroyed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keptHere = keepTheWorktreeForAReasonAfterTheLook(item, target, registration, creation, look, kept.said);
    // if (keptHere !== undefined) return keptHere;
    // ```
    if let Some(kept_here) = keep_the_worktree_for_a_reason_after_the_look(
        item,
        target.as_path(),
        &registration,
        &creation,
        &look,
        kept.said.as_slice(),
    ) {
        return kept_here;
    }
    // A subvolume or mount point that is not this removal's is removed around on this route too, and for the same reason as on
    // the person's: Git's own removal would delete what is mounted at a mount point and unlink the files of a nested worktree,
    // and the proofs above were made before such a volume may have appeared. The volume and the directories that lead to it
    // stay, what is left is recorded for the person, and the same check decides it on both routes.
    let below: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::WhatStandsBelow =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::what_stands_below(
            target.as_path(),
        );
    // What:     `if let Some(why) = ..` runs the block only when the question answered a reason.
    // Why:      a folder inside whose registration names no folder is a worktree the removal would delete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = anUntoldWorktreeBelow(commonDir, below); if (why) return keepTheWorktree(why);
    // ```
    if let Some(why) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_an_untold_registration_a_pointer_below_names::an_untold_worktree_below(
        &item.git_dir,
        &below,
    ) {
        return keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            why.as_str(),
            kept.said.as_slice(),
        );
    }
    if !below.volumes.is_empty() {
        // The Git this attempt already resolved is the one that removal runs, so a second resolution never disagrees
        //  with the first about which Git removes the worktree.
        return remove_around_what_is_not_this_removals(
            &context,
            item,
            target.as_path(),
            &registration,
            remote_fetch_is_no_reason,
        );
    }
    return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_git_or_cut_off_add_removal::remove_the_worktree_with_git_or_as_a_cut_off_add(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_git_or_cut_off_add_removal::TheGitRemoval {
            context: &context,
            item,
            target: target.as_path(),
            registration: &registration,
            pool,
            branch: branch.as_str(),
            kept_said: kept.said.as_slice(),
            remote_fetch_is_no_reason,
        },
    );
}
