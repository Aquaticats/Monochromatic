//! What:
//!  Proving one origin snapshot mount request against the pool and answering with a receipt.
//! Why:
//!  The proof and its receipt reading stand apart from the handler's mount and unmount acts.

use super::origin_snapshot_mount_request::OriginSnapshotMountRequest;
use super::sweep_clone_check::VerifiedClone;
use super::sweep_covered_entry::the_required_owner;
use super::sweep_dataset_facts::CloneObjectFacts;
use super::sweep_dataset_reader::DatasetReader;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptMountIdentity;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::Path;
use super::origin_snapshot_mount_places::OriginSnapshotMountPlaces;
use super::origin_snapshot_mount_folders::owner_still_runs;

/// One receipt for one request,
/// with no mount identity unless it reports one.
pub(super) fn receipt_of(
    verified: &VerifiedClone,
    nonce: &RequestNonce,
    operation: MountOperation,
    outcome: ReceiptOutcome,
    mount: Option<ReceiptMountIdentity>,
    failed_step: Option<&str>,
    errno: Option<String>,
    said: Option<String>,
    boot: &str,
    time: &str,
) -> CloneMountReceipt {
    return CloneMountReceipt {
        dataset: verified.dataset,
        operation,
        nonce: nonce.clone(),
        outcome,
        mount,
        failed_step: failed_step.map(String::from),
        errno,
        said,
        boot: String::from(boot),
        time: String::from(time),
    };
}

/// File one refusal receipt for a request that could not be honoured.
pub(super) fn refuse_with_receipt(
    places: &OriginSnapshotMountPlaces,
    verified: &VerifiedClone,
    nonce: &RequestNonce,
    operation: MountOperation,
    step: &str,
    said: String,
    boot: &str,
    time: &str,
) -> Result<String, String> {
    let receipt: CloneMountReceipt = receipt_of(
        verified,
        nonce,
        operation,
        ReceiptOutcome::Refused,
        None,
        Some(step),
        None,
        Some(crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::said_that_fits(said.as_str())),
        boot,
        time,
    );
    // What: a refusal whose own results folder cannot be made is filed in the clone mount results folder instead.
    // Why:  that folder already stands and the account's wait reads the refusal there, so one failed mkdir never leaves the add waiting its whole bound.
    if let Err(refusal) = places.receipts.publish(&receipt) {
        if let Err(fallback) = places
            .fallback_receipts
            .publish_origin_snapshot_answer(&receipt)
        {
            return Err(format!(
                "the origin snapshot mount refusal could not be filed in {} ({}) nor in {} ({})",
                places.receipts.directory().display(),
                refusal.message(),
                places.fallback_receipts.directory().display(),
                fallback.message()
            ));
        }
    }
    return Ok(format!(
        "origin snapshot request for `{}` refused at {step}: {said}",
        verified.dataset_name
    ));
}

/// Prove one request against the live pool and the checkout's account.
pub(super) fn prove_request(
    request: &OriginSnapshotMountRequest,
    verified: &VerifiedClone,
    facts: &CloneObjectFacts,
    reader: &dyn DatasetReader,
    checkout: &Path,
    checkout_dataset: &str,
) -> Result<(), (&'static str, String)> {
    if request.dataset_guid != verified.dataset {
        return Err((
            "dataset-guid",
            format!(
                "the request names dataset GUID {}, and the pool shows {} for `{}`",
                request.dataset_guid.file_name(),
                verified.dataset.file_name(),
                verified.dataset_name
            ),
        ));
    }
    let prefix: String = format!("{checkout_dataset}@");
    if !facts.origin.starts_with(prefix.as_str()) {
        return Err((
            "snapshot-dataset",
            format!(
                "the request names a snapshot of `{checkout_dataset}`, and the clone's origin is `{}`",
                facts.origin
            ),
        ));
    }
    let identity = match reader.identity(facts.origin.as_str()) {
        Ok(identity) => identity,
        Err(failure) => {
            return Err((
                "snapshot-read",
                format!(
                    "the origin snapshot `{}` could not be read from the pool ({})",
                    facts.origin,
                    failure.message()
                ),
            ));
        }
    };
    if identity.stats.dds_is_snapshot == 0 {
        return Err((
            "snapshot-identity",
            format!("`{}` is not a snapshot in the pool", facts.origin),
        ));
    }
    if identity.stats.dds_guid != request.snapshot_guid.value() {
        return Err((
            "snapshot-guid",
            format!(
                "the request names snapshot GUID {}, and the pool shows {} for `{}`",
                request.snapshot_guid.file_name(),
                identity.stats.dds_guid,
                facts.origin
            ),
        ));
    }
    if identity.stats.dds_creation_txg != request.snapshot_createtxg {
        return Err((
            "snapshot-createtxg",
            format!(
                "the request names creation transaction {}, and the pool shows {} for `{}`",
                request.snapshot_createtxg, identity.stats.dds_creation_txg, facts.origin
            ),
        ));
    }
    let account: u32 = match the_required_owner(checkout) {
        Ok(account) => account,
        Err(refusal) => {
            return Err((
                "account",
                format!(
                    "the account that owns the checkout could not be read ({})",
                    refusal.message()
                ),
            ));
        }
    };
    if request.account != account {
        return Err((
            "account",
            format!(
                "the request names account {}, and the checkout belongs to account {account}",
                request.account
            ),
        ));
    }
    if !owner_still_runs(request.owner_pid, request.owner_birth.as_str()) {
        return Err((
            "owner-gone",
            String::from(
                "the add process the request names cannot be seen running with its recorded birth identity in the root process namespace, so its snapshot mount is refused",
            ),
        ));
    }
    return Ok(());
}
