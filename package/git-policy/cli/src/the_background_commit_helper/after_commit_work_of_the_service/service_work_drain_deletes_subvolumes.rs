//! What:
//!  The drain's step that deletes the subvolumes a removal renamed out of the person's way:
//! every item of that kind still held runs its handler,
//! and the verdict it answers is settled with the words the person reads.
//! Why:
//!  A removal records the path and returns,
//! so the one kernel call that frees the worktree happens here,
//! with no person waiting for it (`worktree_remove_hand_over.rs`).
//! The step sits in a file of its own
//!  because the drain that calls it is one kind of work away from its own line budget
//! (`service_work_drain_pending_claims.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await deleteSubvolumesAwaiting(held, workDir, deletions, handlers)
//! ```

use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::HeldClaims;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_housekeeping_and_upkeep::{
    may_start_housekeeping_item,
    remember_housekeeping_run,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_landed_sweeps::run_landed_sweeps_awaiting;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_settling_with_words::settle_with_the_words;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::still_held_awaiting;
use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HousekeepingOfOneRound;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
use std::path::{
    Path,
    PathBuf,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::worktree_turn::hold_the_worktrees_turn;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;

/// What:
///  Run the round's subvolume deletions and landed sweeps when the housekeeping slice allows,
///  or leave both lists for a later round.
/// Why:
///   Both are housekeeping the slow lane starts in one slice;
///  a sweep may hand a removal record to the same drain,
///  and no person waits for either.
pub(crate) async fn delete_subvolumes_and_run_sweeps_awaiting<H: WorkHandlers + Sync + ?Sized>(
    held_claims: HeldClaims,
    work_dir: &Path,
    mut deletions: Vec<Claimed>,
    mut sweeps: Vec<Claimed>,
    handlers: &H,
    slice: &HousekeepingOfOneRound,
    housekeeping_has_started: &mut bool,
    left_for_a_later_round: &mut Vec<Claimed>,
) -> Option<HeldClaims> {
    if deletions.is_empty() && sweeps.is_empty() {
        return Some(held_claims);
    }
    let mut held: HeldClaims = held_claims;
    if !deletions.is_empty() {
        if may_start_housekeeping_item(
            slice,
            housekeeping_has_started,
            work_dir,
            WorkKind::SubvolumeDelete,
        ) {
            held = delete_subvolumes_awaiting(held, work_dir, deletions, handlers).await?;
        } else {
            left_for_a_later_round.append(&mut deletions);
        }
    }
    if !sweeps.is_empty() {
        if may_start_housekeeping_item(
            slice,
            housekeeping_has_started,
            work_dir,
            WorkKind::LandedSweep,
        ) {
            held = run_landed_sweeps_awaiting(held, work_dir, sweeps, handlers).await?;
        } else {
            left_for_a_later_round.append(&mut sweeps);
        }
    }
    return Some(held);
}

/// What:
///  Run every still-held deletion through the handler and settle it with its verdict.
/// Why:
///   A claim another instance took over is not this round's work:
/// it is left out and the set is handed back,
/// so the caller settles what is left and carries the set on.
/// `None` means the set went with a job the system refused a thread for,
/// which ends the round rather than the set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function deleteSubvolumesAwaiting(held, workDir, deletions, handlers): Promise<HeldClaims | null>
/// ```
pub(crate) async fn delete_subvolumes_awaiting<H: WorkHandlers + Sync + ?Sized>(
    mut held: HeldClaims,
    work_dir: &Path,
    deletions: Vec<Claimed>,
    handlers: &H,
) -> Option<HeldClaims> {
    let deleted: Vec<Claimed> = match still_held_awaiting(held, work_dir, deletions).await {
        Some((back, mine)) => {
            held = back;
            mine
        }
        None => return None,
    };
    for item in deleted {
        let key: PathBuf = if item.item.branch_ref == WORKTREE_REMOVAL_REFERENCE {
            PathBuf::from(item.item.parent.as_str())
        } else {
            item.item.repository.clone()
        };
        let _turn = hold_the_worktrees_turn(key.as_path()).await;
        let ran: std::time::Instant = std::time::Instant::now();
        let verdict: Verdict = handlers.subvolume_delete_awaiting(&item.item).await;
        remember_housekeeping_run(work_dir, WorkKind::SubvolumeDelete, ran.elapsed());
        match settle_with_the_words(held, work_dir, item, verdict, "subvolume delete").await {
            Some(back) => held = back,
            None => return None,
        }
    }
    return Some(held);
}
