//! What:
//!  Test which handler replies can settle a claim before a directory is removed.
//! Why:
//!  A refused step can report cancellation too.
//!  It must not release a claim.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert(!accepts({ outcome: "cancelled", failedStep: "holder-held" }));
//! ```

use super::{check_answer, settled_answer};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{CloneMountReceipt, ReceiptMountIdentity, ReceiptOutcome};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use super::super::staged_folder_identity::StagedFolderIdentity;
use super::super::staged_folder_record_text::StagedFolderRecord;
use super::super::staging_claim::StagingClaim;

/// The GUID the fixtures use.
fn guid() -> DatasetGuid {
    return DatasetGuid::parse("1234567890123456789").expect("the fixture GUID parses");
}

/// One whole record.
fn record() -> StagedFolderRecord {
    return StagedFolderRecord {
        component: crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name(guid()),
        dataset: String::from("pool/clones/one"),
        guid: guid(),
        identity: StagedFolderIdentity {
            device: 42,
            filesystem_id: Some(77),
            inode: 7,
            birth: Some((1_700_000_000, 12)),
            owner: 1000,
            mode: 0o700,
        },
        handle_type: 1,
        handle: vec![0xab, 0xcd, 0x00, 0xff],
        nonce: String::from("0123456789abcdef0123456789abcdef"),
        namespace_device: 3,
        namespace_inode: 9,
        boot: String::from("11111111-2222-3333-4444-555555555555"),
    };
}

/// A completed unmount observed by the command that prepared it.
fn attempt() -> (StagingClaim, StagedFolderRecord, CloneMountReceipt) {
    let record = record();
    let claim = StagingClaim {
        guid: record.guid,
        nonce: record.nonce.clone(),
        owner: String::from("only the owner gate reads this token"),
        attempt: Some(String::from("00112233445566778899aabbccddeeff")),
        attempt_ended: false,
        identity: record.identity.clone(),
    };
    let receipt = CloneMountReceipt {
        dataset: record.guid,
        operation: MountOperation::Unmount,
        nonce: RequestNonce::parse(&record.nonce).expect("valid request nonce"),
        outcome: ReceiptOutcome::Done,
        mount: None,
        failed_step: None,
        errno: None,
        boot: record.boot.clone(),
        time: String::from("2026-12-13T18:00:00Z"),
        said: None,
    };
    return (claim, record, receipt);
}

/// Keep the namespace as recorded,
/// varying one piece of the answer at a time.
fn accepts(
    claim: &StagingClaim,
    record: &StagedFolderRecord,
    answer: &CloneMountReceipt,
) -> bool {
    return check_answer(
        claim,
        record,
        &record.boot,
        || return Ok((record.namespace_device, record.namespace_inode)),
        || return Ok(Some(answer.clone())),
    )
    .is_ok();
}

/// A claim and its record may carry different device numbers of one folder after a reboot.
#[test]
fn the_answer_accepts_a_device_number_that_moved_after_a_reboot() {
    let (claim, record, receipt) = attempt();
    let mut moved = claim.clone();
    moved.identity.device = moved.identity.device.wrapping_add(1);
    assert!(accepts(&moved, &record, &receipt));
}

#[test]
fn the_answer_names_the_same_folder_and_attempt() {
    let (claim, record, receipt) = attempt();
    assert!(accepts(&claim, &record, &receipt));
    let other = RequestNonce::fresh().expect("another request");
    let guid = DatasetGuid::parse("551").expect("a second clone");
    let mut replacement = claim.clone();
    replacement.identity.inode += 1;
    assert!(!accepts(&replacement, &record, &receipt));
    assert!(!accepts(
        &StagingClaim {
            guid,
            ..claim.clone()
        },
        &record,
        &receipt
    ));
    assert!(!accepts(
        &StagingClaim {
            nonce: other.as_str().to_owned(),
            ..claim.clone()
        },
        &record,
        &receipt
    ));
    for changed in [
        CloneMountReceipt {
            nonce: other,
            ..receipt.clone()
        },
        CloneMountReceipt {
            dataset: guid,
            ..receipt.clone()
        },
        CloneMountReceipt {
            operation: MountOperation::Mount,
            ..receipt.clone()
        },
        CloneMountReceipt {
            outcome: ReceiptOutcome::Refused,
            ..receipt.clone()
        },
        CloneMountReceipt {
            outcome: ReceiptOutcome::Failed,
            ..receipt.clone()
        },
        CloneMountReceipt {
            boot: String::new(),
            ..receipt.clone()
        },
        CloneMountReceipt {
            errno: Some(String::from("EBUSY")),
            ..receipt.clone()
        },
    ] {
        assert!(!accepts(&claim, &record, &changed), "{changed:?}");
    }
}

#[test]
fn cancellation_must_confirm_reattachment_of_this_dataset() {
    let (claim, record, mut receipt) = attempt();
    receipt.outcome = ReceiptOutcome::Cancelled;
    receipt.failed_step = Some(String::from("holder-held"));
    assert!(!accepts(&claim, &record, &receipt));
    receipt.failed_step = Some(String::from("bind-gone"));
    assert!(!accepts(&claim, &record, &receipt));
    receipt.mount = Some(ReceiptMountIdentity {
        mount_id: 3,
        device: record.identity.device,
        inode: record.identity.inode,
        source: record.dataset.clone(),
        canonical_path: String::from("/slot"),
    });
    assert!(accepts(&claim, &record, &receipt));
    receipt.failed_step = Some(String::from("bind-present"));
    assert!(accepts(&claim, &record, &receipt));
    receipt
        .mount
        .as_mut()
        .expect("the mount")
        .source
        .push_str("-other");
    assert!(!accepts(&claim, &record, &receipt));
    receipt.failed_step = Some(String::from("holder-held"));
    assert!(!settled_answer(&receipt, &record));
}

#[test]
fn the_same_boot_needs_a_matching_namespace_and_a_readable_reply() {
    let (claim, record, receipt) = attempt();
    let ns = (record.namespace_device, record.namespace_inode);
    for other in [(ns.0 + 1, ns.1), (ns.0, ns.1 + 1)] {
        assert!(
            check_answer(
                &claim,
                &record,
                &record.boot,
                || return Ok(other),
                || return Ok(Some(receipt.clone()))
            )
            .is_err()
        );
    }
    assert!(
        check_answer(
            &claim,
            &record,
            &record.boot,
            || return Err(std::io::Error::other("namespace")),
            || return Ok(Some(receipt))
        )
        .is_err()
    );
    for missed in [Ok(None), Err(String::from("unreadable directory"))] {
        assert!(
            check_answer(
                &claim,
                &record,
                &record.boot,
                || return Ok(ns),
                || return missed
            )
            .is_err()
        );
    }
}

#[test]
fn only_a_proven_different_boot_retires_the_old_namespace() {
    let (claim, mut record, _) = attempt();
    let now = "55555555-4444-3333-2222-111111111111";
    let check = |folder: &StagedFolderRecord, live: &str| {
        return check_answer(
            &claim,
            folder,
            live,
            || panic!("retired namespace"),
            || panic!("retired reply"),
        );
    };
    check(&record, now).expect("a record from an earlier boot still needs the mount check");
    assert!(check(&record, "").is_err());
    record.boot = String::from("not a boot ID");
    assert!(check(&record, now).is_err());
}
