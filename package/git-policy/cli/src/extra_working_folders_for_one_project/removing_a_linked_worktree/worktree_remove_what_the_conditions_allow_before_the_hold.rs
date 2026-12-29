//! What:
//!  The conditions a removal asks before it holds the worktree,
//!  and the facts it goes on with to that hold.
//! Why:
//!  The registration,
//!  the process table,
//!  the Git work,
//!  a nested worktree,
//!  a conversion record,
//!  the cut-off add gate,
//!  the destroy decision and the volumes below the tree are asked in this order before anything is held or destroyed.
//!  It is its own file because `worktree_remove_when_every_condition_holds.rs` was at the crate's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const what = whatTheConditionsAllowBeforeTheHold(operations, request); // throws RemoveOutcome
//! ```

// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;`
//           imports the debug line sink this file writes to.
// Why:      The lines that say a tree is not a subvolume or lacks the mount option are journal lines.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — the package's own logger, called by tag.
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
// What:     `use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary;`
//           imports the record of one subvolume or mount point found below a directory.
// Why:      A volume this program did not make below the worktree decides whether the removal goes around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type Boundary } from '../subvolume_remove_walk';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::{WhatStandsBelow, what_stands_below};`
//           imports the walk below a worktree and what it met.
// Why:      A tree that holds a volume is never given to Git, and a nested worktree stays.
//
// In TS you'd write (pseudocode):
// ```ts
// import { whatStandsBelow, type WhatStandsBelow } from './worktree_removal_goes_around_a_foreign_volume';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::{
    WhatStandsBelow,
    what_stands_below,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_an_untold_registration_a_pointer_below_names::{an_untold_worktree_below, an_untold_worktree_below_a_tree_not_yet_walked};`
//           imports the two readings of a registration that names no folder.
// Why:      A tree whose registration cannot name its worktree stays instead of going to Git.
//
// In TS you'd write (pseudocode):
// ```ts
// import { anUntoldWorktreeBelow, anUntoldWorktreeBelowATreeNotYetWalked } from './worktree_removal_an_untold_registration_a_pointer_below_names';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_an_untold_registration_a_pointer_below_names::{
    an_untold_worktree_below,
    an_untold_worktree_below_a_tree_not_yet_walked,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::typed_refusal;`
//           imports the words a typed refusal prints about Git work a destroy would strand.
// Why:      An unforced removal refused before Git names the command that keeps the work.
//
// In TS you'd write (pseudocode):
// ```ts
// import { typedRefusal } from './worktree_removal_git_work_it_would_destroy';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::typed_refusal;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::{REMOVAL_OPTION, RemoveOperations};`
//           imports the seam the checks are answered through and the name of the mount option that lets a regular user destroy a subvolume.
// Why:      Every check here is asked of the operations it was handed, and the mount option words the missing-mount line.
//
// In TS you'd write (pseudocode):
// ```ts
// import { REMOVAL_OPTION, type RemoveOperations } from './worktree_remove_operations';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::{
    REMOVAL_OPTION,
    RemoveOperations,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;`
//           imports the endings a removal answers with.
// Why:      This step answers the ending that stops the removal or the facts it goes on with.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RemoveOutcome } from './worktree_remove_outcome';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;`
//           imports the record of which worktree registration a directory belongs to.
// Why:      Every condition here is answered for one registration and no other.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Registration } from './worktree_remove_registry';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_the_conditions_before_the_destroy::{a_registration_that_is_served_and_unlocked, no_conversion_record_stands_beside_it, no_git_work_is_left_named_by_nothing, no_process_works_in_the_worktree, no_worktree_is_registered_inside_it};`
//           imports the conditions a removal answers before holding the worktree.
// Why:      Each answer is a subject of its own, and this file reads the order they are asked in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aRegistrationThatIsServedAndUnlocked, noConversionRecordStandsBesideIt, noGitWorkIsLeftNamedByNothing, noProcessWorksInTheWorktree, noWorktreeIsRegisteredInsideIt } from './worktree_remove_the_conditions_before_the_destroy';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_the_conditions_before_the_destroy::{
    a_registration_that_is_served_and_unlocked,
    no_conversion_record_stands_beside_it,
    no_git_work_is_left_named_by_nothing,
    no_process_works_in_the_worktree,
    no_worktree_is_registered_inside_it,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{RemoveRequest, TAG};`
//           imports what the removal was asked and the tag its log lines carry.
// Why:      Every check is answered for the plan the person named, and every line of this step writes the same tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TAG, type RemoveRequest } from './worktree_remove_request_and_last_look';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{
    RemoveRequest,
    TAG,
};
// What:     `use std::path::Path;` imports the borrowed path type.
// Why:      The target is lent to every condition and never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// What:
///  What the conditions before the hold allow the removal to go on with.
/// Why:
///  The hold and the destroy need the registration,
///  the cut-off flag,
///  the destroy decision and the foreign volumes below the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalTheConditionsAllowToHold = {
///   registration: Registration; cutOff: boolean; destroy: boolean; foreign: Boundary[];
/// };
/// ```
pub(crate) struct RemovalTheConditionsAllowToHold {
    /// The registration the path belongs to.
    pub(crate) registration: Registration,
    /// Whether the worktree is an add cut off before its index.
    pub(crate) cut_off: bool,
    /// Whether this removal destroys the subvolume here.
    pub(crate) destroy: bool,
    /// The subvolumes or mount points below the tree this program did not make.
    pub(crate) foreign: Vec<Boundary>,
    /// Whether this removal may delete a plain worktree entry by entry with its record.
    pub(crate) plain_handover: bool,
}

/// What:
///  Answer the conditions a removal asks before it holds the worktree,
///  or the ending that stops it there.
/// Why:
///  The order of these conditions,
///  every early return and every line they write
///  stay exactly as they were when they stood at the top of the removal function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheConditionsAllowBeforeTheHold(operations: RemoveOperations, request: RemoveRequest): RemovalTheConditionsAllowToHold
/// ```
pub(crate) fn what_the_conditions_allow_before_the_hold(
    operations: &dyn RemoveOperations,
    request: &RemoveRequest<'_>,
) -> Result<RemovalTheConditionsAllowToHold, RemoveOutcome> {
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
                return Err(
                    match an_untold_worktree_below_a_tree_not_yet_walked(request.common_dir, target)
                    {
                        Some(reason) => {
                            RemoveOutcome::Refused(typed_refusal(target, reason.as_str()))
                        }
                        None => RemoveOutcome::LeftToGit,
                    },
                );
            }
            Err(outcome) => return Err(outcome),
        };
    // What:     whether a process works in the worktree. A build, an agent's session or a pager that
    //           stood there loses the folder and every file it holds at once, and the program fails
    //           the moment it opens a file.
    // Why:      it is asked before anything is handed to Git or destroyed, because both of those
    //           delete the tree, and a forced removal asks nothing.
    if let Some(outcome) = no_process_works_in_the_worktree(request, target, &registration) {
        return Err(outcome);
    }
    // What:     whether the destroy would leave Git work named by nothing. A form this removal does
    //           not serve goes on to real Git, whose own removal deletes a commit only the
    //           worktree's `HEAD` names and an edit a mark hides without a word.
    // Why:      an unforced removal is refused here, and the forced one is the person's own
    //           instruction, which deletes the same set Git's own does.
    if let Some(outcome) = no_git_work_is_left_named_by_nothing(request, target, &registration) {
        return Err(outcome);
    }
    // What:     whether the worktree holds files a worktree add set aside into its trash because somebody
    //           wrote them during the fill.
    // Why:      the trash is ignored, so real Git would delete the only copy without a word; an unforced
    //           removal refuses as it does for an untracked file, and a forced one is the person's own.
    if !request.plan.force
        && let Some(reason) =
            crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_kept_trash_files::why_written_trash_files_keep(
                target,
            )
    {
        return Err(RemoveOutcome::Refused(typed_refusal(
            target,
            reason.as_str(),
        )));
    }
    // What:     whether a worktree this repository registers inside the one the person named goes
    //           with the destroy. It takes that worktree's checkout and its own Git directory, so
    //           its tracked edit and the record that names it are then named by nothing.
    // Why:      both landed routes ask this as the destroy comes, and a forced removal is the
    //           person's own instruction and asks nothing.
    if let Some(outcome) = no_worktree_is_registered_inside_it(request, target) {
        return Err(outcome);
    }
    if !operations.is_subvolume_root(target) {
        debug(TAG, format!("{} is not a subvolume; Git removes it file by file unless a volume it did not make stands below it", target.display()).as_str());
    }
    // What:     whether a conversion left a record beside the worktree, which keeps it until the
    //           person finishes or discards the copy.
    // Why:      the copy is named by the journal in the registration this removal deletes, so a
    //           removal now would leave it behind with nothing to find it by.
    if let Some(outcome) = no_conversion_record_stands_beside_it(target, &registration) {
        return Err(outcome);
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
            Err(reason) => return Err(RemoveOutcome::Refused(reason)),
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
        return Err(RemoveOutcome::Refused(typed_refusal(
            target,
            reason.as_str(),
        )));
    }
    let foreign: Vec<Boundary> = below.volumes;
    let plain_handover: bool = !request.plan.force
        && !destroy
        && !cut_off
        && foreign.is_empty()
        && operations.plain_removal_allowed(target);
    if !destroy && foreign.is_empty() && !cut_off && !plain_handover {
        return Err(RemoveOutcome::LeftToGit);
    }
    return Ok(RemovalTheConditionsAllowToHold {
        registration,
        cut_off,
        destroy,
        foreign,
        plain_handover,
    });
}
