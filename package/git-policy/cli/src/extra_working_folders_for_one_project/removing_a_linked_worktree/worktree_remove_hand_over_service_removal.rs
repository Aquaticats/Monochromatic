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

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::{Creation, UNVERIFIED_CREATION, creation_for_removal};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_finished_removal::finished_removing;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_worktrees::{
    a_recorded_holder_keeps_this_removal,
    forget_a_gone_worktrees_held_record,
    held_after_an_attempt,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::{
    KeptCommits,
    keep_held_commits,
};
/// Import the question every removal the service makes by itself asks first.
/// What:
///  `sight_of_every_program` answers a `SightOfEveryProgram` or the reason there is none.
/// Why:
///  The removal of a worktree and of a leftover folder both take that value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sightOfEveryProgram, SightOfEveryProgram } from './whether_this_service_sees_every_program';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::{
    SightOfEveryProgram,
    sight_of_every_program,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_second_look::{
    SecondLook,
    why_the_worktree_stays,
};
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
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::forget_begun;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::keep_the_worktree;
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
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::{
    compared_with_of,
    why_this_is_another_worktree,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_git_and_pool::{
    the_pool_of,
    the_service_git,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_subvolume_delete::destroy_the_subvolume_of;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::{
    Registration,
    registered_worktree,
};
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
/// Import the rewriting of a `.git` file a killed removal deleted.
/// What:
///     `put_back_the_pointer_git_deleted` writes it only for the removal that began here.
/// Why:
///     The removal can then go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { putBackThePointerGitDeleted } from './putsBackThePointer';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_puts_back_the_pointer_git_deleted::put_back_the_pointer_git_deleted;
#[cfg(target_os = "linux")]
#[path = "worktree_remove_hand_over_managed_clone.rs"]
pub(crate) mod managed_clone;
use std::path::{
    Path,
    PathBuf,
};

/// Import the tag every log line of this subject carries.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::TAG;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;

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
pub(crate) fn delete_subvolume_of_with(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
) -> Verdict {
    // A record written for a renamed subvolume is the kernel's delete of a folder a removal already set aside,
    // so it judges no program.
    if item.branch_ref != WORKTREE_REMOVAL_REFERENCE
        && item.branch_ref != LEFTOVER_WORKTREE_REFERENCE
        && item.branch_ref != CUT_SHORT_REMOVAL_REFERENCE
    {
        return destroy_the_subvolume_of(item);
    }
    // What: the sight of every program, or the verdict that leaves the record for a service that has it.
    //       `match` takes the value out of `Ok`, and returns at once on `Err`.
    // Why:  the other two records remove a folder by this service's own judgement,
    //       and their functions take the sight, so neither can run without this answer.
    //       It is asked before anything else is read, a path that is "gone" included:
    //       a container may not see the folder at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sight: SightOfEveryProgram;
    // try { sight = sightOfEveryProgram(procRoot); } catch (why) { return leftForAServiceThatSees(why); }
    // ```
    // A removal cut short before Git ended the registration owes no deletion, so it is settled before the question of
    // sight: a service that cannot see every program would otherwise keep it waiting over nothing.
    if item.branch_ref == CUT_SHORT_REMOVAL_REFERENCE
        && !a_late_finish_is_owed(item.git_dir.as_path(), Path::new(item.parent.as_str()))
    {
        return Verdict::Done;
    }
    let sight: SightOfEveryProgram = match sight_of_every_program(proc_root) {
        Ok(found) => found,
        Err(why) => return Verdict::LeftForAServiceThatSees(why),
    };
    // A whole worktree is Git's own removal, and a kept leftover folder is compared with main in the background.
    if item.branch_ref == WORKTREE_REMOVAL_REFERENCE {
        return remove_the_worktree_of(given, item, &sight);
    }
    // A removal a command queued because a kill cut it short; with no record left there is nothing more to do.
    if item.branch_ref == CUT_SHORT_REMOVAL_REFERENCE {
        let target: PathBuf = PathBuf::from(item.parent.as_str());
        return finish_the_cut_short_removal(item.git_dir.as_path(), target.as_path(), &sight)
            .unwrap_or(Verdict::Done);
    }
    return delete_the_leftover_folder_with(given, item, &sight);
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
/// `sight` carries the process table the holder scan reads:
/// the release asks it of this machine's `/proc`,
/// and a control asks it of one of its fixture's own,
/// so a control's verdict is not decided by the programs the machine runs beside it.
/// A table that can no longer be read leaves the record queued rather than kept or removed.
///
/// `given` is the Git setup this removal runs its children in,
/// and `None` resolves this process's own Git,
/// which is the one the release's removal starts today;
/// a control hands in the setup of its fixture,
/// whose overlay names the fixture's cache place and turns the system configuration off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeTheWorktreeOf(given, item, sight): Verdict
/// ```
pub(crate) fn remove_the_worktree_of(
    given: Option<&GitContext>,
    item: &WorkItem,
    sight: &SightOfEveryProgram,
) -> Verdict {
    let target: PathBuf = PathBuf::from(item.parent.as_str());
    if !target.is_absolute() {
        return Verdict::Failed(format!(
            "the record names no absolute path to remove: {}",
            item.parent
        ));
    }
    if !target.exists() {
        debug(
            TAG,
            format!("{} is gone already; nothing to remove", target.display()).as_str(),
        );
        forget_begun(item.git_dir.as_path(), item.id().as_str());
        forget_a_gone_worktrees_held_record(item.git_dir.as_path(), target.as_path());
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::forget_kept(
            item.git_dir.as_path(),
            target.as_path(),
        );
        return Verdict::Done;
    }
    // A worktree whose earlier removal found its clone held is not tried again while a recorded holder still runs,
    // and is tried once every one of them is gone.
    if let Some(reason) =
        a_recorded_holder_keeps_this_removal(item.git_dir.as_path(), target.as_path())
    {
        return Verdict::Skipped(reason);
    }
    // The instant this removal's record is claimed and nothing of the worktree has been read yet: a control that holds
    // this point measures the wait for a hand-over, never a proof of this removal's.
    // A release build reads neither stall variable (`service_fault.rs`).
    // A removal killed after Git ended the registration is finished before the registration is asked for again.
    if let Some(ending) =
        finish_the_cut_short_removal(item.git_dir.as_path(), target.as_path(), sight)
    {
        return match ending {
            Verdict::Done => finished_removing(item, None, "a head with no branch"),
            other => other,
        };
    }
    // A removal killed inside Git's own deletion may have lost the worktree's `.git` file, without which the checks below
    // cannot ask Git about the worktree.
    // A pointer that could not be written, as on a full disk, leaves the removal to be tried again.
    if let Err(reason) = put_back_the_pointer_git_deleted(
        item.git_dir.as_path(),
        item.id().as_str(),
        target.as_path(),
    ) {
        return Verdict::Retry(reason);
    }
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::stall(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::WORKTREE_REMOVAL_CLAIMED);
    let registration: Registration =
        match registered_worktree(item.git_dir.as_path(), target.as_path()) {
            Ok(found) => found,
            // A directory the repository does not register under that path is no worktree this record may remove, and Git
            // would refuse to remove it too. The directory stands, so the person reads why on their next command as they read
            // it for every other worktree this service keeps, and the registration that would say which branch it held is
            // the reading that failed.
            Err(reason) => {
                return keep_the_worktree(item, target.as_path(), None, reason.as_str(), &[]);
            }
        };
    // A path names whatever stands there when this service runs, so the worktree in front of this removal has to be the
    // one the proof was made for: the hand-over wrote that worktree's identity beside the registration, and a worktree a
    // person added at the same path since is another directory with another identity.
    if let Some(why) =
        why_this_is_another_worktree(item, target.as_path(), registration.admin.as_path())
    {
        debug(TAG, format!("{why}").as_str());
        // A read failure can be temporary. Only a sweep that can prove
        // the registration changed may retire its retry.
        return Verdict::Skipped(why);
    }
    let branch: String = match crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::branch_of_registration(
        registration.admin.as_path(),
    ) {
        Some(branch) => branch,
        None => String::from("a head with no branch"),
    };
    // Read before Git deletes the worktree: the registration names the pool this worktree's shadow lives in, and a path
    //  that is gone names nothing.
    let pool: Option<(PathBuf, PathBuf)> = the_pool_of(target.as_path());
    let context: GitContext = match the_service_git(given, item) {
        Ok(found) => found,
        Err(reason) => return Verdict::Retry(reason),
    };
    // A commit a reference lock holds lives on the worktree's own reference and in its own Git directory, and the removal
    // deletes both. The sweep kept what was held when it ran; a batch that met a reference lock afterwards is held since.
    // A commit no reference can keep stops the removal, because nothing else would name it once the directory is gone.
    let kept: KeptCommits = keep_held_commits(item.git_dir.as_path(), &context);
    for line in &kept.said {
        log(format!("{line}").as_str());
    }
    if !kept.refused.is_empty() {
        return keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            kept.refused.join("\n").as_str(),
            kept.said.as_slice(),
        );
    }
    let Some(creation) = creation_for_removal(&item.git_dir, &registration.admin, &target) else {
        return keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            UNVERIFIED_CREATION,
            kept.said.as_slice(),
        );
    };
    if !creation.matches_request(&item.oid) {
        return Verdict::Skipped(String::from(
            "the queued removal belongs to a different worktree creation, so this registration stays",
        ));
    }
    let source: Option<PathBuf> = compared_with_of(registration.admin.as_path());
    // What: `match` takes the branch and commit, or the failure; a failure keeps the worktree.
    // Why:  they say which checkout the ignored files are compared with, whatever folder the hand-over wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const landedOn = queuedLanding(target, admin); // throws, then keep
    // ```
    let landed_on: Option<OwnedLanding> = match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry_queued_landing::queued_landing(
        target.as_path(),
        registration.admin.as_path(),
    ) {
        Ok(found) => found,
        Err(reason) => {
            return keep_the_worktree(
                item,
                target.as_path(),
                Some(registration.admin.as_path()),
                reason.as_str(),
                kept.said.as_slice(),
            );
        }
    };
    let remote_fetch_is_no_reason: bool = landed_on.is_some();
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: item.git_dir.as_path(),
        sight,
        // What: `as_ref` borrows the owned record and `map` hands it to the named method.
        // Why:  the look borrows both texts.
        landed_on: landed_on.as_ref().map(OwnedLanding::borrowed),
        source: source.as_deref(),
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
            // `if .. is_some()` guards this arm: a clone kept because the table was lost is not a kept worktree.
            Err(_why) if let Some(lost) = sight.lost() => Verdict::LeftForAServiceThatSees(lost),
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
    // What: the complete list of processes that keep this worktree, when processes kept it.
    // Why:  the person's message names only a few, and the service's log keeps every process once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let complete: string | undefined;
    // ```
    let mut complete: Option<String> = None;
    if let Some(why) = why_the_worktree_stays(
        &look,
        target.as_path(),
        registration.admin.as_path(),
        &creation,
        &mut complete,
    ) {
        // What: `if let Some(lost)` runs when the walk could not read the process table.
        // Why:  that is no answer about this worktree, so no kept notice settles the record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sight.lost() !== undefined) return leftForAServiceThatSees(sight.lost());
        // ```
        if let Some(lost) = sight.lost() {
            return Verdict::LeftForAServiceThatSees(lost);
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
        return keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            why.as_str(),
            kept.said.as_slice(),
        );
    }
    if let Err(reason) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry_queued_landing::check_queued_landing(
        &context,
        &item.git_dir,
        &target,
        &registration.admin,
    ) {
        return keep_the_worktree(
            item,
            &target,
            Some(&registration.admin),
            &reason,
            &kept.said,
        );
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
