//! What:
//!  Checking a mounted clone's tree against the settle marker,
//!  and destroying the clone and origin snapshot one refused add recorded.
//! Why:
//!  The tree is compared before any destroy,
//!  so a mounted tree holding work the add did not write is kept.
//!  Both settles a proof refusal takes destroy the same objects by their recorded identities.
//!  A clone already unmounted and an object already absent are done,
//!  so a command killed inside a settle is finished by the next add.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await destroyTheAddedObjects(steps, record);
//! ```

use super::add_proof_tree::{
    digest_of_the_tree,
    the_tree_is_kept_line,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;

/// Whether the clone's mount stands at its slot now.
fn the_clone_is_mounted(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<bool, StepRefusal> {
    return match the_mount_at(
        steps.route.destination.as_path(),
        record.clone_dataset.as_str(),
    ) {
        Ok(found) => Ok(found.is_some()),
        Err(refusal) => Err(StepRefusal::refused(refusal)),
    };
}

/// The tree digest a fresh settle records before its first destructive step.
pub(crate) fn the_tree_the_settle_leaves(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<Option<String>, StepRefusal> {
    if !the_clone_is_mounted(steps, record)? {
        return Ok(None);
    }
    let slot: &str = steps.route.slot.as_str();
    return match digest_of_the_tree(steps.route.destination.as_path()) {
        Ok(why) => Ok(Some(why)),
        Err(why) => Err(StepRefusal::refused(the_tree_is_kept_line(
            slot,
            steps.route.destination.as_path(),
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
            format!("its tree could not be read ({why})").as_str(),
        ))),
    };
}

/// Refuse a settle whose mounted tree differs from the one its marker recorded.
pub(crate) fn keep_a_tree_the_add_did_not_write(
    steps: &Steps<'_>,
    record: &BindingRecord,
    baseline: Option<&str>,
) -> Result<(), StepRefusal> {
    if !the_clone_is_mounted(steps, record)? {
        return Ok(());
    }
    let slot: &str = steps.route.slot.as_str();
    let now: String = match digest_of_the_tree(steps.route.destination.as_path()) {
        Ok(now) => now,
        Err(why) => {
            return Err(StepRefusal::refused(the_tree_is_kept_line(
                slot,
                steps.route.destination.as_path(),
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                format!("its tree could not be read ({why})").as_str(),
            )));
        }
    };
    let Some(expected) = baseline else {
        return Err(StepRefusal::refused(the_tree_is_kept_line(
            slot,
            steps.route.destination.as_path(),
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
            "the settle marker recorded no tree digest",
        )));
    };
    if now != expected {
        return Err(StepRefusal::refused(the_tree_is_kept_line(
            slot,
            steps.route.destination.as_path(),
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
            "the tree differs from the tree the refused add left",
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
                steps.route.pool.as_str(),
                record.origin_snapshot.as_str(),
                guid,
                txg,
            )
            .map_err(StepRefusal::refused)?;
    }
    return Ok(());
}
