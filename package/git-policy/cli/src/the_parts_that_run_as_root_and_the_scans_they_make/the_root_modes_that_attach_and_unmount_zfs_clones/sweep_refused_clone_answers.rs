//! What:
//!  The answer to a clone the checks refused,
//!  and the `refused` receipts a refusal files:
//!  an unavailable key's and a slot folder holding other contents'.
//! Why:
//!  The project's receipt rule is that a refusal files no receipt but one a waiting command can act on
//!  (`doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
//!  "Receipts for refusals"),
//!  and a slot folder holding foreign entries is refused the same way on every sweep until someone moves them,
//!  so its receipt carries the request's nonce and the `slot-entries` step to stop the waiting nudge.
//!  A clone whose own mount already stands at its slot keeps the `done` receipt it filed,
//!  because the key question is not the answer to the request that mount answered.
//!  It is its own file so a reader of the turn's refusals need not read the receipts of its mounts
//!  (rule `MXL`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = refusedByTheChecks(context, 'zpcachyos/…/clones/one', facts, refusal);
//! ```

use super::sweep_clone_check::{
    VerifiedClone,
    slot_of,
};
use super::sweep_dataset_facts::CloneObjectFacts;
use super::sweep_one_clone_answers::receipt_of;
use super::sweep_turn_context_and_outcome::{
    CloneOutcome,
    RECEIPT_STEP,
    SweepContext,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::LookAgainAtSlotRequest;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_refusals::CloneRefusal;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    CloneMountReceipt,
    IntentReading,
    MountIntent,
    ReceiptOutcome,
    clone_mount_receipt::said_that_fits,
    read_intent,
};
/// Module tag for diagnostics.
const TAG: &str = "sweepRefusedCloneAnswers";

/// The answer to a clone the checks refused.
/// An unavailable key is the one refusal that files a receipt,
/// because it is the one a waiting command can act on.
pub(crate) fn refused_by_the_checks(
    context: &SweepContext<'_>,
    name: &str,
    facts: &CloneObjectFacts,
    refusal: &CloneRefusal,
) -> CloneOutcome {
    warn(TAG, refusal.message().as_str());
    // A clone whose own mount already stands at its slot keeps the done receipt it filed: the key question that now
    // refuses its next attach is not the answer to the request that mount answered.
    if matches!(refusal, CloneRefusal::KeyUnavailable { .. })
        && !the_refused_clones_mount_stands(context, name, facts)
        && let Some(receipt) = the_key_refusals_receipt(context, facts, name, refusal.step())
        && let Err(filed) = context.receipts.publish(&receipt)
    {
        return CloneOutcome::Failed {
            name: String::from(name),
            slot: None,
            step: String::from(RECEIPT_STEP),
            said: format!(
                "{} The receipt could not be filed either: {}",
                refusal.message(),
                filed.message()
            ),
        };
    }
    return CloneOutcome::Refused {
        name: String::from(name),
        slot: None,
        step: String::from(refusal.step()),
        said: refusal.message(),
    };
}

/// What:
///  Refuse a mount request with a `refused` receipt that answers this request's nonce.
/// Why:
///  A slot folder holding foreign entries is refused the same way on every sweep until someone moves them,
///  and a refusal with no receipt leaves the request unanswered for the nudge schedule to retry without end.
///  A refused receipt carries the request's nonce and step so the waiting command learns at once and the nudge stops,
///  and a later request with a new nonce is asked again;
///  the handler sentence travels in the receipt's own bounded `said` field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = refuseARequestWithAReceipt(context, verified, request, 'slot-entries', said); // Refused | Failed
/// ```
pub(crate) fn refuse_a_request_with_a_receipt(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    request: &MountIntent,
    step: &str,
    said: String,
) -> CloneOutcome {
    let mut receipt: CloneMountReceipt = receipt_of(
        context,
        verified,
        request,
        ReceiptOutcome::Refused,
        None,
        Some(step),
        None,
    );
    receipt.said = Some(said_that_fits(said.as_str()));
    return match context.receipts.publish(&receipt) {
        Ok(()) => CloneOutcome::Refused {
            name: verified.dataset_name.clone(),
            slot: Some(verified.slot.clone()),
            step: String::from(step),
            said,
        },
        Err(filed) => CloneOutcome::Failed {
            name: verified.dataset_name.clone(),
            slot: Some(verified.slot.clone()),
            step: String::from(RECEIPT_STEP),
            said: format!(
                "{said} The receipt could not be filed either: {}",
                filed.message()
            ),
        },
    };
}

/// Whether the clone a refusal is about already holds its own mount at its slot,
/// which is when a `done` receipt must be kept rather than overwritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stands = theRefusedClonesMountStands(context, name, facts);
/// ```
fn the_refused_clones_mount_stands(
    context: &SweepContext<'_>,
    name: &str,
    facts: &CloneObjectFacts,
) -> bool {
    let Ok(slot) = slot_of(facts.name.as_str(), context.parent_dataset) else {
        return false;
    };
    let request: LookAgainAtSlotRequest<'_> = LookAgainAtSlotRequest {
        checkout: context.checkout,
        slot: slot.as_str(),
    };
    return context.standing.standing_mount_of(&request, name).is_some();
}

/// The receipt an unavailable key files,
/// where the clone's GUID and its request both parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const receipt = keyRefusalsReceipt(context, facts, name, 'key-unavailable');
/// ```
fn the_key_refusals_receipt(
    context: &SweepContext<'_>,
    facts: &CloneObjectFacts,
    name: &str,
    step: &str,
) -> Option<CloneMountReceipt> {
    let dataset =
        crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid::parse(facts.guid.to_string().as_str())
            .ok()?;
    let IntentReading::Request(request) = read_intent(Some(&facts.properties), name) else {
        return None;
    };
    return Some(CloneMountReceipt {
        dataset,
        operation: request.operation,
        nonce: request.nonce,
        outcome: ReceiptOutcome::Refused,
        mount: None,
        failed_step: Some(String::from(step)),
        errno: None,
        said: None,
        boot: String::from(context.boot),
        time: (context.time)(),
    });
}
