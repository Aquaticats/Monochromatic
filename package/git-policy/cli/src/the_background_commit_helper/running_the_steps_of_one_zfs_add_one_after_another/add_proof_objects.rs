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

use super::add_proof_fresh_clone::the_clone_holds_only_the_adds_changes;
use super::add_proof_tree::{
    digest_for_rollback,
    the_tree_is_kept_line,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    FillTreeProof,
    read_fill_tree,
    read_fill_tree_proof,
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

/// Use the evidence written when this clone mounted.
/// A change between the mount and the proof refusal must never become a new baseline.
pub(crate) fn recorded_tree_of_the_mounted_clone(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<Option<String>, StepRefusal> {
    if !the_clone_is_mounted(steps, record)? {
        return Ok(None);
    }
    let slot = steps.route.slot.as_str();
    match read_fill_tree_proof(steps.home_path, slot, &record.nonce) {
        Ok(Some(FillTreeProof::OriginSnapshot(_snapshot))) => return Ok(None),
        Ok(Some(FillTreeProof::Legacy(saved))) => return Ok(Some(saved)),
        Ok(None) => {}
        Err(error) => {
            return Err(StepRefusal::refused(the_tree_is_kept_line(
                slot,
                steps.route.destination.as_path(),
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                format!("the mount's tree record cannot be read ({error})").as_str(),
            )));
        }
    }
    let reason = match read_fill_tree(steps.home_path, slot, &record.nonce) {
        Ok(Some(saved)) => return Ok(Some(saved)),
        Ok(None) => String::from("the mount recorded no tree digest for this add"),
        Err(error) => format!("the mount's tree record cannot be read ({error})"),
    };
    return Err(StepRefusal::refused(the_tree_is_kept_line(
        slot,
        steps.route.destination.as_path(),
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
        &reason,
    )));
}

/// Compare a live tree with the original evidence in its own format.
/// A missing marker cannot prove that a previously checked tree is still intact.
fn check_recorded_tree(
    steps: &Steps<'_>,
    record: &BindingRecord,
    baseline: Option<&str>,
) -> Result<(), StepRefusal> {
    let path = steps.route.destination.as_path();
    let reason = match baseline {
        None => String::from("the settle marker recorded no tree digest"),
        Some(expected) => match digest_for_rollback(path, expected) {
            Ok(now) if now == expected => return Ok(()),
            Ok(_) => String::from("the tree differs from the tree recorded by the add"),
            Err(error) => format!("the tree could not be read ({error})"),
        },
    };
    return Err(StepRefusal::refused(the_tree_is_kept_line(
        steps.route.slot.as_str(),
        path,
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
        &reason,
    )));
}

/// A fresh marker carries the mount record and needs one comparison.
/// An older wrapper made a separate digest at refusal.
/// Keep both requirements when resuming one of those markers.
pub(crate) fn keep_a_tree_the_add_did_not_write(
    steps: &Steps<'_>,
    record: &BindingRecord,
    baseline: Option<&str>,
) -> Result<(), StepRefusal> {
    let slot = steps.route.slot.as_str();
    if let Ok(Some(FillTreeProof::OriginSnapshot(snapshot))) =
        read_fill_tree_proof(steps.home_path, slot, &record.nonce)
    {
        if !the_clone_is_mounted(steps, record)? {
            return Ok(());
        }
        if snapshot != record.origin_snapshot {
            return Err(StepRefusal::refused(the_tree_is_kept_line(
                slot,
                steps.route.destination.as_path(),
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                "the fill's proof names another origin snapshot",
            )));
        }
        return match the_clone_holds_only_the_adds_changes(
            steps.route.common_dir.as_path(),
            steps.home_path,
            slot,
            record,
            steps.route.destination.as_path(),
            steps.device,
        ) {
            Ok(()) => Ok(()),
            Err(reason) => Err(StepRefusal::refused(the_tree_is_kept_line(
                slot,
                steps.route.destination.as_path(),
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                reason.as_str(),
            ))),
        };
    }
    let Some(mount) = recorded_tree_of_the_mounted_clone(steps, record)? else {
        return Ok(());
    };
    check_recorded_tree(steps, record, Some(&mount))?;
    if baseline != Some(mount.as_str()) {
        check_recorded_tree(steps, record, baseline)?;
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
