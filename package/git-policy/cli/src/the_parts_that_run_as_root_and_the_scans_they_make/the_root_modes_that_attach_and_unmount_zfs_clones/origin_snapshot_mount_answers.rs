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
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use std::fs::File;
use std::path::Path;
use super::origin_snapshot_mount_places::MOUNT_POINT_NAME;
use super::origin_snapshot_mount_places::TAG;
use super::origin_snapshot_mount_places::OriginSnapshotMountPlaces;
use super::origin_snapshot_mount_record::OriginSnapshotMountRecord;
use super::origin_snapshot_mount_record::read_record;
use super::origin_snapshot_mount_record::remove_record;
use super::origin_snapshot_mount_folders::open_standing_parent;
use super::origin_snapshot_mount_folders::open_mount_point;
use super::origin_snapshot_mount_folders::owner_still_runs;
use super::origin_snapshot_mount_calls::OriginSnapshotMountCalls;
use super::origin_snapshot_mount_proof::refuse_with_receipt;
use super::origin_snapshot_mount_proof::prove_request;
use super::origin_snapshot_mount_mount::mount_for_request;
use super::origin_snapshot_mount_answers_unmount::unmount_for_request;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::MountRequest;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReceiptStanding;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::standing_of;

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
    // What: a request whose add process this root namespace cannot see to run, with no record left, is answered with one refusal per boot.
    // Why:  the property stays on the clone after the add finishes and after a reboot, so an add in another process namespace would wait its whole bound and every event of that clone would count the request unanswered until a receipt stands for this boot; a standing receipt keeps later sweeps silent.
    if !owner_still_runs(request.owner_pid, request.owner_birth.as_str())
        && read_record(places, verified.dataset)?.is_none()
    {
        let expected: MountRequest = MountRequest {
            dataset: verified.dataset.clone(),
            operation: request.operation,
            nonce: request.nonce.clone(),
            boot: String::from(boot),
        };
        let answered: bool = match places.receipts.read(verified.dataset) {
            Ok(Some(receipt)) => {
                matches!(standing_of(&expected, &receipt), ReceiptStanding::Answer(_))
            }
            _ => false,
        };
        if answered {
            return Ok(None);
        }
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
    let answer: Result<String, String> = match request.operation {
        MountOperation::Mount => mount_for_request(
            places, calls, &request, verified, facts, checkout, boot, time,
        ),
        MountOperation::Unmount => {
            unmount_for_request(places, calls, &request, verified, facts, boot, time)
        }
    };
    return match answer {
        Ok(line) => Ok(Some(line)),
        Err(said) => {
            warn(TAG, said.as_str());
            // What: an answer that failed without filing a receipt gets a refusal filed where the account looks.
            // Why:  the account learns at once which act and path failed, and names AppArmor's rules as a place to look; a failed unmount's own Cancelled receipt stays.
            let already_filed: bool = matches!(
                places.receipts.read(verified.dataset),
                Ok(Some(receipt))
                    if receipt.nonce == request.nonce
                        && receipt.operation == request.operation
            );
            if already_filed {
                return Err(said);
            }
            match refuse_with_receipt(
                places,
                verified,
                &request.nonce,
                request.operation,
                "places",
                said.clone(),
                boot,
                time,
            ) {
                Ok(_line) => Err(said),
                Err(filing) => Err(format!(
                    "{said}; and filing the refusal where the account looks failed too: {filing}"
                )),
            }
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
            Ok(None) => {}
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
