//! What:
//!  The end of a slot's record after an unmount this handler finished.
//! Why:
//!  The unmount turn calls this once the handler proved the live slot folder is the recorded one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! endTheSlotRecordAfterUnmount(context, verified, store);
//! ```

use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneFolderIdentity,
    HoldCloneSlotRequest,
    SlotIdentityStore,
    StoreRefusal,
    hold_clone_slot_under_root_control,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::VerifiedClone;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::SweepContext;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
use std::path::PathBuf;

/// The canonical slot path of the clone an unmount answers for.
pub(super) fn canonical_slot_for_the_answer(
    context: &SweepContext<'_>,
    slot: &str,
) -> PathBuf {
    return context.checkout.join(".claude/worktrees").join(slot);
}

/// Module tag for diagnostics.
pub(super) const TAG: &str = "sweepUnmountUnderTheClaim";

/// What:
///  End the slot's record after an unmount this handler finished,
///  once the live slot folder is proved to be the recorded one.
/// Why:
///  Any unmount the handler serves ends the record,
///  whether the account asked for it or a removal did,
///  because root cannot tell the two apart;
///  the account gains nothing a fresh name would not give it,
///  since root reaches the folder only through the walk that follows no link and crosses no mount.
///  The end runs after the answer is filed and still under the slot's claim,
///  so a slow drive cannot make the waiting command give up on an unmount that is done.
///  Only the folder the record names ends it;
///  a folder another account put in its place leaves the record standing,
///  and a record already gone is the same end state.
///  A kept record never turns a finished unmount into a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endTheSlotRecordAfterUnmount(context, verified, store);
/// ```
pub(super) fn end_the_slot_record_after_unmount(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    store: &SlotIdentityStore,
) {
    match store.slot(verified.slot.as_str()) {
        Ok(_recorded) => {}
        Err(StoreRefusal::NoSlotRecord {
            ..
        }) => return,
        Err(refusal) => {
            warn(
                TAG,
                format!("the slot record was kept: {}", refusal.message()).as_str(),
            );
            return;
        }
    }
    if let Err(error) = reach_transaction_phase(Phase::ZfsSlotRecordBeforeEnd, None) {
        warn(
            TAG,
            format!("the slot record was kept: the record-end marker failed: {error}").as_str(),
        );
        return;
    }
    let request: HoldCloneSlotRequest<'_> = HoldCloneSlotRequest {
        checkout: context.checkout,
        slot: verified.slot.as_str(),
        store: context.store,
    };
    let held = match hold_clone_slot_under_root_control(&request) {
        Ok(held) => held,
        Err(refusal) => {
            warn(
                TAG,
                format!(
                    "the slot record was kept because the live slot folder is not the one it recorded: {}",
                    refusal.message()
                )
                .as_str(),
            );
            return;
        }
    };
    let observed: CloneFolderIdentity = held.slot_identity;
    match store.remove_slot_record(verified.slot.as_str(), &observed) {
        Ok(()) => {}
        Err(StoreRefusal::NoSlotRecord {
            ..
        }) => {}
        Err(
            refusal @ StoreRefusal::SlotRecordEndedNotSynced {
                ..
            },
        ) => {
            warn(TAG, refusal.message().as_str());
        }
        Err(refusal) => {
            warn(
                TAG,
                format!("the slot record was kept: {}", refusal.message()).as_str(),
            );
        }
    }
}
