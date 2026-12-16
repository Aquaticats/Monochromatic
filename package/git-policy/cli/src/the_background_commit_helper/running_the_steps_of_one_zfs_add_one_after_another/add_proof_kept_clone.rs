//! What:
//!  Finishing the worktree from the clone a refused attempt already made,
//!  when another mount namespace holds that clone so the handler refuses to unmount it.
//! Why:
//!  The handler's holder refusal stops an ordinary unmount before its first mount call,
//!  so the clone and its snapshot cannot be put away while that process holds its copy of the mount.
//!  Waiting for the process is no answer and unmounting while somebody else uses it is not allowed,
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
    return publish_waiver_marker(steps.home, slot, &record.nonce).map_err(|error| {
        return StepRefusal::refused(format!(
            "the marker allowing the worktree to be filled from the held clone cannot be published ({error}), so nothing was written into the clone"
        ));
    });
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
    keep_a_tree_the_add_did_not_write(steps, record, tree)?;
    say(kept_clone_started_line(steps.route.slot.as_str()).as_str());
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
