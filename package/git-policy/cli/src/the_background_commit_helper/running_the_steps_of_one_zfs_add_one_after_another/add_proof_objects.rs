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

use super::add_proof_clone_written_record::say;
use super::add_proof_compare_clone_cleanup::TheLiveCompareCloneCleanup;
use super::add_proof_compare_clone_removal_cleanup::destroy_the_adds_origin_snapshot;
use super::add_proof_left_over_comparison_clone::{
    AnUnansweredHandler,
    hand_over_a_second_clone_that_will_not_go,
};
use super::add_proof_fresh_clone::{
    TheFillsProof,
    fill_proof_for_settle,
    proof_names_the_adds_origin,
    the_clone_holds_only_the_adds_changes,
};
use super::add_proof_fresh_clone_cleanup_outcome::clear_the_compare_clone_before_the_kept_tree_shortcut;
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
use super::add_proof_writes_after_the_comparison::WritesAfterTheComparison;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    FillTreeProof,
    read_fill_tree_proof,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::{
    Path,
    PathBuf,
};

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
    return match read_fill_tree_proof(steps.home_path, slot, &record.nonce) {
        Ok(Some(FillTreeProof::OriginSnapshot(_snapshot))) => Ok(None),
        Ok(Some(FillTreeProof::Legacy(saved))) => Ok(Some(saved)),
        Ok(None) => Ok(None),
        Err(error) => Err(StepRefusal::refused(the_tree_is_kept_line(
            slot,
            steps.route.destination.as_path(),
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
            format!("the mount's tree record cannot be read ({error})").as_str(),
        ))),
    };
}

/// Compare a live tree with an expected whole-tree digest.
/// A missing expected digest cannot prove that a previously checked tree is still intact.
pub(crate) fn check_the_tree_against_digest(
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
/// What:
///  Where one clone's proof reads and mounts,
///  gathered so the add's settle and the service's settle prove one tree through one call.
/// Why:
///  A service settling a clone whose worktree is gone has no add route to borrow,
///  and the proof reads only these five facts and the opened device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheProofPlace = { commonDir; home; slot; destination; device };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct TheProofPlace<'a> {
    /// The repository's common Git directory.
    pub(crate) common_dir: &'a Path,
    /// The wrapper's clone record home.
    pub(crate) home: &'a Path,
    /// The slot name.
    pub(crate) slot: &'a str,
    /// The slot's path.
    pub(crate) destination: &'a Path,
    /// The opened pool device.
    pub(crate) device: &'a OpenedDevice,
}

/// A fresh marker carries the mount record and needs one comparison.
/// An older wrapper made a separate digest at refusal.
/// Keep both requirements when resuming one of those markers,
/// and return the write watch for the check after the unmount.
fn prove_the_recorded_tree(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
    baseline: Option<&str>,
    fills: &TheFillsProof,
) -> Result<Option<WritesAfterTheComparison>, String> {
    let slot: &str = place.slot;
    let path: &Path = place.destination;
    proof_names_the_adds_origin(&fills.proof, record)?;
    return match &fills.proof {
        FillTreeProof::OriginSnapshot(_) => Ok(Some(the_clone_holds_only_the_adds_changes(
            place.common_dir,
            place.home,
            slot,
            record,
            path,
            place.device,
            fills.compare_always,
        )?)),
        FillTreeProof::Legacy(mount) => {
            let writes: WritesAfterTheComparison =
                WritesAfterTheComparison::watch_every_folder(path)?;
            check_the_tree_against_digest(path, Some(mount.as_str()))?;
            if baseline != Some(mount.as_str()) {
                check_the_tree_against_digest(path, baseline)?;
            }
            Ok(Some(writes))
        }
    };
}

/// The unmounted clone's steps over the route and the same mounted tree proof.
struct UnmountedTreeProof<'a> {
    place: TheProofPlace<'a>,
    record: &'a BindingRecord,
    baseline: Option<&'a str>,
    fills: &'a TheFillsProof,
    writes: Option<WritesAfterTheComparison>,
}

impl UnmountedCloneSteps for UnmountedTreeProof<'_> {
    fn mount_the_clone_at_its_slot(&mut self) -> Result<(), String> {
        return mount_the_clone_at_its_slot(
            self.place.device,
            self.record,
            self.place.slot,
            self.place.destination,
        );
    }

    fn prove_the_mounted_clone(&mut self) -> Result<(), String> {
        self.writes = prove_the_recorded_tree(self.place, self.record, self.baseline, self.fills)?;
        return Ok(());
    }
}

/// Keep a tree the add did not write,
/// whether the clone is mounted at its slot or unmounted in its dataset,
/// and return the write watch for the check after the unmount.
pub(crate) fn keep_a_tree_the_add_did_not_write(
    steps: &Steps<'_>,
    record: &BindingRecord,
    baseline: Option<&str>,
) -> Result<Option<WritesAfterTheComparison>, StepRefusal> {
    let place: TheProofPlace<'_> = TheProofPlace {
        common_dir: steps.route.common_dir.as_path(),
        home: steps.home_path,
        slot: steps.route.slot.as_str(),
        destination: steps.route.destination.as_path(),
        device: steps.device,
    };
    return keep_a_tree_the_add_did_not_write_for(place, record, baseline);
}

/// What:
///  Keep a tree the add did not write at one named place,
///  without an add route to supply the place.
/// Why:
///  The service settles a proof-refused clone whose worktree is gone through the same proof the add's settle runs,
///  and keeping one body keeps both to one set of rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writes = keepATreeTheAddDidNotWriteFor(place, record, baseline);
/// ```
pub(crate) fn keep_a_tree_the_add_did_not_write_for(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
    baseline: Option<&str>,
) -> Result<Option<WritesAfterTheComparison>, StepRefusal> {
    let slot: &str = place.slot;
    let path: &Path = place.destination;
    if !the_clone_stands(place.device, record).map_err(StepRefusal::refused)? {
        return Ok(None);
    }
    let fills: TheFillsProof = match fill_proof_for_settle(place.home, slot, record) {
        Ok(fills) => fills,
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
    let proved: Result<Option<WritesAfterTheComparison>, String> =
        if the_clone_mount_stands(path, record).map_err(StepRefusal::refused)? {
            prove_the_recorded_tree(place, record, baseline, &fills)
        } else {
            let worktrees_parent: &Path = match path.parent() {
                Some(parent) => parent,
                None => {
                    return Err(StepRefusal::refused(String::from(
                        "the clone root has no worktrees parent",
                    )));
                }
            };
            match clear_the_compare_clone_before_the_kept_tree_shortcut(
                &TheLiveCompareCloneCleanup,
                place.common_dir,
                place.home,
                slot,
                record,
                path,
                worktrees_parent,
                place.device,
            ) {
                Err(reason) => Err(reason),
                Ok(()) => {
                    let mut unmounted = UnmountedTreeProof {
                        place,
                        record,
                        baseline,
                        fills: &fills,
                        writes: None,
                    };
                    match prove_an_unmounted_clone(&mut unmounted) {
                        Ok(()) => Ok(unmounted.writes.take()),
                        Err(reason) => Err(reason),
                    }
                }
            }
        };
    return match proved {
        Ok(writes) => Ok(writes),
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
///  What became of the clone a settle set out to destroy.
/// Why:
///  A clone that stays busy is not lost work:
///  the add finishes the worktree from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRecordedClone = 'gone' | 'still-busy';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TheRecordedClone {
    /// The clone this record names is destroyed,
    /// or the record names none.
    Gone,
    /// The pool still called it busy when the add's wait was over,
    /// so it stands.
    StillBusy,
}

/// What:
///  The written space the record's clone counts now,
///  and nothing where the pool cannot say.
/// Why:
///  A settle reads it before the last proof of a copy,
///  and asks the destroy again after a wait only while the copy still counts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = writtenSpaceOfTheClone(steps, record); // number | undefined
/// ```
pub(crate) fn the_written_space_of_the_clone(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Option<u64> {
    return steps.device.written_of_the_clone(
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
    );
}

/// What:
///  Destroy the clone this record names,
///  waiting for a passing holder,
///  and say whether it stands because the pool still calls it busy.
///  `written_before_the_last_proof` is the written space read before the proof that let the clone go,
///  and nothing where that read failed,
///  which leaves the destroy asked without a wait.
/// Why:
///  Both proof settles of an add ask this,
///  and each then finishes the worktree from a clone that stays.
///
/// # Errors
/// The destroy was refused for another reason than a busy clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destroyTheAddedCloneUnlessItStaysBusy(steps, record, writtenBefore?): TheRecordedClone
/// ```
pub(crate) fn destroy_the_added_clone_unless_it_stays_busy(
    steps: &Steps<'_>,
    record: &BindingRecord,
    written_before_the_last_proof: Option<u64>,
) -> Result<TheRecordedClone, StepRefusal> {
    // What: `let ... else` takes both values out of their options, or leaves at once.
    // Why:  a record without the pair names no clone to destroy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (record.cloneGuid === undefined || record.cloneCreatetxg === undefined) return 'gone';
    // ```
    let (Some(guid), Some(txg)) = (record.clone_guid, record.clone_createtxg) else {
        return Ok(TheRecordedClone::Gone);
    };
    return match steps.device.destroy_the_clone_trying_again(
        record.clone_dataset.as_str(),
        Some((guid, txg)),
        record.origin_snapshot.as_str(),
        Some(steps.waiting()),
        written_before_the_last_proof,
    ) {
        Ok(_guid) => Ok(TheRecordedClone::Gone),
        Err(refusal) if refusal.busy => {
            say(format!("{}; it is kept", refusal.message).as_str());
            Ok(TheRecordedClone::StillBusy)
        }
        Err(refusal) => Err(StepRefusal::refused(refusal.message)),
    };
}

/// What:
///  Destroy the clone and the origin snapshot this record names,
///  each by its recorded identity.
/// Why:
///  Only objects this add made may be destroyed,
///  and an already absent object is done for a resumed settle.
///  A clone that stays busy leaves its snapshot standing too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await destroyTheAddedCloneAndSnapshot(steps, record);
/// ```
pub(crate) fn destroy_the_added_objects(
    steps: &Steps<'_>,
    record: &BindingRecord,
    written_before_the_last_proof: Option<u64>,
) -> Result<TheRecordedClone, StepRefusal> {
    let clone: TheRecordedClone =
        destroy_the_added_clone_unless_it_stays_busy(steps, record, written_before_the_last_proof)?;
    if clone == TheRecordedClone::StillBusy {
        return Ok(TheRecordedClone::StillBusy);
    }
    // A second clone that will not go goes to the service, and the snapshot it was made from with it.
    if !hand_over_a_second_clone_that_will_not_go(
        steps.device,
        record,
        AnUnansweredHandler::LeavesTheCloneToTheService,
    )
    .map_err(StepRefusal::refused)?
    {
        destroy_the_adds_origin_snapshot(steps.device, record).map_err(StepRefusal::refused)?;
    }
    return Ok(TheRecordedClone::Gone);
}

/// Remove one record file,
/// reading a name already gone as done.
pub(crate) fn remove_a_record(
    home: &Path,
    name: &str,
) -> Result<(), StepRefusal> {
    let path: PathBuf = home.join(name);
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StepRefusal::refused(format!(
            "the record {} cannot be removed ({error})",
            path.display()
        ))),
    };
}
