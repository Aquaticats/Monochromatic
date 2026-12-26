//! What:
//!  Answering and unmounting one origin snapshot mount request.
//! Why:
//!  The answer,
//!  the unmount and the record's removal stand together,
//!  apart from the mount act.

use super::origin_snapshot_mount_request::OriginSnapshotMountRequest;
use super::origin_snapshot_mount_request::RequestReading;
use super::origin_snapshot_mount_request::read_request;
use super::sweep_clone_check::VerifiedClone;
use super::sweep_dataset_facts::CloneObjectFacts;
use super::sweep_dataset_reader::DatasetReader;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use std::fs::File;
use std::path::Path;
use super::origin_snapshot_mount_places::MOUNT_POINT_NAME;
use super::origin_snapshot_mount_places::TAG;
use super::origin_snapshot_mount_places::OriginSnapshotMountPlaces;
use super::origin_snapshot_mount_record::OriginSnapshotMountRecord;
use super::origin_snapshot_mount_record::read_record;
use super::origin_snapshot_mount_record::remove_record;
use super::origin_snapshot_mount_folders::prepare_base;
use super::origin_snapshot_mount_folders::open_standing_parent;
use super::origin_snapshot_mount_folders::open_mount_point;
use super::origin_snapshot_mount_folders::owner_still_runs;
use super::origin_snapshot_mount_calls::OriginSnapshotMountCalls;
use super::origin_snapshot_mount_proof::receipt_of;
use super::origin_snapshot_mount_proof::refuse_with_receipt;
use super::origin_snapshot_mount_proof::prove_request;
use super::origin_snapshot_mount_mount::mount_for_request;

/// Unmount the snapshot for a proved unmount request.
pub(super) fn unmount_for_request(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    request: &OriginSnapshotMountRequest,
    verified: &VerifiedClone,
    facts: &CloneObjectFacts,
    boot: &str,
    time: &str,
) -> Result<String, String> {
    let base: File = prepare_base(places, Some(request.account))?;
    let record: OriginSnapshotMountRecord = match read_record(places, verified.dataset)? {
        Some(record) => record,
        None => {
            let receipt: CloneMountReceipt = receipt_of(
                verified,
                &request.nonce,
                MountOperation::Unmount,
                ReceiptOutcome::Done,
                None,
                None,
                None,
                None,
                boot,
                time,
            );
            places
                .receipts
                .publish(&receipt)
                .map_err(|error| return error.message())?;
            return Ok(format!(
                "origin snapshot of `{}` already unmounted",
                verified.dataset_name
            ));
        }
    };
    if record.source != facts.origin
        || record.snapshot_guid != request.snapshot_guid
        || record.snapshot_createtxg != request.snapshot_createtxg
        || record.account != request.account
    {
        let said: String = String::from(
            "the standing snapshot mount record names another snapshot, transaction or account than this request",
        );
        return refuse_with_receipt(
            places,
            verified,
            &request.nonce,
            MountOperation::Unmount,
            "record-identity",
            said,
            boot,
            time,
        );
    }
    let parent: File = match open_standing_parent(&base, record.nonce.as_str())? {
        Some(parent) => parent,
        None => {
            remove_record(places, verified.dataset)?;
            let receipt: CloneMountReceipt = receipt_of(
                verified,
                &request.nonce,
                MountOperation::Unmount,
                ReceiptOutcome::Done,
                None,
                None,
                None,
                None,
                boot,
                time,
            );
            places
                .receipts
                .publish(&receipt)
                .map_err(|error| return error.message())?;
            return Ok(format!(
                "origin snapshot of `{}` was already gone",
                verified.dataset_name
            ));
        }
    };
    let base_id: u64 = calls.mount_id(&base).map_err(|said| return said)?;
    let expected_id: Option<u64> = match record.mount_id {
        Some(id) => Some(id),
        None => match open_mount_point(&parent)? {
            None => None,
            Some(point) => match calls.mount_id(&point)? {
                id if id == base_id => None,
                id => Some(id),
            },
        },
    };
    if let Some(recorded_id) = expected_id
        && let Err((errno, said)) = calls.unmount(&parent, MOUNT_POINT_NAME, recorded_id)
    {
        let receipt: CloneMountReceipt = receipt_of(
            verified,
            &request.nonce,
            MountOperation::Unmount,
            ReceiptOutcome::Cancelled,
            None,
            Some("unmount"),
            Some(errno.to_string()),
            Some(said.clone()),
            boot,
            time,
        );
        places
            .receipts
            .publish(&receipt)
            .map_err(|error| return error.message())?;
        return Err(format!(
            "the origin snapshot `{}` at {} is still mounted and the next sweep will report it again: {said}",
            facts.origin,
            places.mount_path(&record.nonce).display()
        ));
    }
    remove_record(places, verified.dataset)?;
    let _ = calls.remove_dir(&base, record.nonce.as_str());
    let receipt: CloneMountReceipt = receipt_of(
        verified,
        &request.nonce,
        MountOperation::Unmount,
        ReceiptOutcome::Done,
        None,
        None,
        None,
        None,
        boot,
        time,
    );
    places
        .receipts
        .publish(&receipt)
        .map_err(|error| return error.message())?;
    return Ok(format!(
        "origin snapshot `{}` unmounted for `{}`",
        facts.origin, verified.dataset_name
    ));
}

/// Answer one clone's origin snapshot mount property.
/// Returns nothing when the clone carries no local request.
pub(crate) fn answer_origin_snapshot_request(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    facts: &CloneObjectFacts,
    verified: &VerifiedClone,
    reader: &dyn DatasetReader,
    checkout: &Path,
    checkout_dataset: &str,
    boot: &str,
    time: &str,
) -> Result<Option<String>, String> {
    let request: OriginSnapshotMountRequest = match read_request(
        Some(&facts.properties),
        facts.name.as_str(),
    ) {
        RequestReading::Absent => return Ok(None),
        RequestReading::Inherited {
            from,
        } => {
            warn(
                    TAG,
                    format!(
                        "the origin snapshot mount request of `{}` is inherited from {from} and authorizes nothing",
                        facts.name
                    )
                    .as_str(),
                );
            return Ok(None);
        }
        RequestReading::Refused(refusal) => {
            let said: String = refusal.message();
            warn(TAG, said.as_str());
            return Err(said);
        }
        RequestReading::Request(request) => request,
    };
    // What: an ended add's property with no record left is answered with nothing.
    // Why:  the property stays on the clone after the add finishes, and a refusal receipt for it would warn on every later sweep and spend the pass budget.
    if !owner_still_runs(request.owner_pid, request.owner_birth.as_str())
        && read_record(places, verified.dataset)?.is_none()
    {
        return Ok(None);
    }
    if let Err((step, said)) = prove_request(
        &request,
        verified,
        facts,
        reader,
        checkout,
        checkout_dataset,
    ) {
        warn(TAG, said.as_str());
        return refuse_with_receipt(
            places,
            verified,
            &request.nonce,
            request.operation,
            step,
            said,
            boot,
            time,
        )
        .map(Some);
    }
    return match request.operation {
        MountOperation::Mount => mount_for_request(
            places, calls, &request, verified, facts, checkout, boot, time,
        )
        .map(Some),
        MountOperation::Unmount => {
            unmount_for_request(places, calls, &request, verified, facts, boot, time).map(Some)
        }
    };
}

/// Unmount one recorded snapshot mount and remove its record and folder.
pub(super) fn take_record_away(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    base: &File,
    record: &OriginSnapshotMountRecord,
    why: &str,
) {
    let name: &str = record.nonce.as_str();
    let folder: Option<File> = match open_standing_parent(base, name) {
        Ok(folder) => folder,
        Err(said) => {
            warn(
                TAG,
                format!(
                    "the origin snapshot mount of `{}` at {}: {said}",
                    record.clone,
                    places.mount_path(&record.nonce).display()
                )
                .as_str(),
            );
            return;
        }
    };
    let base_id: u64 = calls.mount_id(base).unwrap_or(0);
    let mut gone_or_taken: bool = true;
    if let Some(held) = folder {
        let expected_id: Result<Option<u64>, String> = match record.mount_id {
            Some(id) => Ok(Some(id)),
            None => match open_mount_point(&held) {
                Ok(None) => Ok(None),
                Ok(Some(point)) => match calls.mount_id(&point) {
                    Ok(id) if id == base_id => Ok(None),
                    Ok(id) => Ok(Some(id)),
                    Err(said) => Err(said),
                },
                Err(said) => Err(said),
            },
        };
        match expected_id {
            Ok(None) => {
                let _ = calls.unmount(&held, MOUNT_POINT_NAME, 0);
            }
            Ok(Some(recorded_id)) => {
                if let Err((_errno, said)) = calls.unmount(&held, MOUNT_POINT_NAME, recorded_id) {
                    warn(TAG, format!("the origin snapshot mount of `{}` at {} is still mounted ({why}) and the sweep goes on without it: {said}", record.clone, places.mount_path(&record.nonce).display()).as_str());
                    gone_or_taken = false;
                }
            }
            Err(said) => {
                warn(
                    TAG,
                    format!(
                        "the origin snapshot mount of `{}` at {} could not be read ({why}): {said}",
                        record.clone,
                        places.mount_path(&record.nonce).display()
                    )
                    .as_str(),
                );
                gone_or_taken = false;
            }
        }
    }
    if !gone_or_taken {
        return;
    }
    if let Err(error) = remove_record(places, record.dataset_guid) {
        warn(TAG, error.as_str());
    }
    if let Err(error) = calls.remove_dir(base, name) {
        warn(
            TAG,
            format!(
                "the private snapshot folder {} could not be removed: {error}",
                places.mount_path(&record.nonce).display()
            )
            .as_str(),
        );
    }
}
