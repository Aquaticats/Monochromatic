//! What:
//!  The unmount arm of one clone's turn:
//!  the slot's claim,
//!  the slot's record,
//!  the account's cache and its pin,
//!  the staged unmount a stopped sweep left behind,
//!  the slot read again under the claim,
//!  and the unmount turn itself.
//! Why:
//!  An unmount this build cannot carry out is answered,
//!  never left to silence a caller reads as a timeout,
//!  and each refusal on the way is answered by the unmount's own file
//!  (`doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
//!  "Receipts for refusals";
//!  `doc/planning/cli-git-zfs-slot-identity-store-per-slot-files-design.md`,
//!  "The sweep plan step 8").
//!  The answer to an unmount is its own file because it is not the answer to a mount,
//!  and each has to stay short enough to read whole
//!  (rule `MXL`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = answerUnmount(context, verified, request);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::sweep_unmount_under_the_claim_turn::answer_unmount_under_the_claim;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::VerifiedClone;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::{
    CloneOutcome,
    SweepContext,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::MountIntent;

/// What:
///  Answer an unmount request with the step that builds it,
///  and leave the durable intent as it is.
/// Why:
///  The design answers every request with a receipt,
///  and an unmount that this build cannot carry out is answered rather than by silence the caller reads as a timeout;
///  the project's receipt rule files nothing for a refusal but an unavailable key,
///  so the answer is the sweep's line and the handler's journal,
///  and the durable intent stands for plan step 9.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = answerUnmount(verified, request);
/// ```
pub(super) fn answer_unmount(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    request: &MountIntent,
    properties: &monochromatic_zfs_request_to_openzfs_kernel_device::NvList,
) -> CloneOutcome {
    let claim = match context.claims.claim(verified.slot.as_str()) {
        Ok(claim) => claim,
        Err(refusal) => {
            return CloneOutcome::Held {
                name: verified.dataset_name.clone(),
                slot: verified.slot.clone(),
                said: refusal.message(),
            };
        }
    };
    let outcome: CloneOutcome =
        answer_unmount_under_the_claim(context, verified, request, properties);
    claim.release();
    return outcome;
}
