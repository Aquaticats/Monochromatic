//! What:
//!  The drain step that frees space after the work a person waits for:
//!  subvolume deletes,
//!  landed sweeps,
//!  and the trashes a round may start.
//! Why:
//!  It is one step of the round and keeps the main drain short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! held = await freeSpaceAwaiting(held, workDir, handlers, deletions, sweeps, trashes, host, slice, housekeepingStarted, left);
//! ```

use super::service_work_drain_deletes_subvolumes::delete_subvolumes_and_run_sweeps_awaiting;
use super::service_work_drain_housekeeping_may_start::may_start_now;
use super::service_work_drain_waves_of_one_kind::ask_trash;
use super::service_work_handlers_and_verdicts::WorkHandlers;
use super::service_work_items_side_by_side::{
    housekeeping_items_side_by_side,
    run_and_settle_what_the_round_may_start,
};
use super::service_work_storage_claims_awaited::still_held_awaiting;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::HeldClaims;
use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HousekeepingOfOneRound;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::TheHostOfABatch;
use std::path::Path;

/// Frees space for the round:
/// subvolume deletes,
/// landed sweeps,
/// then trashes.
pub(crate) async fn free_space_awaiting<H: WorkHandlers + Sync + ?Sized>(
    mut held: HeldClaims,
    work_dir: &Path,
    handlers: &H,
    deletions: Vec<Claimed>,
    sweeps: Vec<Claimed>,
    trashes: Vec<Claimed>,
    host: TheHostOfABatch,
    slice: &HousekeepingOfOneRound,
    housekeeping_has_started: &mut bool,
    left_for_a_later_round: &mut Vec<Claimed>,
) -> Option<HeldClaims> {
    held = match delete_subvolumes_and_run_sweeps_awaiting(
        held,
        work_dir,
        deletions,
        sweeps,
        handlers,
        slice,
        housekeeping_has_started,
        left_for_a_later_round,
    )
    .await
    {
        Some(back) => back,
        None => return None,
    };
    let trashed: Vec<Claimed> = match still_held_awaiting(held, work_dir, trashes).await {
        Some((back, mine)) => {
            held = back;
            mine
        }
        None => return None,
    };
    let trashes_wide: usize = housekeeping_items_side_by_side(trashed.len(), host);
    let mut may_start_trash_now = may_start_now(
        slice,
        housekeeping_has_started,
        work_dir,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Trash,
    );
    match run_and_settle_what_the_round_may_start(
        held,
        work_dir,
        handlers,
        trashed,
        trashes_wide,
        "trash",
        ask_trash,
        &mut may_start_trash_now,
        left_for_a_later_round,
    )
    .await
    {
        Some(back) => held = back,
        None => return None,
    }
    return Some(held);
}
