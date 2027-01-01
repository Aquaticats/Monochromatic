//! What:
//!  The proof-refusal fallback:
//!  deciding what became of the clone,
//!  finishing with Git's own checkout and naming the route that made the worktree.
//! Why:
//!  The accepted decision of 2026-11-22 requires a refused add to destroy only what it made and recorded,
//!  finish with Git's own checkout at the same slot,
//!  and say which route made the worktree and why the first was abandoned
//!  (`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md`).
//!  Issue 6974 bounds how many times the proof is tried before this fallback,
//!  and the last line it prints gives advice a person can follow at the same name.
//!  The fallback is split from the retry settle so each file holds one settle's order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = await finishWithGitsOwnCheckout(steps, record, reason);
//! ```

use super::add_proof_retry::{
    PROOF_ATTEMPT_BOUND,
    SettleNext,
    fallback_failed_line,
    fallback_route_line,
    settle_marker_tree,
};
use super::add_proof_kept_clone::{
    a_verified_mounted_clone_is_held,
    keep_the_clone_and_finish_the_worktree,
};
use super::add_proof_objects::{
    TheRecordedClone,
    destroy_the_added_objects,
};
use super::add_proof_untouched_clone::{
    AsItWasMade,
    unmount_the_added_clone_if_nobody_wrote_into_it,
};
use super::add_proof_set_the_refused_clone_aside::{
    AsideEnd,
    set_the_refused_clone_aside,
};
use super::add_route_report::end_step_with;
use super::add_route_run_end::TheAddsRepair;
use super::add_proof_fallback_checkout::{
    TheClonesFate,
    gits_own_checkout_ended,
    release_and_checkout_with_git,
};
use super::add_proof_fallback_finish::{
    finish_the_ignored_state_and_repair,
    remove_the_adds_records,
    what_the_worktree_has_and_what_comes,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_mount::{
    UnmountAskEnd,
    unmount_the_origin_snapshot,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_receipts::origin_snapshot_mount_path;
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    write_the_record,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::is_a_given_up_clone;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;

/// What:
///  Leave an attempted clone and its origin snapshot to the commit service
///  and finish the worktree with Git's own checkout when the root half never answered
///  and its mount could not be proved gone.
/// Why:
///  Nothing of the clone or snapshot is destroyed while a late mount may still come;
///  the clone is set aside with its records for the service,
///  and the worktree is still there.
///
/// # Errors
/// The clone cannot be set aside or unmounted,
/// or Git's own checkout refused.
pub(crate) fn finish_with_gits_own_checkout_leaving_the_clone(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<Vec<String>, StepRefusal> {
    // What: Git's own checkout already ended in this slot.
    // Why:  only the add's records are still owed, and running the checkout again would overwrite a person's work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gitsOwnCheckoutEnded(slotPath, slot, record)) { removeTheAddsRecords(steps); return []; }
    // ```
    if gits_own_checkout_ended(
        steps.route.destination.as_path(),
        steps.route.slot.as_str(),
        record,
    )? {
        let repair: TheAddsRepair = finish_the_ignored_state_and_repair(steps)?;
        remove_the_adds_records(steps)?;
        let has_node_modules: bool = steps.route.destination.join("node_modules").exists();
        let after: String = what_the_worktree_has_and_what_comes(&repair, true, has_node_modules);
        return Ok(vec![format!(
            "monochromatic-git-policy-cli: made the worktree at `{}` with Git's own checkout after the root half did not answer the origin snapshot mount request. {after}\n",
            steps.route.slot
        )]);
    }
    // What: the record says the add is settling before the clone is set aside.
    // Why:  a kill after the set-aside leaves a settling record whose recovery finishes the checkout
    //  instead of rolling back and trying to mount the clone over the checkout's files.
    if record.phase != Phase::Settling || record.settle_reason != Some(SettleReason::Proof) {
        record.phase = Phase::Settling;
        record.settle_reason = Some(SettleReason::Proof);
        write_the_record(steps, record)?;
    }
    steps.stops.after("leaving-clone-settling");
    match set_the_refused_clone_aside(steps, record)? {
        AsideEnd::SetAside => {}
        AsideEnd::Held => {
            return Err(StepRefusal::refused(String::from(
                "the attempted clone is held in another mount namespace and cannot be set aside for the commit service yet",
            )));
        }
        AsideEnd::NoCloneStands => {
            return Err(StepRefusal::refused(String::from(
                "the attempted clone no longer stands, so no worktree can be made from its slot",
            )));
        }
    }
    steps.stops.after("leaving-clone-set-aside");
    let mut lines: Vec<String> =
        release_and_checkout_with_git(steps, record, TheClonesFate::SetAside)?;
    steps.stops.after("leaving-clone-checked-out");
    let repair: TheAddsRepair = finish_the_ignored_state_and_repair(steps)?;
    remove_the_adds_records(steps)?;
    let has_node_modules: bool = steps.route.destination.join("node_modules").exists();
    let after: String = what_the_worktree_has_and_what_comes(&repair, true, has_node_modules);
    lines.push(format!(
        "monochromatic-git-policy-cli: made the worktree at `{}` with Git's own checkout after the root half did not answer the origin snapshot mount request. {after}\n",
        steps.route.slot
    ));
    return Ok(lines);
}

/// What:
///  How the proof-refusal fallback ended.
/// Why:
///  Git's own checkout outside the clone leaves lines a person reads after the claim is released,
///  while a clone another mount namespace held becomes the filled worktree the route finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FallbackEnd = { kind: 'fell-back'; lines: string[] } | { kind: 'filled'; trash?: PendingTrash };
/// ```
pub(crate) enum FallbackEnd {
    /// The clone and snapshot were destroyed and Git's own checkout made the worktree.
    FellBack(Vec<String>),
    /// The clone could not be put away and now stands as the filled worktree.
    Filled(Option<PendingTrash>),
}

/// What:
///  Destroy what this add made and finish the worktree with Git's own checkout at the same slot,
///  naming the route that made it and why the clone was abandoned.
/// Why:
///  The bound is spent or the settle was resumed after a kill;
///  the binding stays until the checkout succeeds,
///  so a failed step leaves a state the next add at the same name can continue.
///
/// # Errors
/// A step of the settle or Git's own checkout refused,
/// with the advice that names the next add at the same slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = await finishWithGitsOwnCheckout(steps, record, reason);
/// ```
pub(crate) fn finish_with_gits_own_checkout(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    reason: &str,
) -> Result<FallbackEnd, StepRefusal> {
    // What: Git's own checkout already ended in this slot.
    // Why:  only the add's records are still owed, and running the checkout again would overwrite a person's work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gitsOwnCheckoutEnded(slotPath, slot, record)) { removeTheAddsRecords(steps); return { kind: 'fell-back', lines: [] }; }
    // ```
    if gits_own_checkout_ended(
        steps.route.destination.as_path(),
        steps.route.slot.as_str(),
        record,
    )? {
        let left_for_service: bool = is_a_given_up_clone(
            steps.route.common_dir.as_path(),
            record.clone_dataset.as_str(),
        );
        let repair: TheAddsRepair = finish_the_ignored_state_and_repair(steps)?;
        remove_the_adds_records(steps)?;
        let has_node_modules: bool = steps.route.destination.join("node_modules").exists();
        let after: String =
            what_the_worktree_has_and_what_comes(&repair, left_for_service, has_node_modules);
        return Ok(FallbackEnd::FellBack(vec![fallback_route_line(
            steps.route.slot.as_str(),
            PROOF_ATTEMPT_BOUND,
            reason,
            after.as_str(),
        )]));
    }
    if record.phase != Phase::Settling || record.settle_reason != Some(SettleReason::Proof) {
        record.phase = Phase::Settling;
        record.settle_reason = Some(SettleReason::Proof);
        write_the_record(steps, record)?;
    }
    let started = begin_step("zfsProofFallback");
    fn run_the_fallback(
        steps: &Steps<'_>,
        record: &mut BindingRecord,
        reason: &str,
    ) -> Result<FallbackEnd, StepRefusal> {
        // What: whether this add's clone already stands in the set-aside folder for the commit service.
        // Why:  the clone was unmounted and its records copied there before this command began,
        //  so the slot is a half-filled checkout now and must not be asked to set the clone aside again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isAGivenUpClone(commonDir, record.cloneDataset)) return finishBesideTheSetAsideClone(steps, record);
        // ```
        let already_set_aside: bool = is_a_given_up_clone(
            steps.route.common_dir.as_path(),
            record.clone_dataset.as_str(),
        );
        if already_set_aside {
            steps
                .stops
                .hold("fallback-before-checkout")
                .map_err(StepRefusal::refused)?;
            steps.stops.after("fallback-before-checkout");
            // `?` stops the fallback when the checkout or a record removal refuses.
            let mut lines: Vec<String> =
                release_and_checkout_with_git(steps, record, TheClonesFate::SetAside)?;
            steps
                .stops
                .hold("fallback-checked-out")
                .map_err(StepRefusal::refused)?;
            steps.stops.after("fallback-checked-out");
            let repair: TheAddsRepair = finish_the_ignored_state_and_repair(steps)?;
            remove_the_adds_records(steps)?;
            let has_node_modules: bool = steps.route.destination.join("node_modules").exists();
            let after: String =
                what_the_worktree_has_and_what_comes(&repair, true, has_node_modules);
            lines.push(fallback_route_line(
                steps.route.slot.as_str(),
                PROOF_ATTEMPT_BOUND,
                reason,
                after.as_str(),
            ));
            // `FallbackEnd::FellBack` wraps the lines the person reads after the claim is released.
            return Ok(FallbackEnd::FellBack(lines));
        }
        let held_clone: bool = a_verified_mounted_clone_is_held(steps, record)?;
        let tree: Option<String> = settle_marker_tree(
            steps,
            record,
            SettleNext::Fallback,
            PROOF_ATTEMPT_BOUND,
            reason,
        )?;
        if held_clone {
            let trash: Option<PendingTrash> = keep_the_clone_and_finish_the_worktree(
                steps,
                record,
                reason,
                PROOF_ATTEMPT_BOUND,
                tree.as_deref(),
            )?;
            return Ok(FallbackEnd::Filled(trash));
        }
        // Nobody waits for a look at every entry: a clone the pool cannot show untouched at once is set aside.
        let made: AsItWasMade = unmount_the_added_clone_if_nobody_wrote_into_it(steps, record)?;
        // `mut` lets the two answers below change.
        let mut held: bool = made == AsItWasMade::Held;
        // The written space a later ask for the destroy compares with.
        let written_before_the_last_proof: Option<u64> = made.written_before_the_last_proof();
        // Whether the clone was set aside.
        let mut set_aside: bool = false;
        if made == AsItWasMade::ProveIt {
            // `match` takes the three ends apart.
            match set_the_refused_clone_aside(steps, record)? {
                AsideEnd::SetAside => set_aside = true,
                AsideEnd::Held => held = true,
                // Nothing stands to set aside, and the destroy below finds nothing either.
                AsideEnd::NoCloneStands => {}
            }
        }
        if held {
            let trash: Option<PendingTrash> = keep_the_clone_and_finish_the_worktree(
                steps,
                record,
                reason,
                PROOF_ATTEMPT_BOUND,
                tree.as_deref(),
            )?;
            return Ok(FallbackEnd::Filled(trash));
        }
        // What: the origin snapshot mount is asked to go before the clone that carries its request is destroyed.
        // Why:  the request property lives on the clone, and a still-mounted snapshot makes its destroy refuse busy.
        if origin_snapshot_mount_path(record.nonce.as_str()).is_dir() && record.clone_guid.is_some()
        {
            match unmount_the_origin_snapshot(steps, record)? {
                UnmountAskEnd::Gone => {}
                UnmountAskEnd::Left(mut line) => {
                    if !line.ends_with('\n') {
                        line.push('\n');
                    }
                    steps.out.borrow_mut().push(line);
                }
            }
        }
        // What became of the clone decides how the managed lock is released.
        let fate: TheClonesFate = if set_aside {
            TheClonesFate::SetAside
        } else {
            // A copy the pool keeps calling busy stays, and the fill mounts it again and makes the worktree of it.
            let destroyed: TheRecordedClone =
                destroy_the_added_objects(steps, record, written_before_the_last_proof)?;
            if destroyed == TheRecordedClone::StillBusy {
                let trash: Option<PendingTrash> = keep_the_clone_and_finish_the_worktree(
                    steps,
                    record,
                    reason,
                    PROOF_ATTEMPT_BOUND,
                    tree.as_deref(),
                )?;
                return Ok(FallbackEnd::Filled(trash));
            }
            TheClonesFate::Destroyed
        };
        steps
            .stops
            .hold("fallback-before-checkout")
            .map_err(StepRefusal::refused)?;
        steps.stops.after("fallback-before-checkout");
        let mut lines: Vec<String> = release_and_checkout_with_git(steps, record, fate)?;
        steps
            .stops
            .hold("fallback-checked-out")
            .map_err(StepRefusal::refused)?;
        steps.stops.after("fallback-checked-out");
        let repair: TheAddsRepair = finish_the_ignored_state_and_repair(steps)?;
        remove_the_adds_records(steps)?;
        let has_node_modules: bool = steps.route.destination.join("node_modules").exists();
        let after: String = what_the_worktree_has_and_what_comes(
            &repair,
            fate == TheClonesFate::SetAside,
            has_node_modules,
        );
        lines.push(fallback_route_line(
            steps.route.slot.as_str(),
            PROOF_ATTEMPT_BOUND,
            reason,
            after.as_str(),
        ));
        return Ok(FallbackEnd::FellBack(lines));
    }
    let result: Result<FallbackEnd, StepRefusal> =
        end_step_with(started, run_the_fallback(steps, record, reason));
    return match result {
        Ok(FallbackEnd::FellBack(lines)) => Ok(FallbackEnd::FellBack(lines)),
        Ok(FallbackEnd::Filled(trash)) => Ok(FallbackEnd::Filled(trash)),
        Err(failure) => {
            let code: i32 = match failure.code == 0 {
                true => REFUSED_EXIT_CODE,
                false => failure.code,
            };
            Err(StepRefusal {
                message: fallback_failed_line(steps.route.slot.as_str(), failure.message.as_str()),
                code,
                proof: false,
            })
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_fallback_tests.rs"]
mod tests;
