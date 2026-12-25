//! What:
//!  Remove a worktree if every condition holds,
//!  and report how the attempt ended.
//!  The conditions are the ones Git's own unforced removal makes,
//!  plus the ones this program can answer for:
//!  the registration the directory belongs to and its lock,
//!  the condition that a process is not working in the worktree,
//!  the record a conversion leaves beside the worktree,
//!  the volumes below it that this program did not make,
//!  the `modules` folder a submodule's own repository stands in,
//!  the proof that it is clean,
//!  and the last look its caller takes.
//! Why:
//!   `LeftToGit` means Git has to do the removal and nothing was changed,
//!  so every condition is answered before one file is deleted,
//!  and each answer that leaves the removal to Git is a line in the journal.
//!  Each condition is answered by one function of its own
//!  (`worktree_remove_the_conditions_before_the_destroy.rs`),
//!  so the order they are asked in is read here.
//!  It is its own file because `worktree_remove.rs` reached the crate's length limit with it in,
//!  and because the ordered steps of one removal are one subject.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function removeWith(operations: RemoveOperations, request: RemoveRequest): Promise<RemoveOutcome>;
//! ```

// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{debug, warn};` imports the two log sinks
//           this file writes to.
// Why:      A check that leaves the removal to Git is a debug line, and a report the
//           person must read is a warning.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — the package's own logger, called by tag.
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
// What:     `use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::file_operations_that_never_follow_a_link::handle_path;` imports the path of a directory this
//           removal holds open, taken from the descriptor rather than from a name.
// Why:      The clear of the pools ahead of an add acts on the held administrative
//           directory, so it cannot be pointed at another one by a rename.
//
// In TS you'd write (pseudocode):
// ```ts
// import { handlePath } from '../fs_beneath';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
// What:     `use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::emptying_a_held_folder_step_by_step::Boundary;` imports the record of one
//           subvolume or mount point found below a directory.
// Why:      A volume this program did not make below the worktree decides whether the
//           removal goes around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type Boundary } from '../subvolume_remove_walk';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_ahead_pool::clear_the_pools_ahead_of_a_worktree;`
//           imports the clear of the snapshots one add made ahead of another.
// Why:      Those pools stand in the registration this removal empties after the
//           destroy, so they go first.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clearThePoolsAheadOfAWorktree } from './worktree_removal_clears_the_ahead_pool';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_ahead_pool::clear_the_pools_ahead_of_a_worktree;
// What:     `what_stands_below` is the walk below a worktree, `WhatStandsBelow` what it met;
//           `an_untold_worktree_below..` ask that answer about registrations that name no folder, and
//           `typed_refusal` words a refusal for a typed removal.
// Why:      A tree that holds a volume is never given to Git, and a tree that holds such a worktree stays.
//
// In TS you'd write (pseudocode):
// ```ts
// import { whatStandsBelow } from './worktree_removal_goes_around_a_foreign_volume';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::{
    WhatStandsBelow,
    what_stands_below,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_an_untold_registration_a_pointer_below_names::{
    an_untold_worktree_below,
    an_untold_worktree_below_a_tree_not_yet_walked,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::typed_refusal;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::{Held, hold};` imports the
//           directories one removal holds open, and the hold that opens them.
// Why:      The hold is what makes every later destroy and proof answer for the directories
//           that were proved.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hold, type Held } from './worktree_removal_holds_the_worktree';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::{
    Held,
    hold,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::{forget_destroy, record_destroy, record_destroyed};`
//           imports the record a destroy leaves before the kernel call, the line that
//           said the files left their path, and the removal of that record.
// Why:      A command killed between the destroy and the removal of the registration
//           leaves a state the next command finishes instead of one only
//           `git worktree prune` could.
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
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_takes_its_pending_deletions::{VolumesBelow, take_the_pending_deletions_below};`
//           imports the move of the subvolumes this program left inside a worktree, and
//           the three answers it gives: clear, foreign volumes found, or unreadable.
// Why:      What this program left goes out before the destroy, and what another
//           program put there is gone around or left to Git.
//
// In TS you'd write (pseudocode):
// ```ts
// import { takeThePendingDeletionsBelow, type VolumesBelow } from './worktree_removal_takes_its_pending_deletions';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_takes_its_pending_deletions::{
    VolumesBelow,
    take_the_pending_deletions_below,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::{RemoveOperations, REMOVAL_OPTION};`
//           imports the seam the checks are answered through, and the name of the
//           mount option that lets a regular user destroy a subvolume.
// Why:      Every check here is asked of the operations it was handed, so a control
//           runs the same order on a stand-in, and the mount option is what its answer
//           about the destroy is compared with.
//
// In TS you'd write (pseudocode):
// ```ts
// import { REMOVAL_OPTION, type RemoveOperations } from './worktree_remove_operations';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::{
    REMOVAL_OPTION,
    RemoveOperations,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;` imports the endings a
//           removal answers with.
// Why:      This file produces every one of them, and its caller reads which happened.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RemoveOutcome } from './worktree_remove_outcome';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;` imports the record of which
//           worktree registration a directory belongs to.
// Why:      Everything this file does is done for one registration and no other, and the first
//           condition below reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Registration } from './worktree_remove_registry';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_the_conditions_before_the_destroy::{...};` imports the one
//           function that answers each condition a removal asks before its destroy.
// Why:      Each answer is a subject of its own, and this file reads the order they are asked in
//           (`worktree_remove_the_conditions_before_the_destroy.rs`).
//
// In TS you'd write (pseudocode):
// ```ts
// import { aRegistrationThatIsServedAndUnlocked, noConversionRecordStandsBesideIt, noGitWorkIsLeftNamedByNothing, noGitWorkWasStrandedAfterTheProof, noProcessWorksInTheWorktree, noSubmoduleRepositoryStandsInTheRegistration, noWorktreeIsRegisteredInsideIt, noWorktreeWasAddedInsideItAfterTheProof, theNamesAndTheLockStillHold } from './worktree_remove_the_conditions_before_the_destroy';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_the_conditions_before_the_destroy::{
    a_registration_that_is_served_and_unlocked,
    no_conversion_record_stands_beside_it,
    no_cut_off_add_changed_before_the_destroy,
    no_git_work_is_left_named_by_nothing,
    no_git_work_was_stranded_after_the_proof,
    no_process_works_in_the_worktree,
    no_submodule_repository_stands_in_the_registration,
    no_worktree_is_registered_inside_it,
    no_worktree_was_added_inside_it_after_the_proof,
    the_names_and_the_lock_still_hold,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_clears_the_registration::finish;` imports the step
//           that clears a registration once the subvolume is gone.
// Why:      This file destroys the subvolume and hands the rest to that step, which the
//           around pass finishes a removal with too.
//
// In TS you'd write (pseudocode):
// ```ts
// import { finish } from './worktree_remove_clears_the_registration';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_clears_the_registration::finish;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_folder_a_removal_left::the_ending_of_a_finished_removal;`
//           imports the ending a removal of a subvolume worktree reports once its registration is
//           cleared.
// Why:      The name it freed is proved free there, because a program of this wrapper may be writing
//           into the worktree the destroy took.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theEndingOfAFinishedRemoval } from './worktree_removal_the_folder_a_removal_left';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_folder_a_removal_left::the_ending_of_a_finished_removal;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::{pending_deletion_report, snapshots_ahead_report};`
//           imports the words a removal ends with for the pending deletions, and for the
//           snapshots ahead of an add.
// Why:      A refusal is read by the person who asked for the removal, so its words are
//           one subject of their own and this file only chooses which to say.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pendingDeletionReport, snapshotsAheadReport } from './worktree_remove_reports';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::{
    pending_deletion_report,
    snapshots_ahead_report,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{RemoveRequest, TAG};`
//           imports what the removal was asked and the tag its log lines carry.
// Why:      Every check is answered for the plan the person named, and every line of
//           this subject writes the same tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TAG, type RemoveRequest } from './worktree_remove_request_and_last_look';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{
    RemoveRequest,
    TAG,
};
// What:     `use std::path::Path;` imports the borrowed path type. Its owned sibling is `PathBuf`,
//           and its text siblings are `&str` and `String`, which cannot hold a path that is not
//           UTF-8.
// Why:      The target and the registration's directory are lent to every condition, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// The last look before the destroy,
/// asked of a request its caller handed in.
#[path = "worktree_remove_last_look.rs"]
mod last_look;

/// What:
///  Remove the worktree if every condition holds;
/// report how it ended.
/// Why:
///   `LeftToGit` means Git has to do the removal,
/// and nothing was changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeWith(operations: RemoveOperations, request: RemoveRequest): Promise<RemoveOutcome>;
/// ```
pub fn remove_with(
    operations: &dyn RemoveOperations,
    request: &RemoveRequest<'_>,
) -> RemoveOutcome {
    let target: &Path = request.plan.target.as_path();
    // What:     the registration the directory belongs to, or the ending that leaves the removal to
    //           Git when no registration serves it or its lock stands.
    // Why:      every condition below is answered for that registration and no other.
    let registration: Registration =
        match a_registration_that_is_served_and_unlocked(request, target) {
            // What:     `Ok(found)` is the registration the condition answered.
            // Why:      the conditions below ask it for the registration's own Git directory.
            Ok(found) => found,
            // What:     `Err(outcome)` is the ending the condition answered, returned here
            //           unchanged.
            // Why:      Git decides, so this sequence has nothing left to ask.
            // What:     this arm matches only the outcome that hands the tree to real Git, and only when unforced.
            // Why:      Git's removal asks nothing about a worktree inside, so one whose registration names no folder
            //           is looked for before the tree is handed over.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (outcome === 'leftToGit' && !force) { const why = anUntoldWorktreeBelow(); if (why) return refused(why); }
            // ```
            Err(RemoveOutcome::LeftToGit) if !request.plan.force => {
                return match an_untold_worktree_below_a_tree_not_yet_walked(
                    request.common_dir,
                    target,
                ) {
                    Some(reason) => RemoveOutcome::Refused(typed_refusal(target, reason.as_str())),
                    None => RemoveOutcome::LeftToGit,
                };
            }
            Err(outcome) => return outcome,
        };
    // What:     whether a process works in the worktree. A build, an agent's session or a pager that
    //           stood there loses the folder and every file it holds at once, and the program fails
    //           the moment it opens a file.
    // Why:      it is asked before anything is handed to Git or destroyed, because both of those
    //           delete the tree, and a forced removal asks nothing.
    if let Some(outcome) = no_process_works_in_the_worktree(request, target, &registration) {
        return outcome;
    }
    // What:     whether the destroy would leave Git work named by nothing. A form this removal does
    //           not serve goes on to real Git, whose own removal deletes a commit only the
    //           worktree's `HEAD` names and an edit a mark hides without a word.
    // Why:      an unforced removal is refused here, and the forced one is the person's own
    //           instruction, which deletes the same set Git's own does.
    if let Some(outcome) = no_git_work_is_left_named_by_nothing(request, target, &registration) {
        return outcome;
    }
    // What:     whether a worktree this repository registers inside the one the person named goes
    //           with the destroy. It takes that worktree's checkout and its own Git directory, so
    //           its tracked edit and the record that names it are then named by nothing.
    // Why:      both landed routes ask this as the destroy comes, and a forced removal is the
    //           person's own instruction and asks nothing.
    if let Some(outcome) = no_worktree_is_registered_inside_it(request, target) {
        return outcome;
    }
    if !operations.is_subvolume_root(target) {
        debug(TAG, format!("{} is not a subvolume; Git removes it file by file unless a volume it did not make stands below it", target.display()).as_str());
    }
    // What:     whether a conversion left a record beside the worktree, which keeps it until the
    //           person finishes or discards the copy.
    // Why:      the copy is named by the journal in the registration this removal deletes, so a
    //           removal now would leave it behind with nothing to find it by.
    if let Some(outcome) = no_conversion_record_stands_beside_it(target, &registration) {
        return outcome;
    }
    let cut_off: bool = if request.plan.force {
        false
    } else {
        match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_cut_off_add_gate::the_worktree_is_an_add_cut_off_before_its_index(
            request.context,
            target,
            registration.admin.as_path(),
            request.common_dir,
        ) {
            Ok(found) => found,
            Err(reason) => return RemoveOutcome::Refused(reason),
        }
    };
    let destroy: bool = operations.is_subvolume_root(target) && operations.removal_allowed(target);
    if !destroy && operations.is_subvolume_root(target) {
        debug(
            TAG,
            format!(
                "the mount of {} lacks {REMOVAL_OPTION}; the worktree is removed file by file",
                target.display()
            )
            .as_str(),
        );
    }
    // A tree that holds a subvolume or a mount point this program did not make is never given to Git: Git's own removal
    // deletes what is mounted at a mount point, and it unlinks the files of a nested worktree before the kernel can refuse
    // anything. The look is the one every route makes, and it changes nothing.
    let below: WhatStandsBelow = what_stands_below(target);
    // What:     `!request.plan.force && let Some(reason) = ..` asks only for an unforced removal.
    // Why:      the same walk met the `.git` files inside, and one may name a registration that cannot say where its
    //           worktree is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!force) { const why = anUntoldWorktreeBelow(commonDir, below); if (why) return refused(why); }
    // ```
    if !request.plan.force
        && let Some(reason) = an_untold_worktree_below(request.common_dir, &below)
    {
        return RemoveOutcome::Refused(typed_refusal(target, reason.as_str()));
    }
    let foreign: Vec<Boundary> = below.volumes;
    if !destroy && foreign.is_empty() && !cut_off {
        return RemoveOutcome::LeftToGit;
    }
    let held: Held = match hold(target, &registration) {
        Ok(held) => held,
        Err(reason) => {
            debug(TAG, format!("{reason}; Git decides").as_str());
            return RemoveOutcome::LeftToGit;
        }
    };
    // A removal of this very worktree that was cut short inside its pass is finished by the same unforced command, and a tree
    // a pass left is refused in words that match it: both answers come from the record an earlier pass wrote and from what Git
    // reports about the tree.
    let continuation: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_around::Continuation =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_around::continuation_of(
            request,
            target,
            &registration,
            &held,
            foreign.as_slice(),
        );
    // Git's own removal makes the cleanliness proof only when the person did not force it (`remove_worktree` in
    // `builtin/worktree.c`: `if (!force) check_clean_worktree(wt, av[0])`), and a forced removal deletes the worktree
    // it was given whatever it holds, so the destroy answers for the same set of files.
    if !request.plan.force
        && !continuation.resuming
        && !cut_off
        && let Err(reason) =
            operations.check_clean(request, registration.admin.as_path(), request.common_dir)
    {
        if foreign.is_empty() {
            debug(
                TAG,
                format!(
                    "{} is not proven clean ({reason}); Git decides",
                    target.display()
                )
                .as_str(),
            );
            return RemoveOutcome::LeftToGit;
        }
        // The state a worktree is in the moment it was added makes the stat fields of its entries prove nothing, by Git's own
        // racy rule (a whole-second modification time that is not older than the index's), and the proof then refuses a tree
        // Git itself finds unchanged. Git settles such an entry by comparing it with the commit, and so does this program's own
        // proof that reads the files: the state is proven the same way this repository proves a conversion's tree, and no
        // worktree is removed on a cleanliness that was never proven.
        match operations.check_clean_by_content(request, registration.admin.as_path(), request.common_dir) {
            Ok(()) => debug(TAG, format!("the stat fields of {} proved nothing and its files are the ones the index names; the proof holds by content", target.display()).as_str()),
            Err(by_content) => {
                return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_around::refusal_beside_a_volume(request, target, &registration, foreign.as_slice(), continuation, by_content.as_str());
            }
        }
    }
    // What:     whether the names this removal holds open and the registration's lock still hold.
    // Why:      what the first look proved is what this destroy answers for.
    if let Some(outcome) = the_names_and_the_lock_still_hold(&held, &registration, cut_off) {
        return outcome;
    }
    // Git's own removal refuses a worktree whose Git directory holds a `modules` folder before it reads any file
    // (`validate_no_submodules`, called from `check_clean_worktree` in `builtin/worktree.c` at Git `v2.56.1`), because that
    //  folder is where `git submodule update` puts each submodule's own repository. The proof above refuses that state on a
    //  fresh pass, and this route then leaves the removal to Git, whose own words refuse it; a pass that resumes one an
    //  earlier command cut short makes no proof, and nothing may be destroyed for a worktree Git would not have touched.
    if let Some(outcome) =
        no_submodule_repository_stands_in_the_registration(request, target, &registration)
    {
        return outcome;
    }
    // The volumes below the tree are the removal's own decision, and this is where it is taken:
    // what this program left
    //  for its commit service is moved out,
    //  and anything else is left where it stands.
    let goes_around: bool =
        match take_the_pending_deletions_below(request.common_dir, &held, target) {
            Ok(VolumesBelow::Clear) => {
                if !destroy && !cut_off {
                    return RemoveOutcome::LeftToGit;
                }
                false
            }
            Ok(VolumesBelow::Foreign(_found)) => true,
            Ok(VolumesBelow::Unreadable(reason)) => {
                // A tree that cannot be read proves nothing either way, and the destroy is refused by the kernel for a subvolume
                // that contains another one; Git is not given a tree this program could not look at.
                debug(
                    TAG,
                    format!("{reason}; the destroy is the kernel's own decision").as_str(),
                );
                if !destroy && !cut_off {
                    return RemoveOutcome::LeftToGit;
                }
                false
            }
            Err(reason) => {
                let report: String = pending_deletion_report(target, reason.as_str());
                debug(TAG, report.as_str());
                return RemoveOutcome::Refused(report);
            }
        };
    // The snapshots ahead of an add are this program's own and stand in the registration the removal empties after the
    // destroy, so they go first: a pool that cannot be taken stops the removal while nothing has happened.
    if let Err(reason) =
        clear_the_pools_ahead_of_a_worktree(request.common_dir, handle_path(&held.admin).as_path())
    {
        let report: String =
            snapshots_ahead_report(target, registration.admin.as_path(), reason.as_str());
        debug(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    // Nothing this program does not own stands in the registration it is about to empty
    // (`worktree_removal_goes_around_a_foreign_volume.rs`).
    if let Err(report) =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::a_volume_it_cannot_take(
            target,
            &registration,
            &held,
        )
    {
        debug(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    // The walk and the clear above took time, and the destroy names the held subvolume, so the names and the lock are looked
    // at once more: what the first look proved is what this destroy answers for, and a lock or a swap since it is Git's.
    if let Some(outcome) = the_names_and_the_lock_still_hold(&held, &registration, cut_off) {
        return outcome;
    }
    // The caller's own last look comes after the proof of cleanliness and after every check above it: a worktree a command
    // added inside this one, or a record written into its Git directory, can arrive while that proof runs, and a caller
    // that read them before it proved this one clean has read them too early. Nothing is changed when it refuses.
    if let Err(reason) = last_look::before_the_destroy(request, target) {
        return RemoveOutcome::Refused(reason);
    }
    // What:     whether the proof and the caller's last look left Git work this destroy would leave
    //           named by nothing. A commit made on a detached `HEAD`, or a file written behind an
    //           `assume-unchanged` mark, in that window is that Git work.
    // Why:      an unforced removal may not destroy it, and a forced one is the person's own
    //           `--force`, which deletes the same set Git's own does.
    if let Some(outcome) = no_git_work_was_stranded_after_the_proof(request, target, &registration)
    {
        return outcome;
    }
    // What:     whether a command added a worktree inside this one in that window. It goes with the
    //           destroy exactly as one that stood there when the person's command began.
    // Why:      the registrations were read before the proof started Git, and asking again here is
    //           what keeps it, as it is on the sweep's own last look.
    if let Some(outcome) = no_worktree_was_added_inside_it_after_the_proof(request, target) {
        return outcome;
    }
    if cut_off
        && let Some(outcome) = no_cut_off_add_changed_before_the_destroy(
            request.context,
            target,
            registration.admin.as_path(),
            request.common_dir,
        )
    {
        return outcome;
    }
    // The entries this removal is about to take from the worktree are named in the repository's own log before anything of
    // them goes: a person whose ignored directory went with a worktree is told what stood there, and no command after the
    // removal could say it. The list is Git's own, so what the record names is what this removal takes.
    // The service can also retry an interrupted add after it falls back to Git.
    // That request has no landing callback and still needs the identity of the entries it named.
    let keep_record = cut_off || request.last_look.is_some();
    let recorded_deletions: Option<String> = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::record_the_entries_a_removal_takes_asking_for_a_fingerprint(request.context, request.common_dir, registration.admin.as_path(), target, keep_record);
    if goes_around {
        return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_around::go_around(request, &held, &registration);
    }
    if cut_off && !destroy {
        return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_cut_off_add_folder::remove_the_folder_of_the_cut_off_add(
            request,
            &held,
            &registration,
        );
    }
    // What is about to be destroyed is recorded before the kernel call, so a command killed between the destroy and the
    // removal of the registration leaves a state the next command can finish instead of one only `git worktree prune`
    // could. A record that cannot be written costs that finish and nothing else, so the destruction goes on.
    if let Err(reason) = record_destroy(
        request.common_dir,
        registration.id.as_os_str(),
        &held.admin_identity,
        target,
    ) {
        warn(TAG, format!("the destroy of {} is not recorded, so a command that dies before its registration is removed leaves it to `git worktree prune`: {reason}", target.display()).as_str());
    }
    // The subvolume is handed to the service when it can be: it is renamed inside the parent this removal holds, a durable record
    // names it, and the service's own call deletes it later, so the person waits for one rename and no kernel delete.
    let mut marked: bool = false;
    match operations.hand_over(
        request.context,
        request.common_dir,
        &held,
        target,
        registration.id.as_os_str(),
    ) {
        Ok(()) => debug(
            TAG,
            format!(
                "the subvolume of {} is recorded for the service's delete",
                target.display()
            )
            .as_str(),
        ),
        Err(why) => {
            debug(
                TAG,
                format!(
                    "{why}; the subvolume of {} is destroyed here",
                    target.display()
                )
                .as_str(),
            );
            // The kernel call is next and nothing marks it afterwards, so the record says now that the files leave this path:
            // a command killed inside the call leaves a marked record whose path is gone, which the next command finishes,
            // while a path that is still there is dropped with nothing changed (a review finding, F4).
            record_destroyed(request.common_dir, registration.id.as_os_str());
            marked = true;
            if let Err(error) = operations.destroy(&held) {
                debug(TAG, format!("the subvolume of {} was not destroyed ({error}); the tree is looked at again", target.display()).as_str());
                forget_destroy(request.common_dir, registration.id.as_os_str());
                // The destroy ran after the walk, and the two are not one step: a worktree added below this one since the
                // walk is what makes the kernel refuse the call (`ENOTEMPTY`), and Git's own removal would unlink that
                // worktree's files. A volume the tree holds now is gone around, and anything else is Git's, which is what
                // it was before this proof existed.
                match take_the_pending_deletions_below(request.common_dir, &held, target) {
                    Ok(VolumesBelow::Foreign(_found)) => {
                        return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_around::go_around(
                            request,
                            &held,
                            &registration,
                        );
                    }
                    Err(reason) => {
                        let report: String = pending_deletion_report(target, reason.as_str());
                        debug(TAG, report.as_str());
                        return RemoveOutcome::Refused(report);
                    }
                    Ok(VolumesBelow::Clear | VolumesBelow::Unreadable(_)) => {}
                }
                return RemoveOutcome::LeftToGitAfterRecording(recorded_deletions);
            }
        }
    }
    // Either the kernel call returned or the directory was renamed away, so the record now proves the files are gone from the
    // path the person named; only that proof lets a later command remove the registration.
    if !marked {
        record_destroyed(request.common_dir, registration.id.as_os_str());
    }
    let outcome: RemoveOutcome = finish(&held, &registration, request);
    // A removal that finished has nothing left for a later command; one that could not remove the registration keeps its
    // record, which is what the next command finishes. A finished removal proves the name it freed is free: a program of
    // this wrapper may be writing into the worktree it took, and a write whose own directories are made again puts the
    // folder back there (issue 6298).
    if outcome == RemoveOutcome::Removed {
        return the_ending_of_a_finished_removal(&held, &registration, request, marked);
    }
    return outcome;
}
