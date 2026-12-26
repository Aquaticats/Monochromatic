//! The commit service's unforced removal of a newly proven ZFS clone.

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::{
    Creation,
    creation_for_removal,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::{
    worktree_removal_second_look::{
        SecondLook,
        why_the_worktree_stays,
    },
    worktree_remove_hand_over_records_beside_the_registration::why_this_is_another_worktree,
    worktree_remove_registry::registered_worktree,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the sight a removal the service makes by itself carries.
/// What:
///  `SightOfEveryProgram` is proof that the service asked whether it sees every program.
/// Why:
///  The check that runs later owns a copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SightOfEveryProgram } from './whether_this_service_sees_every_program';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::SightOfEveryProgram;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use std::path::Path;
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
/// What:
///  `Landed` is the same pair as borrowed text.
/// Why:
///  Its method makes the owned copy the check keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Landed } from './worktree_removal_the_checkout_a_landed_commit_is_compared_in';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_a_landed_commit_is_compared_in::Landed;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::{
    a_worktrees_cleanliness_sentence::a_worktrees_cleanliness_sentence,
    the_removals_cancelling,
};
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::{
    TheLiveCleanliness, TheSlotToCheck, TheSlotsCleanliness,
};

/// What:
///  The owned facts one managed clone removal checks before it asks for the removal.
/// Why:
///  `remove_after_check` asks a `'static` callback,
///  so its closure owns this state instead of borrowing the frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagedCloneCheck = { context; commonDir; sight; landedOn; source; target; admin; creation; slot; item };
/// ```
struct ManagedCloneCheck {
    context: GitContext,
    common_dir: std::path::PathBuf,
    sight: SightOfEveryProgram,
    landed_on: Option<OwnedLanding>,
    source: Option<std::path::PathBuf>,
    target: std::path::PathBuf,
    admin: std::path::PathBuf,
    creation: Creation,
    slot: String,
    item: WorkItem,
}

/// What:
///  Give a `'static` before-removal check the shape `remove_after_check` asks for.
/// Why:
///  The closure ends here,
///  where its callee requires `'static`,
///  rather than at a borrowed `&dyn Fn` argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boxedBeforeRemoval(check: () => void): () => void { return check; }
/// ```
fn boxed_before_removal<Check>(check: Check) -> Box<dyn Fn() -> Result<(), String>>
where
    Check: Fn() -> Result<(), String> + 'static,
{
    return Box::new(check);
}

/// What:
///  Check that a managed clone may still be removed.
/// Why:
///  The removals around a foreign volume and Git's ordinary removal carry no clone identity proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTheManagedCloneBeforeRemoval(state) { ... }
/// ```
fn check_the_managed_clone_before_removal(state: &ManagedCloneCheck) -> Result<(), String> {
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::what_stands_below;
    let look = SecondLook {
        context: &state.context,
        common_dir: state.common_dir.as_path(),
        sight: &state.sight,
        // What: `as_ref` borrows the owned record and `map` hands it to the named method.
        // Why:  the look borrows both texts.
        landed_on: state.landed_on.as_ref().map(OwnedLanding::borrowed),
        source: state.source.as_deref(),
    };
    let item = &state.item;
    let target = state.target.as_path();
    let admin = state.admin.as_path();
    let creation = &state.creation;
    let common = state.common_dir.as_path();
    let slot = state.slot.as_str();
    // What: the complete list of processes that keep this worktree, when processes kept it.
    // Why:  the person's message names only a few, and the service's log keeps every process once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let complete: string | undefined;
    // ```
    let mut complete: Option<String> = None;
    if let Some(why) = why_the_worktree_stays(&look, target, admin, creation, &mut complete) {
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
        return Err(why);
    }
    let below: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::WhatStandsBelow =
        what_stands_below(target);
    // What:     `if let Some(why) = ..` runs the block only when the question answered a reason.
    // Why:      a folder inside whose registration names no folder is a worktree the destroy would take.
    if let Some(why) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_an_untold_registration_a_pointer_below_names::an_untold_worktree_below(common, &below) {
        return Err(why);
    }
    if !below.volumes.is_empty() {
        return Err(String::from(
            "a separate volume stands inside the ZFS clone",
        ));
    }
    let cleanliness = TheLiveCleanliness {
        context: look.context,
    };
    let places = TheSlotToCheck {
        slot: target,
        registration: admin,
        common_dir: common,
    };
    check_clone_contents(
        look.context,
        slot,
        &places,
        &cleanliness,
        look.landed_on.is_some(),
    )?;

    // What: read the identity again after the potentially long content check.
    // Why: the removal is allowed only for the registration, binding and lock the merge authorized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (creationForRemoval(common, admin, target) !== expected) return refuse()
    // ```
    if registered_worktree(common, target)?.admin != admin
        || why_this_is_another_worktree(item, target, admin).is_some()
        || creation_for_removal(common, admin, target).as_ref() != Some(creation)
    {
        return Err(String::from(
            "the clone, registration or lock changed during the removal checks",
        ));
    }
    // The clean-tree and process scans can outlast the merge they started for.
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry_queued_landing::check_queued_landing(
        look.context, common, target, admin,
    )?;
    // Name each ignored entry before unmounting the clone takes away the last chance to read it.
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::record_the_entries_a_removal_takes_for_service_work(
        look.context, common, admin, target, item,
    );
    return Ok(());
}

/// What:
///  Run only the unforced,
///  managed removal for a fresh clone the merge handed over.
/// Why:
///  Git's ordinary removal and the removal around a foreign volume have no clone identity proof.
///  A refusal here must end this attempt,
///  even if the registration becomes a plain worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = removeAfterCheck(common, slot, noForce, () => checkStillSafe())
/// if (!result.finished) keep(result.reason)
/// ```
pub(super) fn remove_the_queued_clone(
    look: &SecondLook<'_>,
    item: &WorkItem,
    target: &Path,
    admin: &Path,
    creation: &Creation,
) -> Result<(), String> {
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::{
        proving_a_zfs_clone_may_be_removed::{
            removal_command_path::{REMOVED_EXIT_CODE, remove_after_check},
            removal_force::RemovalForce,
        },
        removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::TheForcedArmThisBuildHas,
    };

    let common = look.common_dir;
    let slot = slot_of(target)?;
    let state = ManagedCloneCheck {
        context: look.context.clone(),
        common_dir: look.common_dir.to_path_buf(),
        // The copy shares what it notes with the handler's own sight.
        sight: look.sight.clone(),
        // What: `map` hands the borrowed pair to the named method, which copies both texts.
        // Why:  the check outlives the look it was made from.
        landed_on: look.landed_on.map(Landed::owned),
        source: look.source.map(Path::to_path_buf),
        target: target.to_path_buf(),
        admin: admin.to_path_buf(),
        creation: creation.clone(),
        slot: slot.clone(),
        item: item.clone(),
    };
    let check = boxed_before_removal(move || {
        return check_the_managed_clone_before_removal(&state);
    });
    let answer = remove_after_check(
        common,
        &slot,
        the_removals_cancelling(),
        RemovalForce::none(),
        &TheForcedArmThisBuildHas,
        check.as_ref(),
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        // No wait: this service keeps the worktree and comes back to it at a later sweep,
        // and its queue holds other work.
        None,
    );
    if answer.code != REMOVED_EXIT_CODE
        || !matches!(target.try_exists(), Ok(false))
        || !matches!(admin.try_exists(), Ok(false))
    {
        return Err(answer.lines);
    }
    log(answer.lines.trim_end());
    return Ok(());
}

/// The same content proof as a manual unforced removal,
/// with a controlled scan for the case where Git work changes during that proof.
pub(crate) fn check_clone_contents(
    context: &GitContext,
    slot: &str,
    places: &TheSlotToCheck<'_>,
    scan: &dyn TheSlotsCleanliness,
    remote_fetch_is_no_reason: bool,
) -> Result<(), String> {
    match scan.the_slot_is_clean(places) {
        Ok(()) => {}
        Err(refusal) => {
            return Err(a_worktrees_cleanliness_sentence(slot, &refusal));
        }
    }
    // What: ask again about detached commits and edits hidden by index flags.
    // Why: Git can create new work during a scan without changing the registration or any visible bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gitWorkItWouldDestroy(context, places)) return keep()
    // ```
    if let Some(why) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy(
        context,
        places.common_dir,
        places.slot,
        places.registration,
        remote_fetch_is_no_reason,
    ) {
        return Err(why);
    }
    return Ok(());
}
