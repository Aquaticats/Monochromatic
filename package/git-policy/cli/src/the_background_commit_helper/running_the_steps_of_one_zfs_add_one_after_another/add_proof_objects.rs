//! What:
//!  Unmounting and destroying the clone and origin snapshot one refused add recorded,
//!  only after proving each is the object the record names.
//! Why:
//!  Both settles a proof refusal takes need the same safe order:
//!  unmount the clone and verify the handler's receipt and this command's mount view,
//!  then destroy the clone and the origin snapshot by their recorded identities.
//!  A clone already unmounted and an object already absent are done,
//!  so a command killed inside a settle is finished by the next add.
//!  Unmounting and destroying are split from the retry and fallback settlers
//!  so neither settler uses the other and both use this one order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await unmountTheAddedClone(steps, record);
//! await destroyTheAddedObjects(steps, record);
//! ```

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    ExpectedUnmount,
    LiveRemovalUnmount,
    RemovalIntent,
    RemovalUnmount,
    verify_the_answer,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;

/// What:
///  Ask the handler to unmount the clone this record names,
///  and verify its receipt and this command's own mount view.
/// Why:
///  A destroy sent while a mount holds the clone is refused,
///  and only the receipt plus the mount table proving the mount gone authorizes the destroy.
///  A clone already unmounted continues the settle,
///  which a kill after the handler's unmount leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await unmountTheAddedClone(steps, record);
/// ```
pub(crate) fn unmount_the_added_clone(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<(), StepRefusal> {
    let Some(guid) = record.clone_guid else {
        return Ok(());
    };
    if the_mount_at(
        steps.route.destination.as_path(),
        record.clone_dataset.as_str(),
    )
    .map_err(StepRefusal::refused)?
    .is_none()
    {
        return Ok(());
    }
    let intent: RemovalIntent =
        RemovalIntent::fresh().map_err(|stop| return StepRefusal::refused(stop.message()))?;
    let unmount: LiveRemovalUnmount = LiveRemovalUnmount::open(
        steps.route.common_dir.as_path(),
        record.clone_dataset.as_str(),
    )
    .map_err(|stop| return StepRefusal::refused(stop.message()))?;
    let values: NvList = NvList::new();
    let answer = unmount
        .request_the_unmount(&intent.mount_intent(), &values, guid)
        .map_err(|stop| return StepRefusal::refused(stop.message()))?;
    verify_the_answer(
        &answer,
        &ExpectedUnmount {
            clone_guid: guid,
            nonce: intent.nonce.clone(),
        },
    )
    .map_err(|stop| return StepRefusal::refused(stop.message()))?;
    if the_mount_at(
        steps.route.destination.as_path(),
        record.clone_dataset.as_str(),
    )
    .map_err(StepRefusal::refused)?
    .is_some()
    {
        return Err(StepRefusal::refused(format!(
            "the clone {} is still mounted at {} after the handler's unmount receipt, so nothing is destroyed",
            record.clone_dataset,
            steps.route.destination.display()
        )));
    }
    return Ok(());
}

/// What:
///  Destroy the clone and the origin snapshot this record names,
///  each by its recorded identity.
/// Why:
///  Only objects this add made may be destroyed,
///  and an already absent object is done for a resumed settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await destroyTheAddedCloneAndSnapshot(steps, record);
/// ```
pub(crate) fn destroy_the_added_objects(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<(), StepRefusal> {
    if let (Some(guid), Some(txg)) = (record.clone_guid, record.clone_createtxg) {
        steps
            .device
            .destroy_the_added_clone(
                record.clone_dataset.as_str(),
                guid,
                txg,
                record.origin_snapshot.as_str(),
            )
            .map_err(StepRefusal::refused)?;
    }
    if let (Some(guid), Some(txg)) = (
        record.origin_snapshot_guid,
        record.origin_snapshot_createtxg,
    ) {
        steps
            .device
            .destroy_the_added_snapshot(
                record
                    .origin_dataset
                    .as_deref()
                    .unwrap_or(steps.route.checkout_dataset.as_str()),
                record.origin_snapshot.as_str(),
                guid,
                txg,
            )
            .map_err(StepRefusal::refused)?;
    }
    return Ok(());
}
