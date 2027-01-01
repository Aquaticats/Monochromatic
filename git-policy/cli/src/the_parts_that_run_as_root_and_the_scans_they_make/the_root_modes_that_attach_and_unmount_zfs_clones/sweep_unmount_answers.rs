//! What:
//!  The dataset GUID read and the refusal answer the unmount arm needs.
//! Why:
//!  They are the unmount's own and the sweep's answer file is over its code bound;
//! one file per part keeps both readable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! HandlerDatasetGuids.liveGuid(dataset); refuseAnUnmount(context, verified, request, step, said);
//! ```

use super::sweep_clone_check::VerifiedClone;
use super::sweep_turn_context_and_outcome::{
    CloneOutcome,
    RECEIPT_STEP,
    SweepContext,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    CloneMountReceipt,
    MountIntent,
    ReceiptMountIdentity,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::slot_walk_calls::DatasetGuids;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::{
    ReattachCause,
    UnmountOutcome,
};

/// Module tag for diagnostics.
const TAG: &str = "sweepUnmountAnswers";

/// What:
///  The live dataset GUID read,
///  from the sweep's own pool reader.
/// Why:
///  The unmount's GUID comparison needs the pool's answer,
///  and the handler already holds the one reader a control can script.
pub(crate) struct HandlerDatasetGuids<'a> {
    pub(crate) reader:
        &'a dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader,
}

impl DatasetGuids for HandlerDatasetGuids<'_> {
    fn live_guid(
        &self,
        dataset: &str,
    ) -> Result<crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid, String>{
        let identity = match self.reader.identity(dataset) {
            Ok(identity) => identity,
            Err(refusal) => return Err(refusal.message()),
        };
        return match crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid::parse(
            identity.stats.dds_guid.to_string().as_str(),
        ) {
            Ok(guid) => Ok(guid),
            Err(refusal) => Err(refusal.message()),
        };
    }
}

/// Answer a refusal that stopped the unmount before its turn could build a request.
pub(crate) fn refuse_an_unmount(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    request: &MountIntent,
    step: &str,
    said: String,
) -> CloneOutcome {
    warn(
        TAG,
        format!(
            "slot `{}` refused the unmount at {step}: {said}",
            verified.slot
        )
        .as_str(),
    );
    let mut receipt = super::sweep_one_clone_answers::receipt_of(
        context,
        verified,
        request,
        ReceiptOutcome::Cancelled,
        None,
        Some(step),
        None,
    );
    receipt.said = Some(crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::said_that_fits(said.as_str()));
    if let Err(filed) = context.receipts.publish(&receipt) {
        return CloneOutcome::Failed {
            name: verified.dataset_name.clone(),
            slot: Some(verified.slot.clone()),
            step: String::from(RECEIPT_STEP),
            said: format!(
                "{said} The receipt could not be filed either: {}",
                filed.message()
            ),
        };
    }
    return CloneOutcome::Refused {
        name: verified.dataset_name.clone(),
        slot: Some(verified.slot.clone()),
        step: String::from(step),
        said,
    };
}

/// What:
///  Answer one unmount outcome,
///  filing only the receipts the accepted decisions give.
/// Why:
///  Step 8's decision files no receipt for a refusal but an unavailable key's,
///  and the staging record gives one unmount outcome a receipt:
///  the successful rollback.
///  A done unmount files its `done` receipt because the wrapper's cleanup reads it,
///  and every other refusal is left to the sweep's line and the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = answerTheUnmount(context, verified, request, turnOutcome);
/// ```
pub(crate) fn answer_the_unmount(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    request: &MountIntent,
    outcome: UnmountOutcome,
) -> CloneOutcome {
    let receipt: Option<CloneMountReceipt> = match &outcome {
        UnmountOutcome::Unmounted {
            ..
        } => Some(super::sweep_one_clone_answers::receipt_of(
            context,
            verified,
            request,
            ReceiptOutcome::Done,
            None,
            None,
            None,
        )),
        UnmountOutcome::Reattached {
            cause: ReattachCause::MisplacedRolledBack,
            ..
        } => Some(super::sweep_one_clone_answers::receipt_of(
            context,
            verified,
            request,
            ReceiptOutcome::Refused,
            None,
            Some("misplaced-rolled-back"),
            None,
        )),
        UnmountOutcome::Reattached {
            mount_id,
            slot,
            bind_gone,
            device,
            inode,
            cause: ReattachCause::Busy,
        } => Some(super::sweep_one_clone_answers::receipt_of(
            context,
            verified,
            request,
            ReceiptOutcome::Cancelled,
            Some(ReceiptMountIdentity {
                mount_id: *mount_id,
                device: *device,
                inode: *inode,
                source: verified.dataset_name.clone(),
                canonical_path: slot.display().to_string(),
            }),
            Some(if *bind_gone {
                "bind-gone"
            } else {
                "bind-present"
            }),
            None,
        )),
        UnmountOutcome::Retained {
            step,
            said,
            ..
        }
        | UnmountOutcome::Refused {
            step,
            said,
            ..
        } => Some({
            let mut filed = super::sweep_one_clone_answers::receipt_of(
                context,
                verified,
                request,
                ReceiptOutcome::Cancelled,
                None,
                Some(step.as_str()),
                None,
            );
            filed.said = Some(crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::said_that_fits(said.as_str()));
            filed
        }),
    };
    if let Some(filed_receipt) = receipt
        && let Err(filed) = context.receipts.publish(&filed_receipt)
    {
        return CloneOutcome::Failed {
            name: verified.dataset_name.clone(),
            slot: Some(verified.slot.clone()),
            step: String::from(RECEIPT_STEP),
            said: format!(
                "the unmount's receipt could not be filed: {}",
                filed.message()
            ),
        };
    }
    return match outcome {
        UnmountOutcome::Unmounted {
            mount_id,
            ..
        } => CloneOutcome::Unmounted {
            name: verified.dataset_name.clone(),
            slot: verified.slot.clone(),
            mount_id,
        },
        UnmountOutcome::Reattached {
            mount_id,
            bind_gone,
            ..
        } => CloneOutcome::Reattached {
            name: verified.dataset_name.clone(),
            slot: verified.slot.clone(),
            mount_id,
            bind_gone,
        },
        UnmountOutcome::Retained {
            step,
            said,
            ..
        } => CloneOutcome::Failed {
            name: verified.dataset_name.clone(),
            slot: Some(verified.slot.clone()),
            step,
            said,
        },
        UnmountOutcome::Refused {
            step,
            said,
            ..
        } => CloneOutcome::Refused {
            name: verified.dataset_name.clone(),
            slot: Some(verified.slot.clone()),
            step,
            said,
        },
    };
}
