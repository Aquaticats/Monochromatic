//! What:
//!  Drains the pending items of one work directory as a task of the runtime:
//! claims them under a lease,
//!  settles the unacceptable ones,
//! groups the pushes by branch,
//! and runs each kind with its awaited handler,
//!  every storage step in a job of the blocking pool.
//!  A look first takes back the claims whose holder stopped renewing them,
//! and it answers when to look at this directory again:
//!  the earliest of the housekeeping it left for a later look and the end of the earliest claim still held here,
//! so a lane that keeps a claim
//!  (a retryable answer,
//! or a settling step that could not run) is left with a wake for it.
//! Inside one kind the items of different worktrees run beside each other and one worktree's items keep their turn
//! (`service_work_items_side_by_side.rs`),
//! and the pushes of different branches of the repository run beside each other.
//!  Each item is settled,
//!  and its notice written,
//!  as that item's work ends,
//! and an item whose handler stopped unexpectedly fails alone (`a_panic_that_ends_one_item.rs`),
//!  so a finished push does not wait for a sibling that a silent server holds.
//! Why:
//!  It is the largest step of the service's work and has a file of its own,
//! so the drains that call it stay short.
//! The round of the service's work is tasks of the runtime (`service_round.rs`),
//! and a task cannot start a Git child through a synchronous face:
//! the faces that enter the runtime refuse a call from inside it
//! (`lazy_runtime::run_on_runtime`),
//! so each kind is asked through its awaited face and each step that reads or renames a file is awaited on the pool
//! (`service_work_storage_awaited.rs`),
//! which keeps a worker free while storage or Git waits.
//! The claims are settled by the same task that took them:
//! the set has one owner at a time and travels into each storage job and back,
//! so nothing locks it,
//! and a job the system refuses a thread for ends the round rather than the set.
//! The renewal is stopped by a wait of the runtime,
//! so nothing this file starts is left running behind it.
//!  A round also starts housekeeping for no longer than the caller's bound,
//! and leaves the rest of it to a later round
//!  (`housekeeping_of_one_round.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await drainPending(gitDir, handlers, now, lease, renewal, retrying)
//! ```

use super::service_work_drain_claims_by_kind::{
    ClaimsByKind,
    claims_by_kind,
};
use super::service_work_drain_housekeeping_and_upkeep::{
    leave_housekeeping_for_a_later_round,
    say_housekeeping_left_for_a_later_round,
    upkeep_the_held_items_awaiting,
};
use super::service_work_drain_housekeeping_may_start::may_start_now;
use super::service_work_drain_look_again::look_again_awaiting;
use super::service_work_drain_pushes_of_each_branch::push_the_branches_awaiting;
use super::service_work_drain_waves_of_one_kind::{
    ask_prewarm,
    ask_relink,
    ask_review,
    ask_trash,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::TheHostOfABatch;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::{
    HousekeepingOfOneRound,
    LOOK_AGAIN_AFTER_DEFERRING,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::{
    HeldClaims,
    held_claims,
    renewal_interval,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal_running::{
    ClaimRenewal,
    Renewal,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_deletes_subvolumes::delete_subvolumes_and_run_sweeps_awaiting;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Replanning;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_items_side_by_side::{
    HOUSEKEEPING_ITEMS_CEILING,
    housekeeping_items_side_by_side,
    run_and_settle_side_by_side,
    run_and_settle_what_the_round_may_start,
    slow_items_side_by_side,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_awaited::requeue_expired_awaiting;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_removals_that_wait::hand_back_the_unjudged;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::{
    acceptable_awaiting,
    claim_batch_awaiting,
    settle_all_awaiting,
    still_held_awaiting,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::ClaimsOfALook;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    FAILED,
    PENDING,
    entries_oldest_first,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error;

/// What:
///  Claims and runs every pending item of one work directory of the kinds `kinds` names,
/// until none is left;
/// the claims held are renewed every third of `lease`,
/// so that none of them looks abandoned to another instance while it waits or runs.
/// Why:
///   See the module description.
/// The kinds are the caller's:
/// the round that holds the service claims `PUSH_KINDS` alone,
/// so a step that can take minutes never holds a person's push,
/// the slow lane claims `SLOW_KINDS`
///  (`the_background_commit_helper/after_commit_work_of_the_service/service_work_slow_lane.rs`),
/// and a drain outside the service claims every kind (`SERVICE_KINDS`),
///  because nothing else would run them there.
/// A directory that cannot be listed ends the round where it is,
/// as before,
/// and the records it holds keep their lease.
///  A round starts housekeeping only while `housekeeping` has room,
/// asked as each housekeeping item starts rather than once for a batch of them,
///  sizes every batch it runs by the CPUs and memory of `host`,
/// and answers how soon to look at this directory again:
/// the earliest of what it left for a later look and the end of the earliest claim still held in this directory,
///  so a claim it keeps is looked at again when its lease runs out even though no other wake names this directory.
/// An item that has started is never interrupted:
/// the answer says what a round may start,
///  not how long one step of it may last
/// (`housekeeping_of_one_round.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drainPendingAwaiting(gitDir, handlers, now, lease, renewal, replanning, kinds, housekeeping, host) // Duration | undefined
/// ```
pub(crate) async fn drain_pending_awaiting<H: WorkHandlers + Sync + ?Sized>(
    git_dir: &Path,
    handlers: &H,
    now: &ClaimTime,
    lease: Duration,
    renewal: Renewal<'_>,
    replanning: &mut Replanning,
    kinds: &'static [WorkKind],
    housekeeping: Duration,
    host: TheHostOfABatch,
) -> Option<Duration> {
    let work_dir: PathBuf = work_directory(git_dir);
    // What this look's caller must look at this directory again for, gathered as the look goes.
    let mut look_again: Option<Duration> = None;
    // A claim whose holder stopped renewing it is taken back before this look claims anything, so a look taken at the end of a
    //  claim finds the record `pending` and runs it again: the lease is what a retry waits for, and a look that did not take
    //  the claim back would find nothing to do and answer the same wait for ever.
    if !requeue_expired_awaiting(work_dir.as_path(), git_dir, now, lease).await {
        // The step that takes expired claims back got no place, so nothing here was claimed either, and no record of this
        //  directory names a moment to come back for: the round names the pause itself, as it does for a claim step that
        //  got none, or the taking back waits for a wake nothing sends.
        look_again = Some(LOOK_AGAIN_AFTER_DEFERRING);
    }
    let (mut held, renewer) = held_claims(work_dir.as_path());
    // The housekeeping this round may still start, and what it left for a later round.
    let slice: HousekeepingOfOneRound = HousekeepingOfOneRound::starting_now(housekeeping);
    let mut housekeeping_has_started: bool = false;
    let mut left_for_a_later_round: Vec<Claimed> = Vec::new();
    // What: the repositories whose upkeep already ran in this round.
    // Why:  every maintenance item of one repository is settled by that one run,
    // so a later wave of the same round does not run the upkeep again.
    // In TS: `const upkeptRepositories: string[] = [];`
    let mut upkept_repositories: Vec<PathBuf> = Vec::new();
    // What: the kinds this look takes first because a person or a program waits for them,
    // and the kinds it takes only afterward.
    // Why:  a relink, a snapshot ahead and a push must not wait behind housekeeping.
    // In TS: `const priorityKinds = kinds.filter(isWaited); const otherKinds = kinds.filter((k) => !isWaited(k));`
    let mut priority_kinds: Vec<WorkKind> = Vec::new();
    let mut other_kinds: Vec<WorkKind> = Vec::new();
    for kind in kinds {
        if matches!(
            kind,
            WorkKind::Push | WorkKind::SnapshotAhead | WorkKind::Relink
        ) {
            priority_kinds.push(*kind);
        } else {
            other_kinds.push(*kind);
        }
    }
    let renewing: ClaimRenewal = match renewal {
        Renewal::Timed => ClaimRenewal::start(renewer, renewal_interval(lease)),
        Renewal::Driven(driver) => ClaimRenewal::driven(renewer, driver),
    };
    // A round that cannot hand its claims back is over: the set went with a job the system refused a thread for, so nothing here
    //  can settle what it claimed, and every record keeps its lease for the next round.
    'round: loop {
        // One listing of `pending` for the whole round: each claim of it carries the reading of the moment it is taken, not of
        //  the start of the round, which a long round makes most of a lease old.
        // What: whether this look may claim housekeeping now: not once its slice is spent.
        // Why:  claiming items it will not start would hold them from another service for nothing.
        // In TS: `const claimOthers = !(housekeepingHasStarted && slice.spent());`
        let claim_others: bool = !(housekeeping_has_started && slice.spent());
        let others_to_claim: &[WorkKind] = if claim_others {
            other_kinds.as_slice()
        } else {
            &[]
        };
        let claims: ClaimsOfALook = match claim_batch_awaiting(
            work_dir.as_path(),
            priority_kinds.as_slice(),
            others_to_claim,
            HOUSEKEEPING_ITEMS_CEILING,
        )
        .await
        {
            Ok(taken) => taken,
            Err(reason) => {
                error(format!("{reason}").as_str());
                // Nothing was claimed, so no claim's lease runs out and no record of this directory names a moment to
                //  come back for: the round names the pause itself, or the pushes waiting here wait for a wake nothing
                //  sends, which is a wait with no bound.
                look_again = Some(LOOK_AGAIN_AFTER_DEFERRING);
                let _handed = hand_back_the_unjudged(held, work_dir.as_path()).await;
                break;
            }
        };
        // What: A push record this look left waits for the programs of the command that asked for it, which still lives.
        // Why:  Those programs reach this service's memory only with a wake that command owes it, so the record is not
        //  claimed while that command lives (`push_record_waiting_for_its_programs.rs`); the look it was left by owes the
        //  moment when the command may be gone, which is the same pause every other later look takes.
        if !claims.waiting_for_programs.is_empty() {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(
                crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::the_look_left_them_waiting(
                    claims.waiting_for_programs.as_slice(),
                    LOOK_AGAIN_AFTER_DEFERRING,
                )
                .as_str(),
            );
            look_again = Some(match look_again {
                Some(sooner) => sooner.min(LOOK_AGAIN_AFTER_DEFERRING),
                None => LOOK_AGAIN_AFTER_DEFERRING,
            });
        }
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::landed_sweeps_waiting(work_dir.as_path(), claims.waiting_for_sweep.as_slice(), &mut look_again);
        let claimed: Vec<Claimed> = claims.claimed;
        for item in &claimed {
            held.hold(item);
        }
        if claimed.is_empty() {
            // Nothing is left to take, so what this round set aside as not this service's goes back to the queue now,
            // and the round asks for no later look on its account.
            let _handed = hand_back_the_unjudged(held, work_dir.as_path()).await;
            // What: the housekeeping still waiting in `pending` whose slice is spent.
            // Why:  the drain names them once and asks to be looked at again, leaving them untouched in `pending`.
            // In TS: `if (!claimOthers && otherKinds.length) { ... }`
            if !claim_others && !other_kinds.is_empty() {
                let still_pending: Vec<String> =
                    pending_ids_of(work_dir.as_path(), other_kinds.as_slice());
                if !still_pending.is_empty() {
                    say_housekeeping_left_for_a_later_round(
                        git_dir,
                        &slice,
                        still_pending.as_slice(),
                        "still pending",
                    );
                    look_again = Some(LOOK_AGAIN_AFTER_DEFERRING);
                }
            }
            break;
        }
        // Claims that are no longer acceptable are failed; the others are sorted by kind, in the order they were claimed.
        let (acceptable, refused): (Vec<Claimed>, Vec<Claimed>) =
            acceptable_awaiting(git_dir, claimed).await;
        match settle_all_awaiting(held, work_dir.as_path(), refused, FAILED).await {
            Some(back) => held = back,
            None => break 'round,
        }
        let ClaimsByKind {
            pushes,
            trashes,
            prewarms,
            relinks,
            deletions,
            sweeps,
            reviews,
            ahead,
            upkeep,
        } = claims_by_kind(acceptable);
        // The pushes of this round's branches run beside each other, and each branch is settled, and its notice written,
        //  as its own push ends (`service_work_drain_pushes_of_each_branch.rs`).
        let pushed: Option<HeldClaims> = push_the_branches_awaiting(
            held,
            work_dir.as_path(),
            git_dir,
            handlers,
            pushes,
            host,
            replanning,
        )
        .await;
        match pushed {
            Some(back) => held = back,
            None => break 'round,
        }
        // A snapshot ahead is the one kind of work a person's own command waits for, so it runs before the upkeep
        //  and before every kind that frees space.
        match crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drains_a_snapshot_ahead::drain_a_snapshot_ahead(
            held,
            work_dir.as_path(),
            ahead,
            handlers,
        )
        .await
        {
            Some(back) => held = back,
            None => break 'round,
        }
        // The housekeeping this round runs, and the items it leaves for a later round, are one step of their own
        //  (`service_work_drain_housekeeping_and_upkeep.rs`).
        match upkeep_the_held_items_awaiting(
            held,
            work_dir.as_path(),
            handlers,
            upkeep,
            &slice,
            &mut housekeeping_has_started,
            &mut left_for_a_later_round,
            &mut upkept_repositories,
        )
        .await
        {
            Some(back) => held = back,
            None => break 'round,
        }
        // A new worktree's copied package state is relinked before anything else it asked for: it is the work the add
        //  stopped doing, and the person's next command in the worktree depends on it.
        let relinked: Vec<Claimed> =
            match still_held_awaiting(held, work_dir.as_path(), relinks).await {
                Some((back, mine)) => {
                    held = back;
                    mine
                }
                None => break 'round,
            };
        let relinks_wide: usize = slow_items_side_by_side(relinked.len(), host);
        match run_and_settle_side_by_side(
            held,
            work_dir.as_path(),
            handlers,
            relinked,
            relinks_wide,
            "relink",
            ask_relink,
        )
        .await
        {
            Some(back) => held = back,
            None => break 'round,
        }
        // A new worktree's Cargo build directory is filled before the left-out files are emptied: the filling is the work
        //  the add stopped doing, and the sooner it lands the more likely the first build in the worktree finds it.
        // The step runs in the waves the round may start, asking its bound as each item of a wave starts, and the items it
        //  may not start are the housekeeping a later round is named.
        let prewarmed: Vec<Claimed> =
            match still_held_awaiting(held, work_dir.as_path(), prewarms).await {
                Some((back, mine)) => {
                    held = back;
                    mine
                }
                None => break 'round,
            };
        let prewarms_wide: usize = housekeeping_items_side_by_side(prewarmed.len(), host);
        let mut may_start_prewarm_now = may_start_now(&slice, &mut housekeeping_has_started);
        match run_and_settle_what_the_round_may_start(
            held,
            work_dir.as_path(),
            handlers,
            prewarmed,
            prewarms_wide,
            "prewarm",
            ask_prewarm,
            &mut may_start_prewarm_now,
            &mut left_for_a_later_round,
        )
        .await
        {
            Some(back) => held = back,
            None => break 'round,
        }
        // The review of a commit runs before the steps that free space: it is bounded by its own ceiling (`REVIEW_CEILING`), it
        //  decides nothing about any push, and on 2026-11-11 two reviews stayed claimed for a quarter of an hour while the round
        //  emptied the trashes of removed worktrees ahead of them, one of which can run for many minutes
        //  (`doc/planning/git-policy-cli-push-jams-2026-11-10.md`).
        let reviewed: Vec<Claimed> =
            match still_held_awaiting(held, work_dir.as_path(), reviews).await {
                Some((back, mine)) => {
                    held = back;
                    mine
                }
                None => break 'round,
            };
        let reviews_wide: usize = slow_items_side_by_side(reviewed.len(), host);
        match run_and_settle_side_by_side(
            held,
            work_dir.as_path(),
            handlers,
            reviewed,
            reviews_wide,
            "review",
            ask_review,
        )
        .await
        {
            Some(back) => held = back,
            None => break 'round,
        }
        // A removed worktree's subvolume is deleted before the left-out files are emptied: it is one kernel call on a directory
        //  nothing else names, and it frees everything the worktree held.
        // The whole deletion step of this round is one call, so a round with no housekeeping left defers the step itself rather
        //  than start it and leave its records claimed. A step with nothing in it neither starts nor spends the round's first
        //  start: it is the items that are housekeeping and not the kinds.
        held = match delete_subvolumes_and_run_sweeps_awaiting(
            held,
            work_dir.as_path(),
            deletions,
            sweeps,
            handlers,
            &slice,
            &mut housekeeping_has_started,
            &mut left_for_a_later_round,
        )
        .await
        {
            Some(back) => back,
            None => break 'round,
        };
        // The left-out files of a snapshot-made worktree are emptied last, in the waves the round may start, asking its
        //  bound as each item of a wave starts: freeing them is a local job nothing waits for, and a trash of a removed
        //  worktree can take minutes (`worktree_trash_dispose.rs`). The items the round may not start are the housekeeping
        //  a later round is named.
        let trashed: Vec<Claimed> =
            match still_held_awaiting(held, work_dir.as_path(), trashes).await {
                Some((back, mine)) => {
                    held = back;
                    mine
                }
                None => break 'round,
            };
        let trashes_wide: usize = housekeeping_items_side_by_side(trashed.len(), host);
        let mut may_start_trash_now = may_start_now(&slice, &mut housekeeping_has_started);
        match run_and_settle_what_the_round_may_start(
            held,
            work_dir.as_path(),
            handlers,
            trashed,
            trashes_wide,
            "trash",
            ask_trash,
            &mut may_start_trash_now,
            &mut left_for_a_later_round,
        )
        .await
        {
            Some(back) => held = back,
            None => break 'round,
        }
        // The housekeeping this round did not start goes back to `pending` for a later round, named here once, so a person
        //  reading the journal sees where their trash went and the service says when it looks again.
        if !left_for_a_later_round.is_empty() {
            leave_housekeeping_for_a_later_round(
                held,
                git_dir,
                work_dir.as_path(),
                &mut left_for_a_later_round,
                &slice,
            )
            .await;
            look_again = Some(LOOK_AGAIN_AFTER_DEFERRING);
            break 'round;
        }
    }
    // The renewal is stopped and waited for here, so a drain that returns leaves no task renaming a claim behind it.
    renewing.stop_awaiting().await;
    // When this look's caller must look at this directory again (`service_work_drain_look_again.rs`).
    return look_again_awaiting(work_dir.as_path(), lease, look_again).await;
}

/// What:
///  The ids of the pending records of `work_dir` whose kind is one of `kinds`.
/// Why:
///  The drain names housekeeping still waiting in `pending` without claiming it,
/// so a slice spent leaves it for another service and a later look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pendingIdsOf = (workDir, kinds) => entriesOldestFirst(workDir, 'pending').filter(([id]) => kinds.some((k) => id.startsWith(`${k.name()}-`))).map(([id]) => id)
/// ```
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
