//! What:
//!  The service's drain of the snapshots it makes ahead of the next add,
//! as one step of a round.
//! Why:
//!  A snapshot the wrapper makes ahead is the one kind of work there that a person's command is waiting for,
//! and `BTRFS_IOC_SNAP_CREATE_V2` waits for a btrfs transaction commit of the whole filesystem,
//! so it runs before the upkeep and every kind that frees space,
//! on a thread of the process's blocking pool,
//! and it settles the words for its own kind.
//! A retryable answer settles nothing:
//! the record keeps its claim,
//! and the claim's lease running out is what queues it again with one more try,
//! so a volume that was busy or full is asked again rather than dropped.
//! The step sits in a file of its own so the drain of the round stays readable and short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const back = await drainASnapshotAhead(held, workDir, itemsTaken, handlers);
//! ```

use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::HeldClaims;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::is_acceptable;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::still_held_awaiting;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
};
use std::path::Path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  Run the snapshots ahead a round claimed,
/// each awaited on the runtime,
/// and settle what each one came to.
/// Why:
///   The claims go back to the set they came from,
/// so nothing here locks it,
/// and a claim that another instance took over is left to that instance.
/// A record this service may not act on is one the round already refused,
/// so every item here is acceptable.
/// A retryable answer settles nothing,
/// because the condition it named can pass:
/// the claim keeps its lease,
/// and the lease running out is what queues the record again with one more try.
/// `None` is a round that cannot hand its claims back,
/// which ends the drain where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function drainASnapshotAhead(held, workDir, claimed, handlers) { const mine = await stillHeld(held, workDir, claimed); for (const item of mine) { const verdict = await handlers.snapshotAheadAwaiting(item.item); held = await settleWithTheWords(held, workDir, item, verdict, 'snapshot ahead'); } return held; }
/// ```
pub(crate) async fn drain_a_snapshot_ahead<H: WorkHandlers + Sync + ?Sized>(
    held: HeldClaims,
    work_dir: &Path,
    claimed: Vec<Claimed>,
    handlers: &H,
) -> Option<HeldClaims> {
    let (mut back, mine): (HeldClaims, Vec<Claimed>) =
        match still_held_awaiting(held, work_dir, claimed).await {
            Some((back, mine)) => (back, mine),
            None => return None,
        };
    for item in mine {
        if !is_acceptable(&item.item, item.item.git_dir.as_path()) {
            back = settle(back, work_dir, item, FAILED, None).await?;
            continue;
        }
        let verdict: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict =
            handlers.snapshot_ahead_awaiting(&item.item).await;
        let mut failure_reason: Option<String> = None;
        let settle_as: Option<&'static str> = match &verdict {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict::Done
            | crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict::DoneWithNote(_)
            | crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict::Skipped(_) => Some(DONE),
            // Only a push answers this, and the upkeep of this kind settles nothing a push said; a record of a snapshot ahead
            //  that landed is the state it asks for.
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict::Delivered {
                ..
            } => Some(DONE),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict::Failed(reason) => {
                warn(format!(
                    "the snapshot ahead of {} could not be made: {reason}",
                    item.item.repository.display()
                ).as_str());
                failure_reason = Some(format!(
                    "the snapshot ahead of {} could not be made: {reason}",
                    item.item.repository.display()
                ));
                Some(FAILED)
            }
            // Only a push answers this, and nothing of this kind's work is a push, so its words are said and the record is
            //  settled as a failed one rather than left to a lease that would ask again for the same reason.
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict::NoRemoteAtTheAddress {
                address,
                said,
            } => {
                warn(format!(
                    "the snapshot ahead of {} could not be made: a push of it went to `{address}`, which holds no repository: {said}",
                    item.item.repository.display()
                ).as_str());
                failure_reason = Some(format!(
                    "the snapshot ahead of {} could not be made: a push of it went to `{address}`, which holds no repository: {said}",
                    item.item.repository.display()
                ));
                Some(FAILED)
            }
            // The copy could not be made for a reason that can pass, so nothing is settled: the claim keeps its lease,
            //  and the lease running out queues the record again with one more try.
            // Nothing of this kind removes a worktree, so no snapshot answers this; were one to, the claim keeps its lease.
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict::LeftForAServiceThatSees(_) => None,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict::Retry(reason) => {
                warn(format!(
                    "the snapshot ahead of {} could not be made yet: {reason}; this is tried again when its claim runs out",
                    item.item.repository.display()
                ).as_str());
                None
            }
        };
        if let Some(state) = settle_as {
            back = settle(back, work_dir, item, state, failure_reason.as_deref()).await?;
        }
    }
    return Some(back);
}

/// What:
///  Move one settled claim to its state directory,
/// and answer the set it left.
/// Why:
///   Every step of the drain settles a claim the same way,
/// so the words for a state are in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settle = (held, workDir, item, state) => settleAll(held, workDir, [item], state);
/// ```
async fn settle(
    held: HeldClaims,
    work_dir: &Path,
    item: Claimed,
    state: &'static str,
    last_failure: Option<&str>,
) -> Option<HeldClaims> {
    return crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::settle_all_awaiting_with_last_failure(
        held,
        work_dir,
        vec![item],
        state,
        last_failure,
    )
    .await;
}
