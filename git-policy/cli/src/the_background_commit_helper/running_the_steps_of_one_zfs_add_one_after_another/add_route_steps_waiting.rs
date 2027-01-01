//! What:
//!  Wait for the clone's mount and record the verified mount.
//! Why:
//!  The mount answer may take a while on a busy kernel,
//!  and the record says `mounted` only after the mount's verified answer is in hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! waitForTheMount(slot, dataset, wait);
//! record.phase = 'mounted'; writeTheRecord(steps, record);
//! ```

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use super::add_proof_keep_tree_after_a_late_write::refuse_if_written_after_the_comparison;
use super::add_proof_tree::record_the_origin_mount;
use super::unfinished_add_finish::fill_is_ready_to_exchange;
use super::unfinished_add_rollback_tree::keep_the_adds_tree;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    write_the_record,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::{
    MountedHere,
    wait_for_the_mount as wait_for_the_mount_answer,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_during_a_wait::RecordedWait;

/// What:
///  Wait for the clone's mount with the recorded wait.
/// Why:
///  The wait keeps the record's heartbeat alive while the mount answer is outstanding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitWhileMounting(slot, dataset, wait): MountedHere {
///   return waitWhileMountingWith(slot, dataset, (elapsed) => wait?.stillWaiting(elapsed));
/// }
/// ```
pub(super) fn wait_for_the_mount(
    slot: &Path,
    clone: &str,
    wait: Rc<RefCell<Option<RecordedWait>>>,
) -> Result<MountedHere, String> {
    return wait_while_mounting_with(slot, clone, move |elapsed| {
        if let Some(filed) = wait.borrow_mut().as_mut() {
            filed.still_waiting(elapsed);
        }
    });
}

/// What:
///  Forward a `'static` still-waiting callable to the mount's wait.
/// Why:
///  `wait_for_the_mount` takes its callable without a `'static` bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitWhileMountingWith(slot, dataset, stillWaiting): MountedHere {
///   return waitForTheMount(slot, dataset, stillWaiting);
/// }
/// ```
fn wait_while_mounting_with<StillWaiting>(
    slot: &Path,
    clone: &str,
    still_waiting: StillWaiting,
) -> Result<MountedHere, String>
where
    StillWaiting: FnMut(Duration) + 'static,
{
    return wait_for_the_mount_answer(slot, clone, still_waiting);
}

/// What:
///  Check an existing mount before a repeated add can start writing again,
///  and record the origin snapshot proof before the mounted phase.
/// Why:
///  A new checkpoint would adopt a draft as the fill's own work.
///  A prepared exchange already changed the tree and only needs to publish the pointer.
///  A kill between the half's mount appearing at the slot and the first mount's finish
///  leaves the record at cloned with no fill tree proof;
///  the resume publishes it before any fill can ask for it.
pub(super) fn resume_the_mount(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    if !fill_is_ready_to_exchange(record) {
        let writes = keep_the_adds_tree(
            steps.route.common_dir.as_path(),
            steps.home_path,
            steps.route.slot.as_str(),
            record,
            steps.route.destination.as_path(),
            steps.device,
        )
        .map_err(StepRefusal::refused)?;
        refuse_if_written_after_the_comparison(
            writes,
            steps.route.slot.as_str(),
            steps.route.destination.as_path(),
            record,
        )
        .map_err(StepRefusal::refused)?;
    }
    record_the_origin_mount(
        steps.home_path,
        steps.route.slot.as_str(),
        &record.nonce,
        record.origin_snapshot.as_str(),
    )
    .map_err(StepRefusal::refused)?;
    record.phase = Phase::Mounted;
    return write_the_record(steps, record);
}

/// Digest the mounted tree,
/// let a stop control end the add after the mount,
/// and record the mounted phase.
pub(super) fn finish_mount(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    record_the_origin_mount(
        steps.home_path,
        steps.route.slot.as_str(),
        &record.nonce,
        record.origin_snapshot.as_str(),
    )
    .map_err(StepRefusal::refused)?;
    steps.stops.after("mount");
    record.phase = Phase::Mounted;
    return write_the_record(steps, record);
}
