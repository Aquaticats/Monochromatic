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
use super::add_proof_unmounted_clone::{
    UnmountedCloneSteps,
    mount_the_clone_at_its_slot,
    prove_an_unmounted_clone,
    the_clone_is_mounted as the_clone_mount_stands,
    the_clone_stands,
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
use std::path::Path;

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

/// Compare a live tree with an expected whole-tree digest.
/// A missing expected digest cannot prove that a previously checked tree is still intact.
fn check_the_tree_against_digest(
    slot_path: &Path,
    expected: Option<&str>,
) -> Result<(), String> {
    return match expected {
        None => Err(String::from("the settle marker recorded no tree digest")),
        Some(expected_digest) => match digest_for_rollback(slot_path, expected_digest) {
            Ok(now) if now == expected_digest => Ok(()),
            Ok(_) => Err(String::from(
                "the tree differs from the tree recorded by the add",
            )),
            Err(error) => Err(format!("the tree could not be read ({error})")),
        },
    };
}

/// Run the tree proof that matches the record's format.
/// A fresh marker carries the mount record and needs one comparison.
/// An older wrapper made a separate digest at refusal.
/// Keep both requirements when resuming one of those markers.
fn prove_the_recorded_tree(
    steps: &Steps<'_>,
    record: &BindingRecord,
    baseline: Option<&str>,
    proof: &FillTreeProof,
) -> Result<(), String> {
    let slot: &str = steps.route.slot.as_str();
    let path: &Path = steps.route.destination.as_path();
    return match proof {
        FillTreeProof::OriginSnapshot(snapshot) => {
            if snapshot.as_str() != record.origin_snapshot.as_str() {
                return Err(String::from(
                    "the fill's proof names another origin snapshot",
                ));
            }
            the_clone_holds_only_the_adds_changes(
                steps.route.common_dir.as_path(),
                steps.home_path,
                slot,
                record,
                path,
                steps.device,
            )
        }
        FillTreeProof::Legacy(mount) => {
            check_the_tree_against_digest(path, Some(mount.as_str()))?;
            if baseline != Some(mount.as_str()) {
                check_the_tree_against_digest(path, baseline)?;
            }
            Ok(())
        }
    };
}

/// The unmounted clone's steps over the route and the same mounted tree proof.
struct UnmountedTreeProof<'a, 'route> {
    steps: &'a Steps<'route>,
    record: &'a BindingRecord,
    baseline: Option<&'a str>,
    proof: &'a FillTreeProof,
}

impl UnmountedCloneSteps for UnmountedTreeProof<'_, '_> {
    fn sync_the_pool(&mut self) -> Result<(), String> {
        return self.steps.device.sync_pool(self.steps.route.pool.as_str());
    }

    fn written_since_the_origin(&mut self) -> Result<u64, String> {
        return self.steps.device.written_since(
            self.record.clone_dataset.as_str(),
            self.record.origin_snapshot.as_str(),
        );
    }

    fn mount_the_clone_at_its_slot(&mut self) -> Result<(), String> {
        return mount_the_clone_at_its_slot(
            self.steps.device,
            self.record,
            self.steps.route.slot.as_str(),
            self.steps.route.destination.as_path(),
        );
    }

    fn prove_the_mounted_clone(&mut self) -> Result<(), String> {
        return prove_the_recorded_tree(
            self.steps,
            self.record,
            self.baseline,
            self.proof,
        );
    }
}

/// Keep a tree the add did not write,
/// whether the clone is mounted at its slot or unmounted in its dataset.
pub(crate) fn keep_a_tree_the_add_did_not_write(
    steps: &Steps<'_>,
    record: &BindingRecord,
    baseline: Option<&str>,
) -> Result<(), StepRefusal> {
    let slot: &str = steps.route.slot.as_str();
    let path: &Path = steps.route.destination.as_path();
    if !the_clone_stands(steps.device, record).map_err(StepRefusal::refused)? {
        return Ok(());
    }
    let proof: FillTreeProof = match read_fill_tree_proof(steps.home_path, slot, &record.nonce) {
        Ok(Some(proof)) => proof,
        Ok(None) => {
            return Err(StepRefusal::refused(the_tree_is_kept_line(
                slot,
                path,
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                "the mount recorded no tree digest for this add",
            )));
        }
        Err(error) => {
            return Err(StepRefusal::refused(the_tree_is_kept_line(
                slot,
                path,
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                format!("the mount's tree record cannot be read ({error})").as_str(),
            )));
        }
    };
    let proved: Result<(), String> =
        if the_clone_mount_stands(path, record).map_err(StepRefusal::refused)? {
            prove_the_recorded_tree(steps, record, baseline, &proof)
        } else {
            let mut unmounted = UnmountedTreeProof {
                steps,
                record,
                baseline,
                proof: &proof,
            };
            prove_an_unmounted_clone(&mut unmounted)
        };
    return match proved {
        Ok(()) => Ok(()),
        Err(reason) => Err(StepRefusal::refused(the_tree_is_kept_line(
            slot,
            path,
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
            reason.as_str(),
        ))),
    };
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
