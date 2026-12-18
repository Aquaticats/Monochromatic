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

use super::add_proof_tree::{
    digest_of_the_tree,
    the_tree_is_kept_line,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::LiveRemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::staged_unmount::{
    AStagedUnmount,
    clean_up_after_the_unmount,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    ExpectedUnmount,
    LiveRemovalUnmount,
    UnmountAnswer,
    verify_the_answer,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::LiveGate;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;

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

/// Print the cleanup's lines for this repository after one unmount attempt.
fn print_cleanup(
    steps: &Steps<'_>,
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
) {
    for line in clean_up_after_the_unmount(steps.route.common_dir.as_path(), clone_guid) {
        steps
            .out
            .borrow_mut()
            .push(format!("monochromatic-git-policy-cli: {line}\n"));
    }
}

/// Put the clone's durable request back to `mount` after a refused unmount,
/// so a later sweep does not unmount it behind the add.
fn write_the_mount_request_back(record: &BindingRecord) -> Result<(), String> {
    let nonce: RequestNonce = match RequestNonce::fresh() {
        Ok(nonce) => nonce,
        Err(refusal) => {
            return Err(format!(
                "the mount request's nonce cannot be made ({})",
                refusal.message()
            ));
        }
    };
    let writer: CloneIntentWriter = match CloneIntentWriter::open(&LiveGate, record.clone_dataset.as_str()) {
        Ok(writer) => writer,
        Err(refusal) => {
            return Err(format!("the mount request cannot be opened ({})", refusal.message()));
        }
    };
    return match writer.request(&MountIntent {
        operation: MountOperation::Mount,
        nonce,
    }) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(format!(
            "the mount request cannot be written ({})",
            refusal.message()
        )),
    };
}

/// What:
///  What became of one unmount request for the clone this add recorded.
/// Why:
///  A clone another mount namespace holds cannot be unmounted,
///  and the handler's holder refusal is told apart from every other unmount failure
///  so the add can finish its worktree from the clone it made instead of leaving the slot to a hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddedCloneUnmount = 'unmounted' | 'held-by-another-namespace';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AddedCloneUnmount {
    /// The clone is absent from its slot and may be destroyed.
    Unmounted,
    /// Another mount namespace keeps a mount of the clone,
    /// so the handler refused the unmount.
    HeldByAnotherNamespace,
}

/// Whether a handler stop is its holder refusal before an ordinary removal's first mount call.
fn the_handler_named_another_mount(stop: &RemovalStop) -> bool {
    return matches!(
        stop,
        RemovalStop::UnmountFailed {
            step,
            ..
        } if step == RefusalWord::HolderHeld.word()
    );
}

/// What:
///  Ask the handler to unmount the clone this record names,
///  and verify its receipt and this command's own mount view.
/// Why:
///  A destroy sent while a mount holds the clone is refused,
///  and only the receipt plus the mount table proving the mount gone authorizes the destroy.
///  A clone already unmounted continues the settle,
///  which a kill after the handler's unmount leaves.
///  A handler refusal that names another mount of the clone is answered as its own state,
///  with the clone's mount request written back so no sweep unmounts it behind the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await unmountTheAddedClone(steps, record); // 'unmounted' | 'held-by-another-namespace'
/// ```
pub(crate) fn unmount_the_added_clone(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<AddedCloneUnmount, StepRefusal> {
    let Some(guid) = record.clone_guid else {
        return Ok(AddedCloneUnmount::Unmounted);
    };
    if !the_clone_is_mounted(steps, record)? {
        print_cleanup(steps, guid);
        return Ok(AddedCloneUnmount::Unmounted);
    }
    let live = steps
        .device
        .identity_of(record.clone_dataset.as_str())
        .map_err(StepRefusal::refused)?;
    if live.guid != guid {
        return Err(StepRefusal::refused(format!(
            "the clone `{}` answers GUID {}, and the record names GUID {}; nothing is unmounted or destroyed",
            record.clone_dataset,
            live.guid.file_name(),
            guid.file_name()
        )));
    }
    let outcome: Result<AddedCloneUnmount, StepRefusal> =
        unmount_with_the_handler(steps, record, live.guid);
    print_cleanup(steps, live.guid);
    return match outcome {
        Ok(AddedCloneUnmount::Unmounted) => Ok(AddedCloneUnmount::Unmounted),
        Ok(AddedCloneUnmount::HeldByAnotherNamespace) => {
            match write_the_mount_request_back(record) {
                Ok(()) => Ok(AddedCloneUnmount::HeldByAnotherNamespace),
                Err(why) => Err(StepRefusal::refused(format!(
                    "the handler refused to unmount `{}` because another mount namespace holds it, and the clone's mount request could not be written back ({why}), so nothing is filled and the clone, its snapshot and its records stand",
                    record.clone_dataset
                ))),
            }
        }
        Err(failure) => {
            if !the_clone_is_mounted(steps, record)? {
                return Ok(AddedCloneUnmount::Unmounted);
            }
            let mut message: String = failure.message;
            match write_the_mount_request_back(record) {
                Ok(()) => message.push_str(
                    "; the clone's mount request stands again so the handler does not unmount it behind the add",
                ),
                Err(why) => message.push_str(format!("; {why}").as_str()),
            }
            return Err(StepRefusal {
                message,
                code: failure.code,
                proof: false,
            });
        }
    };
}

/// What:
///  Ask a staged unmount with two callables the crate's closure rule accepts.
/// Why:
///  `AStagedUnmount::request` takes callables without a `'static` bound, so this wrapper names that bound
///  where its callers pass closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askTheStagedUnmount(staged, valuesOf, check) { return staged.request(valuesOf, check); }
/// ```
fn ask_the_staged_unmount<T, Values, Check>(
    staged: &AStagedUnmount<'_>,
    values_of: Values,
    check: Check,
) -> Result<T, RemovalStop>
where
    T: 'static,
    Values: FnOnce(&RequestNonce) -> Result<NvList, RemovalStop> + 'static,
    Check: FnOnce(&UnmountAnswer, &RequestNonce) -> Result<T, RemovalStop> + 'static,
{
    return staged.request(values_of, check);
}

/// What:
///  Unmount the live clone through the handler and verify its receipt and mount view.
/// Why:
///  The staged request runs through named callables, and the state they carry is cloned first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unmountWithTheHandler(steps, record, cloneGuid): Result<AddedCloneUnmount, StepRefusal> {
///   return askTheStagedUnmount(staged, () => values, (answer, nonce) => verify(answer, nonce));
/// }
/// ```
fn unmount_with_the_handler(
    steps: &Steps<'_>,
    record: &BindingRecord,
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
) -> Result<AddedCloneUnmount, StepRefusal> {
    let unmount: LiveRemovalUnmount = match LiveRemovalUnmount::open(
        steps.route.common_dir.as_path(),
        record.clone_dataset.as_str(),
    ) {
        Ok(unmount) => unmount,
        Err(stop) => return Err(StepRefusal::refused(stop.message())),
    };
    let staging = LiveRemovalStagingFolder::new();
    let values: NvList = NvList::new();
    let staged = AStagedUnmount {
        common_dir: steps.route.common_dir.as_path(),
        clone_guid,
        staging: &staging,
        unmount: &unmount,
    };
    let destination: std::path::PathBuf = steps.route.destination.to_path_buf();
    let clone_dataset: String = record.clone_dataset.clone();
    let checked_destination = destination.clone();
    let checked_dataset = clone_dataset.clone();
    let asked = ask_the_staged_unmount(
        &staged,
        move |_nonce| return Ok(values.clone()),
        move |answer, nonce| {
            match verify_the_answer(
                answer,
                &ExpectedUnmount {
                    clone_guid,
                    nonce: nonce.clone(),
                },
            ) {
                Ok(_proof) => {}
                Err(stop) if the_handler_named_another_mount(&stop) => {
                    return Ok(AddedCloneUnmount::HeldByAnotherNamespace);
                }
                Err(stop) => return Err(stop),
            }
            let mounted: bool = match the_mount_at(
                checked_destination.as_path(),
                checked_dataset.as_str(),
            ) {
                Ok(found) => found.is_some(),
                Err(said) => {
                    return Err(RemovalStop::UnmountFailed {
                        step: String::from("mount-table"),
                        said,
                    });
                }
            };
            if mounted {
                return Err(RemovalStop::UnmountFailed {
                    step: String::from("mount-table"),
                    said: format!(
                        "the clone {} is still mounted at {} after the handler's unmount receipt, so nothing is destroyed",
                        checked_dataset,
                        checked_destination.display()
                    ),
                });
            }
            return Ok(AddedCloneUnmount::Unmounted);
        },
    );
    let result = match asked {
        Ok(added) => Ok(added),
        Err(stop) => Err(StepRefusal::refused(stop.message())),
    };
    drop(staged);
    drop(staging);
    return result;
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
