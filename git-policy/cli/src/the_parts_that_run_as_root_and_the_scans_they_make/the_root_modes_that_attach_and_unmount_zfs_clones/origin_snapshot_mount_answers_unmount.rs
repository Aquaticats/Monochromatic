//! What:
//!  Answering one proved unmount request of an origin snapshot mount.
//! Why:
//!  The unmount,
//!  its answer and its record's removal stand apart from the mount act and the request proof.

use super::origin_snapshot_mount_places::MOUNT_POINT_NAME;
use super::origin_snapshot_mount_places::OriginSnapshotMountPlaces;
use super::origin_snapshot_mount_calls::OriginSnapshotMountCalls;
use super::origin_snapshot_mount_folders::open_mount_point;
use super::origin_snapshot_mount_folders::open_standing_parent;
use super::origin_snapshot_mount_folders::prepare_base;
use super::origin_snapshot_mount_proof::receipt_of;
use super::origin_snapshot_mount_proof::refuse_with_receipt;
use super::origin_snapshot_mount_record::OriginSnapshotMountRecord;
use super::origin_snapshot_mount_record::read_record;
use super::origin_snapshot_mount_record::remove_record;
use super::origin_snapshot_mount_request::OriginSnapshotMountRequest;
use super::sweep_clone_check::VerifiedClone;
use super::sweep_dataset_facts::CloneObjectFacts;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use std::fs::File;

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
            if let Err(error) = places.receipts.publish(&receipt) {
                return Err(error.message());
            }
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
            if let Err(error) = places.receipts.publish(&receipt) {
                return Err(error.message());
            }
            return Ok(format!(
                "origin snapshot of `{}` was already gone",
                verified.dataset_name
            ));
        }
    };
    let base_id: u64 = calls.mount_id(&base)?;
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
        if let Err(error) = places.receipts.publish(&receipt) {
            return Err(error.message());
        }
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
    if let Err(error) = places.receipts.publish(&receipt) {
        return Err(error.message());
    }
    return Ok(format!(
        "origin snapshot `{}` unmounted for `{}`",
        facts.origin, verified.dataset_name
    ));
}
