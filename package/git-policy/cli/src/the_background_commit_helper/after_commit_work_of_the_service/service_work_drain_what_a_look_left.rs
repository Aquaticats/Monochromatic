//! What:
//!  What one look of the drain left waiting,
//!  how its kinds are ordered,
//!  and the housekeeping it names as still pending.
//! Why:
//!  The drain stays short by keeping these answers in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! noteClaimsLeftWaiting(workDir, claims, lookAgain);
//! ```

use super::service_work_drain_housekeeping_and_upkeep::say_housekeeping_left_for_a_later_round;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::ClaimsOfALook;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    entries_oldest_first,
};
use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::{
    HousekeepingOfOneRound,
    LOOK_AGAIN_AFTER_DEFERRING,
};
use std::path::Path;
use std::time::Duration;

/// The kinds this look takes first because a person or a program waits for them,
/// and the kinds it takes only afterward.
pub(crate) fn kinds_in_waiting_order(kinds: &[WorkKind]) -> (Vec<WorkKind>, Vec<WorkKind>) {
    let mut priority: Vec<WorkKind> = Vec::new();
    let mut other: Vec<WorkKind> = Vec::new();
    for kind in kinds {
        if matches!(
            kind,
            WorkKind::Push | WorkKind::SnapshotAhead | WorkKind::Relink
        ) {
            priority.push(*kind);
        } else {
            other.push(*kind);
        }
    }
    return (priority, other);
}

/// Says what a look left waiting and sets the later look it owes.
pub(crate) fn note_claims_left_waiting(
    work_dir: &Path,
    claims: &ClaimsOfALook,
    look_again: &mut Option<Duration>,
) {
    if !claims.waiting_for_programs.is_empty() {
        log(
            crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::the_look_left_them_waiting(
                claims.waiting_for_programs.as_slice(),
                LOOK_AGAIN_AFTER_DEFERRING,
            )
            .as_str(),
        );
        *look_again = Some(match *look_again {
            Some(sooner) => sooner.min(LOOK_AGAIN_AFTER_DEFERRING),
            None => LOOK_AGAIN_AFTER_DEFERRING,
        });
    }
    crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::landed_sweeps_waiting(
        work_dir,
        claims.waiting_for_sweep.as_slice(),
        look_again,
    );
    if !claims.waiting_for_relink.is_empty() {
        *look_again = Some(match *look_again {
            Some(sooner) => sooner.min(LOOK_AGAIN_AFTER_DEFERRING),
            None => LOOK_AGAIN_AFTER_DEFERRING,
        });
    }
    if let Some(wait) = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claiming_a_batch_of_pending_records::unfinished_add_wait_in_pending(work_dir) {
        *look_again = Some(match *look_again {
            Some(sooner) => sooner.min(wait),
            None => wait,
        });
    }
}

/// Names the housekeeping a spent slice left pending and sets a later look for it.
pub(crate) fn say_housekeeping_still_pending(
    git_dir: &Path,
    work_dir: &Path,
    claim_others: bool,
    other_kinds: &[WorkKind],
    slice: &HousekeepingOfOneRound,
    look_again: &mut Option<Duration>,
) {
    if claim_others || other_kinds.is_empty() {
        return;
    }
    let still_pending: Vec<String> = pending_ids_of(work_dir, other_kinds);
    if still_pending.is_empty() {
        return;
    }
    say_housekeeping_left_for_a_later_round(
        git_dir,
        slice,
        still_pending.as_slice(),
        "still pending",
    );
    *look_again = Some(LOOK_AGAIN_AFTER_DEFERRING);
}

/// The ids of the pending records of `work_dir` whose kind is one of `kinds`.
fn pending_ids_of(
    work_dir: &Path,
    kinds: &[WorkKind],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (id, _queued) in entries_oldest_first(work_dir, PENDING) {
        for kind in kinds {
            if id.starts_with(format!("{}-", kind.name()).as_str()) {
                found.push(id);
                break;
            }
        }
    }
    return found;
}
