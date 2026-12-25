//! What:
//!  Finishing the worktree from the clone a refused attempt already made,
//!  when another mount namespace holds that clone so the handler refuses to unmount it.
//! Why:
//!  The handler's holder refusal stops an ordinary unmount before its first mount call,
//!  so the clone and its snapshot cannot be put away while that process holds its copy of the mount.
//!  The add waits for a holder that may be passing under the removal's own limit;
//!  one that stays past it,
//!  whether it keeps the unmount or the destroy refused,
//!  is not ended and the clone is not unmounted from under it,
//!  so the clone stays mounted and becomes the worktree:
//!  the add marks the fill's proof waived for this held clone,
//!  resets the binding to mounted,
//!  and runs the same fill a proven clone gets,
//!  whose restore makes Git's own checkout of the asked commit and whose own checks prove the finished tree.
//!  The settle marker stays at `next=fill` until the fill is whole,
//!  so a kill leaves a state the next add resumes instead of unmounting a partially written clone.
//! Gotcha:
//!  The tree digest is checked before the fill starts,
//!  so a person's write into the half-made worktree is kept and named;
//!  once the fill starts,
//!  its own work is what writes the tree and its resume trusts the fill's marker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await keepTheCloneAndFinishTheWorktree(steps, record, reason, attempt, tree);
//! ```

use super::add_proof_objects::keep_a_tree_the_add_did_not_write;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::who_keeps_a_refused_destroy_busy::{
    AWayOfKeeping,
    WhoKeepsItBusy,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::{
    FreshHolderScan,
    TheLiveHolderScan,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::this_accounts_holder_in_another_mount_namespace::a_holder_in_this_accounts_other_mount_namespace;
use super::add_proof_retry::{
    SettleNext,
    kept_clone_started_line,
    remove_settle_marker,
    write_settle_marker,
};
use super::add_route_steps::step_fill;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    write_the_record,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    marker_is_ours,
    publish_waiver_marker,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use std::io::Write as _;
use std::path::Path;

/// What:
///  How a later command found the kept clone's fill.
/// Why:
///  A whole worktree lets the route report the slot as filled,
///  and a resumed fill hands its trash to the route's end as a fresh fill does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptCloneFill = { kind: 'filled'; trash?: PendingTrash } | { kind: 'already-filled' };
/// ```
pub(crate) enum KeptCloneFill {
    /// The fill finished or resumed and left its trash for the add's end.
    Filled(Box<Option<PendingTrash>>),
    /// The worktree was already whole,
    /// and its settle marker has just been removed.
    AlreadyFilled,
}

/// Print one line as the add works.
fn say(line: &str) {
    let mut error: std::io::Stderr = std::io::stderr();
    let _written: std::io::Result<()> = error.write_all(line.as_bytes());
}

/// Publish the marker that lets the fill write without the frozen proof,
/// when this add has no marker yet.
fn mark_the_fill_allowed(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<(), StepRefusal> {
    let slot: &str = steps.route.slot.as_str();
    if marker_is_ours(steps.home_path, slot, &record.nonce).map_err(StepRefusal::refused)? {
        return Ok(());
    }
    return match publish_waiver_marker(steps.home, slot, &record.nonce) {
        Ok(()) => Ok(()),
        Err(error) => Err(StepRefusal::refused(format!(
            "the marker allowing the worktree to be filled from the held clone cannot be published ({error}), so nothing was written into the clone"
        ))),
    };
}

/// Put the binding back at `mounted` without its settle reason,
/// so a kill leaves the fill's own resumable state.
fn bind_the_kept_clone_as_mounted(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    if record.phase == Phase::Mounted && record.settle_reason.is_none() {
        return Ok(());
    }
    record.phase = Phase::Mounted;
    record.settle_reason = None;
    return write_the_record(steps, record);
}

/// Prepare the kept clone's fill and run it.
fn fill_the_kept_clone(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<Option<PendingTrash>, StepRefusal> {
    mark_the_fill_allowed(steps, record)?;
    bind_the_kept_clone_as_mounted(steps, record)?;
    return step_fill(steps, record);
}

/// What:
///  Whether the clone this record names is mounted,
///  answers its recorded GUID,
///  and holds a mount of its exact ZFS source in another mount namespace of this account.
/// Why:
///  A holder of this account stands in a mount table this account may read,
///  so the add finds it before it digests the tree or asks the handler for an unmount.
///  A clone of another account's holder is not seen here and still reaches the handler's root scan,
///  and a clone whose live GUID differs from the record is refused as unmounting would refuse it.
///
/// # Errors
/// The slot cannot be read or the device cannot answer the clone's identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = await aVerifiedMountedCloneIsHeld(steps, record);
/// ```
pub(crate) fn a_verified_mounted_clone_is_held(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<bool, StepRefusal> {
    let Some(guid) = record.clone_guid else {
        return Ok(false);
    };
    let mounted: bool = the_mount_at(
        steps.route.destination.as_path(),
        record.clone_dataset.as_str(),
    )
    .map_err(StepRefusal::refused)?
    .is_some();
    if !mounted {
        return Ok(false);
    }
    let Ok(live) = steps.device.identity_of(record.clone_dataset.as_str()) else {
        return Ok(false);
    };
    if live.guid != guid {
        return Ok(false);
    }
    // A holder seen here may be passing, so the add waits for it under the same limit as for the handler's
    // answers before it gives up putting the clone away.
    loop {
        if !a_holder_in_this_accounts_other_mount_namespace(
            Path::new("/proc"),
            record.clone_dataset.as_str(),
        ) {
            return Ok(false);
        }
        if !steps.holder_wait.another_try(
            steps.route.slot.as_str(),
            "another mount namespace of this account holds a mount of the copy",
        ) {
            return Ok(true);
        }
    }
}

/// What:
///  The processes the search for holders finds keeping this add's copy,
///  each in the words every report names a process with.
///  A process of this command's own mount namespace counts only when it uses the folder itself,
///  because that namespace holds the copy's own mount.
/// Why:
///  The line that says the copy stays names who holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holders = whoKeepsItBusy(clone, slot).keepers.filter(holdsIt).map((keeper) => keeper.words);
/// ```
fn the_holders_of_the_copy(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Vec<String> {
    // What: `who_keeps_it_busy` is a method of the trait `FreshHolderScan`, answered by the live value.
    // Why:  it is the search a removal makes after a refused destroy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = liveHolderScan.whoKeepsItBusy(clone, slot);
    // ```
    let found: WhoKeepsItBusy = TheLiveHolderScan.who_keeps_it_busy(
        record.clone_dataset.as_str(),
        steps.route.destination.as_path(),
    );
    let mut holders: Vec<String> = Vec::new();
    for keeper in &found.keepers {
        if keeper.pid == std::process::id() {
            continue;
        }
        let uses_it: bool = keeper
            .ways
            .iter()
            .any(|way| return !matches!(way, AWayOfKeeping::AMount { .. }));
        if uses_it || !keeper.in_our_mount_namespace {
            holders.push(keeper.words.clone());
        }
    }
    return holders;
}

/// What:
///  Keep this attempt's clone mounted and finish the worktree from it with Git's own checkout.
/// Why:
///  The handler refused the unmount because another mount namespace holds the clone;
///  the clone is not put away,
///  and the fill's restore makes and proves the right worktree inside it.
///  The settle marker names `next=fill` before the fill writes anything,
///  so a kill leaves a state a later add resumes from the fill.
///
/// # Errors
/// The mounted tree differs from the tree the refused attempt left,
/// the marker cannot be written,
/// or the fill itself refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trash = await keepTheCloneAndFinishTheWorktree(steps, record, reason, attempt, tree);
/// ```
pub(crate) fn keep_the_clone_and_finish_the_worktree(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    reason: &str,
    attempt: u32,
    tree: Option<&str>,
) -> Result<Option<PendingTrash>, StepRefusal> {
    let _writes = keep_a_tree_the_add_did_not_write(steps, record, tree)?;
    return keep_the_clone_after_its_tree(steps, record, reason, attempt, tree);
}

/// Write the fill marker for a tree just compared with the mount record.
fn keep_the_clone_after_its_tree(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    reason: &str,
    attempt: u32,
    tree: Option<&str>,
) -> Result<Option<PendingTrash>, StepRefusal> {
    say(kept_clone_started_line(
        steps.route.slot.as_str(),
        the_holders_of_the_copy(steps, record).as_slice(),
    )
    .as_str());
    write_settle_marker(
        steps.home_path,
        steps.route.slot.as_str(),
        &record.nonce,
        SettleNext::Fill,
        attempt,
        reason,
        tree,
    )
    .map_err(StepRefusal::refused)?;
    let trash: Option<PendingTrash> = fill_the_kept_clone(steps, record)?;
    remove_settle_marker(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?;
    return Ok(trash);
}

/// What:
///  Continue the kept clone's fill a killed command left.
/// Why:
///  The marker says the fill for a held clone was started;
///  a worktree already at `filled` only needs its marker removed,
///  and any earlier phase resumes the fill's own steps with the waiver marker this add already holds.
///
/// # Errors
/// The marker cannot be removed,
/// or the fill resumes and refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const end = await resumeTheKeptClone(steps, record); // filled | already-filled
/// ```
pub(crate) fn resume_the_kept_clone(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<KeptCloneFill, StepRefusal> {
    if record.phase == Phase::Filled {
        remove_settle_marker(steps.home_path, steps.route.slot.as_str())
            .map_err(StepRefusal::refused)?;
        return Ok(KeptCloneFill::AlreadyFilled);
    }
    let trash: Option<PendingTrash> = fill_the_kept_clone(steps, record)?;
    remove_settle_marker(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?;
    return Ok(KeptCloneFill::Filled(Box::new(trash)));
}
