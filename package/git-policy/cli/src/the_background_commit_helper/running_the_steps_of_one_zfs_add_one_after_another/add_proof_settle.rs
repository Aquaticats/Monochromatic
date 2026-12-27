//! What:
//!  The two settles a proof refusal can take:
//!  settling this attempt's clone and snapshot to try a new record and snapshot,
//!  and settling them to finish the worktree with Git's own checkout.
//! Why:
//!  The accepted decision of 2026-11-22 requires the add to destroy only what it made and recorded
//!  (`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md`),
//!  and issue 6974 asks for a bounded second record and snapshot before that fallback.
//!  Both settles unmount the clone,
//!  destroy the clone and the origin snapshot by the identities the record names,
//!  and keep the slot folder and its Git registration so the next record's clone mounts at the same slot
//!  or Git's own checkout fills the same folder.
//!  A retry resets the binding to `registered` and removes the old capture and inventories;
//!  a fallback releases the managed lock,
//!  runs Git's own checkout at the same slot,
//!  and removes the binding last.
//!  The marker written before the first destructive step lets the next add finish either settle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await settleThisAttemptForARetry(steps, record, reason, attempt);
//! const lines = await finishWithGitsOwnCheckout(steps, record, reason);
//! ```

use super::add_proof_kept_path::remove_kept_path;
use super::add_proof_compare_clone_removal_cleanup::destroy_the_adds_origin_snapshot;
use super::add_proof_fallback::{
    FallbackEnd,
    finish_with_gits_own_checkout,
};
use super::add_proof_fallback_checkout::{
    TheClonesFate,
    finish_the_ignored_state_and_repair,
    gits_own_checkout_ended,
    release_and_checkout_with_git,
    remove_the_adds_records,
    what_the_worktree_has_and_what_comes,
};
use super::add_route_run_end::TheAddsRepair;
use super::add_proof_retry::settled_fallback_line;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::is_a_given_up_clone;
use super::add_proof_fallback_safe_checkout::hold_fallback_step;
use super::add_proof_left_over_comparison_clone::{
    AnUnansweredHandler,
    hand_over_a_second_clone_that_will_not_go,
};
use super::add_proof_objects::{
    TheRecordedClone,
    destroy_the_added_clone_unless_it_stays_busy,
    remove_a_record,
};
use super::add_proof_untouched_clone::{
    AsItWasMade,
    unmount_the_added_clone_if_nobody_wrote_into_it,
};
use super::add_proof_set_the_refused_clone_aside::{
    AsideEnd,
    give_the_add_new_names,
    set_the_refused_clone_aside,
};
use super::add_proof_kept_clone::{
    KeptCloneFill,
    a_verified_mounted_clone_is_held,
    keep_the_clone_and_finish_the_worktree,

    resume_the_kept_clone,
};
use super::add_proof_retry::{
    SettleNext,
    read_settle_marker,
    remove_settle_marker,
    settle_marker_tree,
    settle_refused_line,
};
use super::add_route_report::end_step_with;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_mount::{
    UnmountAskEnd,
    unmount_the_origin_snapshot,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_receipts::origin_snapshot_mount_path;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    write_the_record,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    clone_inventory_name,
    origin_inventory_name,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;

/// What:
///  How one retry settle ended.
/// Why:
///  A settled clone lets the attempt loop run its next attempt,
///  and a clone another mount namespace held is filled in place as the route's worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetrySettleEnd = 'retry' | { filled: Option<PendingTrash> };
/// ```
pub(crate) enum RetrySettleEnd {
    /// The clone and snapshot were settled for a new attempt.
    Retry,
    /// A second clone of the comparison would not go,
    /// so Git's own checkout made the worktree and left its lines.
    FellBack(Vec<String>),
    /// The clone could not be put away and now stands as the filled worktree.
    Filled(Box<Option<PendingTrash>>),
}

/// What:
///  What continuing a proof settle at the start of a command produced.
/// Why:
///  The route either has nothing to resume,
///  or has a filled worktree to finish,
///  or fell back to Git's own checkout and has lines to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResumedSettle = { kind: 'nothing' } | { kind: 'filled'; trash?: PendingTrash } | { kind: 'fell-back'; lines: string[] };
/// ```
pub(crate) enum ResumedSettle {
    /// No proof settle stood,
    /// or the worktree was already whole.
    Nothing,
    /// The kept clone's fill finished and the route finishes the add.
    Filled(Option<PendingTrash>),
    /// The fallback finished with Git's own checkout and left its lines.
    FellBack(Vec<String>),
}

/// What:
///  Settle this attempt's clone and snapshot and leave the record ready for a new capture and snapshot.
/// Why:
///  The retry keeps the slot folder,
///  its identity and its Git registration,
///  and resets every field the new clone and snapshot prove.
///  Each write leaves a valid phase,
///  so a kill during the settle is finished by the next add through the settle marker.
///
/// # Errors
/// The marker cannot be written,
/// the clone cannot be unmounted or destroyed,
/// the snapshot cannot be destroyed,
/// or a record cannot be written or removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await settleThisAttemptForARetry(steps, record, reason, attempt);
/// ```
pub(crate) fn settle_this_attempt_for_a_retry(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    reason: &str,
    attempt: u32,
) -> Result<RetrySettleEnd, StepRefusal> {
    // What: a resumed retry settle killed after its snapshot destroy left `registered` with no fields,
    //  and one killed after its clone destroy wrote `snapshotted` without clone fields.
    // Why:  the parser refuses a `settling` write without a clone GUID, so this state continues the cleanup it stopped in.
    let stopped_after_the_clone_or_snapshot_was_forgotten: bool = record.phase == Phase::Registered
        || (record.phase == Phase::Snapshotted && record.clone_guid.is_none());
    if stopped_after_the_clone_or_snapshot_was_forgotten {
        return_the_slot_to_registered(steps, record)?;
        return Ok(RetrySettleEnd::Retry);
    }
    if record.phase != Phase::Settling || record.settle_reason != Some(SettleReason::Proof) {
        record.phase = Phase::Settling;
        record.settle_reason = Some(SettleReason::Proof);
        write_the_record(steps, record)?;
    }
    let result: Result<RetrySettleEnd, StepRefusal> = end_step_with(
        begin_step("zfsProofRetrySettle"),
        run_the_retry_settle(steps, record, reason, attempt),
    );
    return match result {
        Ok(end) => Ok(end),
        Err(failure) => Err(StepRefusal {
            message: settle_refused_line(steps.route.slot.as_str(), failure.message.as_str()),
            code: failure.code,
            proof: false,
        }),
    };
}

/// What:
///  Run one retry settle's steps after the record names the settling phase.
/// Why:
///  `end_step_with` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheRetrySettle(steps, record, reason, attempt): RetrySettleEnd {
///   const held = aVerifiedMountedCloneIsHeld(steps, record);
///   if (held) return { kind: 'filled' };
///   unmountOrDestroy(steps, record); return { kind: 'retry' };
/// }
/// ```
fn run_the_retry_settle(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    reason: &str,
    attempt: u32,
) -> Result<RetrySettleEnd, StepRefusal> {
    // What: Git's own checkout already ended in this slot.
    // Why:  only the add's records are still owed, and rerunning the settle must not touch the person's work.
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
        return Ok(RetrySettleEnd::FellBack(vec![settled_fallback_line(
            steps.route.slot.as_str(),
            "the proof retry settle ended with Git's own checkout",
            reason,
            after.as_str(),
        )]));
    }
    let held_clone: bool = a_verified_mounted_clone_is_held(steps, record)?;
    // What: the origin snapshot mount is asked to go before the clone that carries its request is destroyed.
    // Why:  the request property lives on the clone, and a still-mounted snapshot makes its destroy refuse busy.
    if origin_snapshot_mount_path(record.nonce.as_str()).is_dir() && record.clone_guid.is_some() {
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
    let tree: Option<String> =
        settle_marker_tree(steps, record, SettleNext::Retry, attempt, reason)?;
    if held_clone {
        let trash: Option<PendingTrash> = keep_the_clone_and_finish_the_worktree(
            steps,
            record,
            reason,
            attempt,
            tree.as_deref(),
        )?;
        return Ok(RetrySettleEnd::Filled(Box::new(trash)));
    }
    // Nobody waits for a look at every entry: a clone the pool cannot show untouched at once is set aside.
    let made: AsItWasMade = unmount_the_added_clone_if_nobody_wrote_into_it(steps, record)?;
    // `mut` lets the two answers below change.
    let mut held: bool = made == AsItWasMade::Held;
    // The written space a later ask for the destroy compares with, read before the proof that lets the copy go.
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
            attempt,
            tree.as_deref(),
        )?;
        return Ok(RetrySettleEnd::Filled(Box::new(trash)));
    }
    if set_aside {
        start_over_beside_the_set_aside_clone(steps, record)?;
        return Ok(RetrySettleEnd::Retry);
    }
    // A clone the pool keeps calling busy after the wait becomes the worktree, as one that could not be
    // unmounted does: the fill mounts it at its slot again and proves its tree first.
    if destroy_the_added_clone_unless_it_stays_busy(steps, record, written_before_the_last_proof)?
        == TheRecordedClone::StillBusy
    {
        let trash: Option<PendingTrash> = keep_the_clone_and_finish_the_worktree(
            steps,
            record,
            reason,
            attempt,
            tree.as_deref(),
        )?;
        return Ok(RetrySettleEnd::Filled(Box::new(trash)));
    }
    // A second clone that will not go depends on the origin snapshot, whose name the next attempt would
    // take again, so the worktree is finished by Git's own checkout and the service removes both later.
    if hand_over_a_second_clone_that_will_not_go(
        steps.device,
        record,
        AnUnansweredHandler::EndsTheAdd,
    )
    .map_err(StepRefusal::refused)?
    {
        hold_fallback_step(steps, "fallback-before-checkout")?;
        steps.stops.after("fallback-before-checkout");
        let mut lines: Vec<String> =
            release_and_checkout_with_git(steps, record, TheClonesFate::Destroyed)?;
        hold_fallback_step(steps, "fallback-checked-out")?;
        steps.stops.after("fallback-checked-out");
        let repair: TheAddsRepair = finish_the_ignored_state_and_repair(steps)?;
        remove_the_adds_records(steps)?;
        let has_node_modules: bool = steps.route.destination.join("node_modules").exists();
        let after: String = what_the_worktree_has_and_what_comes(&repair, false, has_node_modules);
        lines.push(settled_fallback_line(
            steps.route.slot.as_str(),
            "the second clone made to compare the slot could not go",
            reason,
            after.as_str(),
        ));
        return Ok(RetrySettleEnd::FellBack(lines));
    }
    return_the_slot_to_registered(steps, record)?;
    return Ok(RetrySettleEnd::Retry);
}

/// What:
///  Clear this attempt's clone fields and destroy what it made after its clone is gone,
///  ending at `registered` with every record of the attempt removed.
/// Why:
///  Both a running retry settle and a later add that resumes one stopped between its writes finish this same tail,
///  and the clone fields go before the phase that drops them.
///
/// # Errors
/// The clone inventory cannot be removed,
/// the origin snapshot cannot be destroyed,
/// or a record cannot be written or removed.
fn return_the_slot_to_registered(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    // What: a record that still names its clone moves to `snapshotted` with the clone fields cleared.
    // Why:  the parser refuses `registered` while origin fields stand and `settling` without a clone GUID,
    //  so this write is the valid step between destroying the clone and destroying the snapshot.
    let clone_fields_stand: bool = record.clone_guid.is_some()
        && matches!(
            record.phase,
            Phase::Mounted | Phase::Cloned | Phase::Settling | Phase::Snapshotted
        );
    if clone_fields_stand {
        record.phase = Phase::Snapshotted;
        record.settle_reason = None;
        record.clone_guid = None;
        record.clone_createtxg = None;
        write_the_record(steps, record)?;
        // What: a control's stop between the two writes kills the add here.
        // Why:  the next add meets `snapshotted` without clone fields and finishes this tail.
        steps.stops.after("retry-clone-forgotten");
    }
    remove_a_record(
        steps.home_path,
        clone_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    destroy_the_adds_origin_snapshot(steps.device, record).map_err(StepRefusal::refused)?;
    // What: the origin snapshot fields go with the phase that no longer names a snapshot.
    // Why:  a `registered` record carrying origin fields is one the parser refuses.
    if record.phase != Phase::Registered || record.origin_snapshot_guid.is_some() {
        record.phase = Phase::Registered;
        record.settle_reason = None;
        record.origin_snapshot_guid = None;
        record.origin_snapshot_createtxg = None;
        record.origin_dataset = None;
        record.origin_dataset_guid = None;
        write_the_record(steps, record)?;
    }
    remove_a_record(
        steps.home_path,
        origin_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_capture(steps.home_path, steps.route.slot.as_str());
    remove_kept_path(steps.home_path, steps.route.slot.as_str());
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot(steps.home_path, steps.route.slot.as_str());
    remove_settle_marker(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?;
    return Ok(());
}

/// What:
///  Take away this attempt's own records and give the add new names,
///  leaving the set-aside clone,
///  its origin snapshot and its records to the commit service.
/// Why:
///  The next attempt takes a new capture,
///  snapshot and clone,
///  and none of them may read what was recorded for the clone set aside.
///  The settle marker goes last,
///  so a kill in between is finished by the next add.
///
/// # Errors
/// A record cannot be removed or written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startOverBesideTheSetAsideClone(steps: Steps, record: BindingRecord): void
/// ```
fn start_over_beside_the_set_aside_clone(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    // `as_str` lends the slot's name.
    let slot: &str = steps.route.slot.as_str();
    remove_a_record(steps.home_path, clone_inventory_name(slot).as_str())?;
    remove_a_record(steps.home_path, origin_inventory_name(slot).as_str())?;
    remove_capture(steps.home_path, slot);
    remove_kept_path(steps.home_path, slot);
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot(steps.home_path, slot);
    // `map_err` turns a refusal's text into the step's refusal.
    give_the_add_new_names(slot, record).map_err(StepRefusal::refused)?;
    write_the_record(steps, record)?;
    remove_settle_marker(steps.home_path, slot).map_err(StepRefusal::refused)?;
    return Ok(());
}

/// What:
///  Continue the settle a killed add left,
///  or nothing when no proof settle stands.
/// Why:
///  The marker names whether the killed command was retrying or falling back,
///  and a binding at `settling` with reason `proof` and no marker is a settle killed
///  between the record's write and the marker's publication.
///  A retry's cleanup leaves the record at `registered` for the usual steps to run again;
///  a fallback finishes and answers the lines the route prints.
///
/// # Errors
/// The settle marker cannot be read,
/// or the continued settle refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fellBack = await resumeAProofSettle(steps, record); // null: no proof settle stood
/// ```
pub(crate) fn resume_a_proof_settle(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<ResumedSettle, StepRefusal> {
    if let Some(marker) =
        read_settle_marker(steps.home_path, steps.route.slot.as_str(), &record.nonce)
            .map_err(StepRefusal::refused)?
    {
        return match marker.next {
            SettleNext::Retry => match settle_this_attempt_for_a_retry(
                steps,
                record,
                marker.reason.as_str(),
                marker.attempt,
            )? {
                RetrySettleEnd::Retry => Ok(ResumedSettle::Nothing),
                RetrySettleEnd::FellBack(lines) => Ok(ResumedSettle::FellBack(lines)),
                RetrySettleEnd::Filled(trash) => Ok(ResumedSettle::Filled(*trash)),
            },
            SettleNext::Fallback => {
                match finish_with_gits_own_checkout(steps, record, marker.reason.as_str())? {
                    FallbackEnd::FellBack(lines) => Ok(ResumedSettle::FellBack(lines)),
                    FallbackEnd::Filled(trash) => Ok(ResumedSettle::Filled(trash)),
                }
            }
            SettleNext::Fill => match resume_the_kept_clone(steps, record, marker.tree.as_deref())?
            {
                KeptCloneFill::Filled(trash) => Ok(ResumedSettle::Filled(*trash)),
                KeptCloneFill::AlreadyFilled => Ok(ResumedSettle::Nothing),
            },
        };
    }
    if record.phase == Phase::Settling && record.settle_reason == Some(SettleReason::Proof) {
        let reason: String =
            String::from("a killed command left the slot settling; the add continues its fallback");
        return match finish_with_gits_own_checkout(steps, record, reason.as_str())? {
            FallbackEnd::FellBack(lines) => Ok(ResumedSettle::FellBack(lines)),
            FallbackEnd::Filled(trash) => Ok(ResumedSettle::Filled(trash)),
        };
    }
    return Ok(ResumedSettle::Nothing);
}
