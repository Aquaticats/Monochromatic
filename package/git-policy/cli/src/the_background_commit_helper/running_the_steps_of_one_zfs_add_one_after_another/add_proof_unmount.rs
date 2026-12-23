//! What:
//!  Unmounting the clone one add recorded through the handler,
//!  and verifying its receipt and this command's mount view.
//! Why:
//!  A proof refusal's settle and a later rollback both unmount the same clone safely:
//!  only the handler's unmount receipt plus the mount table proving the mount gone authorizes the destroy.
//!  A clone already unmounted continues the settle,
//!  which a kill after the handler's unmount leaves.
//!  A handler refusal that names another mount of the clone is answered as its own state,
//!  with the clone's mount request written back so no sweep unmounts it behind the add.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = await unmountTheAddedClone(steps, record); // 'unmounted' | 'held-by-another-namespace'
//! ```

use super::add_proof_mount_request_back::write_the_mount_request_back;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    IntentReading,
    MountIntent,
    MountOperation,
    read_intent,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::LiveRemovalStagingFolder;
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
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::LiveGate;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::path::Path;

/// What:
///  Cancel a pending mount request on a clone before its rollback unmounts or destroys it.
/// Why:
///  The root handler mounts any clone whose durable intent asks for `mount`,
///  and its sweep can mount the clone while a rollback is about to destroy it,
///  so the rollback replaces that intent with `unmount` first.
///
/// # Errors
/// The clone's properties cannot be read or the new intent cannot be written.
pub(crate) fn cancel_a_pending_mount(
    device: &OpenedDevice,
    clone: &str,
) -> Result<(), String> {
    let stats = match device.device.objset_stats(clone) {
        Ok(found) => found,
        Err(error) if error.errno() == Some(libc::ENOENT) => return Ok(()),
        Err(error) => {
            return Err(format!(
                "the clone `{clone}` properties cannot be read before its rollback ({error})"
            ));
        }
    };
    match read_intent(Some(&stats.properties), clone) {
        IntentReading::Request(intent) if intent.operation == MountOperation::Mount => {}
        _other => return Ok(()),
    }
    let nonce: RequestNonce = match RequestNonce::fresh() {
        Ok(nonce) => nonce,
        Err(refusal) => {
            return Err(format!(
                "the unmount request's nonce cannot be made ({})",
                refusal.message()
            ));
        }
    };
    let writer: CloneIntentWriter = match CloneIntentWriter::open(&LiveGate, clone) {
        Ok(writer) => writer,
        Err(refusal) => {
            return Err(format!(
                "the unmount request cannot be opened ({refusal:?})"
            ));
        }
    };
    return match writer.request(&MountIntent {
        operation: MountOperation::Unmount,
        nonce,
    }) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(format!(
            "the pending mount request cannot be cancelled ({refusal:?})"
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
    let (answer, lines): (AddedCloneUnmount, Vec<String>) = unmount_a_recorded_clone(
        steps.route.common_dir.as_path(),
        steps.route.destination.as_path(),
        record,
        steps.device,
    )?;
    for line in lines {
        steps.out.borrow_mut().push(line);
    }
    return Ok(answer);
}

/// What:
///  Unmount one unfinished add's clone from its slot through the handler,
///  without a fill's or a set's own `Steps`.
/// Why:
///  The add's proof settle and a later command that rolls an unfinished add back
///  send the same staged unmount and verify the same receipt and mount view,
///  so both call this one function and the lines of its cleanup are returned to the caller.
///
/// # Errors
/// The clone still mounted answers another GUID,
/// or the handler refused the unmount.
pub(crate) fn unmount_a_recorded_clone(
    common_dir: &Path,
    destination: &Path,
    record: &BindingRecord,
    device: &crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice,
) -> Result<(AddedCloneUnmount, Vec<String>), StepRefusal> {
    let Some(guid) = record.clone_guid else {
        return Ok((AddedCloneUnmount::Unmounted, Vec::new()));
    };
    let mounted: bool = match the_mount_at(destination, record.clone_dataset.as_str()) {
        Ok(found) => found.is_some(),
        Err(refusal) => return Err(StepRefusal::refused(refusal)),
    };
    if !mounted {
        let mut lines: Vec<String> = Vec::new();
        for line in clean_up_after_the_unmount(common_dir, guid) {
            lines.push(format!("monochromatic-git-policy-cli: {line}\n"));
        }
        return Ok((AddedCloneUnmount::Unmounted, lines));
    }
    let live = device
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
    let outcome: Result<AddedCloneUnmount, StepRefusal> = unmount_with_the_handler(
        common_dir,
        destination,
        record.clone_dataset.as_str(),
        live.guid,
    );
    let mut lines: Vec<String> = Vec::new();
    for line in clean_up_after_the_unmount(common_dir, live.guid) {
        lines.push(format!("monochromatic-git-policy-cli: {line}\n"));
    }
    return match outcome {
        Ok(AddedCloneUnmount::Unmounted) => Ok((AddedCloneUnmount::Unmounted, lines)),
        Ok(AddedCloneUnmount::HeldByAnotherNamespace) => {
            match write_the_mount_request_back(record) {
                Ok(()) => Ok((AddedCloneUnmount::HeldByAnotherNamespace, lines)),
                Err(why) => Err(StepRefusal::refused(format!(
                    "the handler refused to unmount `{}` because another mount namespace holds it, and the clone's mount request could not be written back ({why}), so nothing is filled and the clone, its snapshot and its records stand",
                    record.clone_dataset
                ))),
            }
        }
        Err(failure) => {
            let still_mounted: bool = match the_mount_at(destination, record.clone_dataset.as_str())
            {
                Ok(found) => found.is_some(),
                Err(refusal) => return Err(StepRefusal::refused(refusal)),
            };
            if !still_mounted {
                return Ok((AddedCloneUnmount::Unmounted, lines));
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
///  Unmount a clone at one slot through the handler,
///  taking only the dataset and identity the unmount needs.
/// Why:
///  The recovery's second clone has no binding record of its own;
///  its own compare-clone record names it,
///  and this is the same verified unmount.
///
/// # Errors
/// The handler refused the unmount or the mount is still there.
pub(super) fn unmount_a_clone_at(
    common_dir: &Path,
    destination: &Path,
    clone_dataset: &str,
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
) -> Result<AddedCloneUnmount, String> {
    return match unmount_with_the_handler(common_dir, destination, clone_dataset, clone_guid) {
        Ok(answer) => Ok(answer),
        Err(refusal) => Err(refusal.message),
    };
}

/// What:
///  Ask a staged unmount with two callables the crate's closure rule accepts.
/// Why:
///  `AStagedUnmount::request` takes callables without a `'static` bound,
///  so this wrapper names that bound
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
///  The staged request runs through named callables,
///  and the state they carry is cloned first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unmountWithTheHandler(steps, record, cloneGuid): Result<AddedCloneUnmount, StepRefusal> {
///   return askTheStagedUnmount(staged, () => values, (answer, nonce) => verify(answer, nonce));
/// }
/// ```
fn unmount_with_the_handler(
    common_dir: &Path,
    destination: &Path,
    clone_dataset: &str,
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
) -> Result<AddedCloneUnmount, StepRefusal> {
    let unmount: LiveRemovalUnmount = match LiveRemovalUnmount::open(common_dir, clone_dataset) {
        Ok(unmount) => unmount,
        Err(stop) => return Err(StepRefusal::refused(stop.message())),
    };
    let staging = LiveRemovalStagingFolder::new();
    let values: NvList = NvList::new();
    let staged = AStagedUnmount {
        common_dir,
        clone_guid,
        staging: &staging,
        unmount: &unmount,
    };
    let checked_destination: std::path::PathBuf = destination.to_path_buf();
    let checked_dataset: String = String::from(clone_dataset);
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
            let mounted: bool =
                match the_mount_at(checked_destination.as_path(), checked_dataset.as_str()) {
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
    drop(staging);
    return result;
}
