//! What:
//! The outcome and final-count writing of the whole-folder background job.
//! Why:
//! It sits in its own file because `removal_job.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function deleteAndRecord(state: JobState, claims: PendingClaim[]): void
//! export function recordClaim(state: JobState, pending: PendingClaim, result: DeletionResult): void
//! export function finalizeJob(state: JobState): FolderJobResult
//! ```
/// The deletion workers and their results.
use super::deletion_workers::{
    DeletionResult,
    OrderedItem,
    delete_ordered,
};
/// The claim record of one set-aside folder.
use super::removal_job::{
    FolderJobResult,
    JobState,
    PendingClaim,
};
/// The verdict types.
use super::verdicts::{
    FolderCollection,
    FolderOutcome,
    FolderVerdict,
    count_collection,
};
/// The removal types and log lines.
use crate::lean_removal::modes_named;
/// The logging helper.
use crate::lean_run_report::emit;
/// The file system remove call.
use std::fs;

/// What:
/// `pub(super) fn delete_and_record(state, claims)` deletes claimed folders with several workers,
/// in the order they were set aside,
/// and records every outcome.
/// `&[PendingClaim]` is a borrowed view of a list of claims.
/// Why:
/// The old folders and every batch of the free-room rule are deleted the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteAndRecord(state: JobState, claims: PendingClaim[]): void { const results = deleteOrdered(claims.map((p) => ({ path: p.claim.claimed, identity: p.claim.identity })), state.deleter, state.deadline); claims.forEach((p, i) => recordClaim(state, p, results[i])) }
/// ```
pub(super) fn delete_and_record(
    state: &mut JobState,
    claims: &[PendingClaim],
) {
    let mut items: Vec<OrderedItem> = Vec::with_capacity(claims.len());
    for pending in claims {
        items.push(OrderedItem {
            path: pending.claim.claimed.clone(),
            identity: pending.claim.identity,
        });
    }
    let results: Vec<DeletionResult> = delete_ordered(&items, &state.deleter, &state.deadline);
    for (pending, result) in claims.iter().zip(results) {
        record_claim(state, pending, result);
    }
}

/// What:
/// `pub(super) fn record_claim(state, pending, result)` records one claim's outcome and log line.
/// Why:
/// Removal,
/// partial removal,
/// refusal and a deadline stop each get one outcome and one log line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recordClaim(state: JobState, pending: PendingClaim, result: DeletionResult): void { ... }
/// ```
pub(super) fn record_claim(
    state: &mut JobState,
    pending: &PendingClaim,
    result: DeletionResult,
) {
    let claim: &super::removal_guard::ClaimedFolder = &pending.claim;
    let outcome: FolderOutcome = match result {
        DeletionResult::Removed {
            deleted,
        } => {
            state.room.credit(deleted.bytes);
            emit(
                &mut state.log,
                format!(
                    "removed build folder {} (device {} inode {}): {}; proof: {};{}",
                    claim.folder.display(),
                    claim.item_device,
                    claim.item_inode,
                    claim.reason.words(),
                    claim.proof,
                    modes_named(&deleted.modes_added)
                ),
            );
            FolderOutcome {
                folder: claim.folder.clone(),
                verdict: FolderVerdict::Removed {
                    reason: claim.reason,
                    bytes: deleted.bytes,
                },
            }
        }
        DeletionResult::PartlyRemoved {
            deleted,
        } => {
            state.room.credit(deleted.bytes);
            let remaining: String = deleted.remaining.join("; ");
            emit(
                &mut state.log,
                format!(
                    "partly removed build folder {} (device {} inode {}): {}; {} disk bytes are gone and {} part(s) stay{}; each stayed because: {}; proof: {}",
                    claim.folder.display(),
                    claim.item_device,
                    claim.item_inode,
                    claim.reason.words(),
                    deleted.bytes,
                    deleted.remaining.len(),
                    modes_named(&deleted.modes_added),
                    remaining,
                    claim.proof
                ),
            );
            FolderOutcome {
                folder: claim.folder.clone(),
                verdict: FolderVerdict::PartlyRemoved {
                    reason: claim.reason,
                    bytes: deleted.bytes,
                    remaining,
                },
            }
        }
        DeletionResult::Gone => FolderOutcome {
            folder: claim.folder.clone(),
            verdict: FolderVerdict::Skip(String::from("another owner removed the claimed entry")),
        },
        DeletionResult::Refused {
            reason,
        } => FolderOutcome {
            folder: claim.folder.clone(),
            verdict: FolderVerdict::Skip(reason),
        },
        DeletionResult::NotStarted => {
            state.cut = true;
            FolderOutcome {
                folder: claim.folder.clone(),
                verdict: FolderVerdict::LeftInTrash {
                    reason: claim.reason,
                    why: String::from(
                        "the run's deadline passed before its removal started; the claim stays in the trash for the next run",
                    ),
                },
            }
        }
    };
    state.outcomes[pending.slot] = Some(outcome);
}

/// What:
/// `pub(super) fn finalize_job(state) -> FolderJobResult` computes every final count and removes the empty trash.
/// Why:
/// The report and the next run must see what was removed,
/// what was set aside and left,
/// and what was kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function finalizeJob(state: JobState): FolderJobResult { ... }
/// ```
pub(super) fn finalize_job(mut state: JobState) -> FolderJobResult {
    let outcomes: Vec<FolderOutcome> = state
        .outcomes
        .into_iter()
        .map(|slot| {
            return slot.expect("every surveyed folder has an outcome before finalizing");
        })
        .collect();
    let mut collection: FolderCollection = state.collection;
    collection.free_after = state.room.effective_free();
    collection.counted_removed_bytes = state.room.credited();
    collection.cut = collection.cut || state.cut;
    collection.outcomes = outcomes;
    count_collection(&mut collection);
    let _ = fs::remove_dir(&state.trash);
    return FolderJobResult {
        collection,
        log: state.log,
    };
}
