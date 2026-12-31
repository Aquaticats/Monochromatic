//! What:
//!  The lane of the work a person waits for:
//! every wake starts a look of its own,
//! so a claim happens at once however long another item of this lane lasts,
//! and a look that answers a later moment waits that out and looks again.
//! Why:
//!  Housekeeping never claims these kinds and this lane claims no housekeeping,
//! so neither a long housekeeping item nor another relink stands between a wake and its claim.
//!  It also holds the busy count and panic shield both slow lanes share,
//! and the drain of one directory's slow kinds,
//! so the two lane files never use each other in a loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for await (const wake of inbox) void spawn(async () => { let left = [wake]; while (left.length) { const wait = await drain(left); if (!wait) break; await sleep(wait) } });
//! ```

use super::service_work_git_handlers::GitHandlers;
use super::service_work_handlers_and_verdicts::WorkHandlers;
use super::service_claim_renewal_running::Renewal;
use super::service_work_drain_pending_claims::drain_pending_awaiting;
use super::service_work_drained_and_replanning::Replanning;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::service_work_common_directory::{
    common_directory_of,
    is_bare_common_directory,
};
use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::LOOK_AGAIN_AFTER_DEFERRING;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_review_credential_that_hides_its_value::service_review_key::ReviewKey;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::a_panic_that_ends_one_item::keep_a_panic_awaiting;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::TheHostOfABatch;
use std::future::Future;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;

/// What:
///  The lane counted busy while this value lives,
///  and its count given back when it ends,
///  a panic included.
/// Why:
///   The lane is what keeps the service from exiting while a claim of it is held,
/// so a count raised by a task that panicked would keep the service alive for ever
/// and leave the slow work it was going to do undone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using busy = TheLaneIsBusy.raising(busy);
/// ```
pub(super) struct TheLaneIsBusy {
    /// The count the lane keeps,
    /// which this value raised by one.
    busy: Arc<AtomicUsize>,
}

impl TheLaneIsBusy {
    /// Count the lane busy from here until this value ends.
    pub(super) fn raising(busy: &Arc<AtomicUsize>) -> TheLaneIsBusy {
        busy.fetch_add(1, Ordering::SeqCst);
        return TheLaneIsBusy {
            busy: Arc::clone(busy),
        };
    }
}

impl Drop for TheLaneIsBusy {
    fn drop(&mut self) {
        self.busy.fetch_sub(1, Ordering::SeqCst);
    }
}

/// What:
///  One look at one directory,
///  with a panic kept as a look that left its work for a later one.
/// Why:
///   A look runs the drain,
///  and a defect in it must not end the lane:
/// the records it held keep their lease and this asks to be looked at again after the pause a look that
///  left housekeeping behind asks for,
/// so the lane serves this repository again and every repository behind it goes on being served.
/// The panic itself is printed by the process's panic hook where it happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = await aLookThatMayPanic(drainSlow(gitDir, handlers, housekeeping));
/// ```
pub(super) async fn a_look_that_may_panic<W: Future<Output = Option<Duration>> + Send>(
    look: W
) -> Option<Duration> {
    return match keep_a_panic_awaiting(look).await {
        Ok(left) => left,
        Err(said) => {
            warn(format!(
                "a look at one repository's slow work stopped unexpectedly, so the records it held keep their lease and it is looked at again after the pause: {said}"
            ).as_str());
            Some(LOOK_AGAIN_AFTER_DEFERRING)
        }
    };
}

/// What:
///  The lane of the work a person waits for:
/// every wake starts a look of its own,
/// so a claim happens at once however long another item of this lane lasts,
/// and a look that answers a later moment waits that out and looks again.
/// Why:
///  Housekeeping never claims these kinds and this lane claims no housekeeping,
/// so neither a long housekeeping item nor another relink stands between a wake and its claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for await (const wake of inbox) void spawn(async () => { let left = [wake]; while (left.length) { const wait = await drain(left); if (!wait) break; await sleep(wait) } });
/// ```
pub(super) async fn run_waited(
    mut inbox: UnboundedReceiver<Wake>,
    handlers: Arc<GitHandlers>,
    busy: Arc<AtomicUsize>,
    housekeeping: Duration,
    lease: Duration,
    host: TheHostOfABatch,
    kinds: &'static [WorkKind],
) {
    loop {
        let Some(first) = inbox.recv().await else {
            return;
        };
        let mut wakes: Vec<Wake> = vec![first];
        while let Ok(queued) = inbox.try_recv() {
            wakes.push(queued);
        }
        for wake in wakes {
            let handlers_for_wake: Arc<GitHandlers> = Arc::clone(&handlers);
            let busy_for_wake: Arc<AtomicUsize> = Arc::clone(&busy);
            let _started: tokio::task::JoinHandle<()> = tokio::spawn(async move {
                let _counted: TheLaneIsBusy = TheLaneIsBusy::raising(&busy_for_wake);
                let (git_dir, review_key): Wake = wake;
                loop {
                    if monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping() {
                        return;
                    }
                    let mut keys: std::collections::HashMap<PathBuf, ReviewKey> =
                        std::collections::HashMap::new();
                    if let Some(key) = review_key.clone() {
                        keys.insert(git_dir.clone(), key);
                    }
                    let round: GitHandlers = handlers_for_wake.for_round(keys);
                    let looked: Option<Duration> =
                        a_look_that_may_panic(drain_the_slow_work_of_kinds_awaiting(
                            git_dir.as_path(),
                            &round,
                            housekeeping,
                            lease,
                            host,
                            kinds,
                        ))
                        .await;
                    let Some(wait): Option<Duration> = looked else {
                        return;
                    };
                    tokio::time::sleep(wait).await;
                }
            });
        }
    }
}

/// What:
///  Run every slow kind that waits for this repository,
/// for the directory itself and for the common directory of a bare repository,
/// as the round runs the pushes,
/// and answer how soon it asks to be looked at again:
/// the pause a look that left housekeeping asked for,
/// or the end of the earliest claim it keeps.
/// Why:
///   The records of a bare repository's worktrees sit in its common directory's work directory,
/// and the round reaches that directory too (`drain_common_records_planned_awaiting`),
/// so the lane must reach it or those records are never run.
/// A directory whose look left housekeeping for a later one names the pause it wants (`housekeeping_of_one_round.rs`),
/// as a claim it keeps names the moment its lease runs out,
/// and the earlier of the two looks is what the lane waits.
///  The CPUs and memory `host` measures size every batch of both looks:
/// the machine read as each batch is sized,
/// or a host a control states rather than depending on what the machine answers (issue 6567).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drainSlow(gitDir, housekeeping, lease, host); if (bareCommon(gitDir)) await drainSlow(common, housekeeping, lease, host)
/// ```
#[cfg(test)]
pub(crate) async fn drain_the_slow_work_awaiting<H: WorkHandlers + Sync + ?Sized>(
    git_dir: &Path,
    handlers: &H,
    housekeeping: Duration,
    lease: Duration,
    host: TheHostOfABatch,
) -> Option<Duration> {
    return drain_the_slow_work_of_kinds_awaiting(
        git_dir,
        handlers,
        housekeeping,
        lease,
        host,
        crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::SLOW_KINDS,
    )
    .await;
}

/// The same look for the kinds one lane claims.
pub(crate) async fn drain_the_slow_work_of_kinds_awaiting<H: WorkHandlers + Sync + ?Sized>(
    git_dir: &Path,
    handlers: &H,
    housekeeping: Duration,
    lease: Duration,
    host: TheHostOfABatch,
    kinds: &'static [WorkKind],
) -> Option<Duration> {
    return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_as_slow_work(async move {
        let own: Option<Duration> =
            drain_the_slow_kinds_awaiting(git_dir, handlers, housekeeping, lease, host, kinds).await;
        let Some(common) = common_directory_of(git_dir) else {
            return own;
        };
        if common == git_dir
            || !is_bare_common_directory(common.as_path())
            || !work_directory(common.as_path()).is_dir()
        {
            return own;
        }
        let shared: Option<Duration> =
            drain_the_slow_kinds_awaiting(common.as_path(), handlers, housekeeping, lease, host, kinds)
                .await;
        return match (own, shared) {
            (Some(one), Some(other)) => Some(one.min(other)),
            (one, other) => one.or(other),
        };
    }).await;
}

/// What:
///  One drain of the slow kinds of one directory,
/// and what it left for a later one.
/// Why:
///   The drain of the pushes plans the pushes that are tried again,
/// and the plan belongs to the loop that owns it;
/// a drain here asks nothing of it,
/// so it is given a plan that keeps nothing and its answer is dropped unread.
/// Every slow kind settles itself and none of them reads the plan
///  (`service_work_drain_pending_claims.rs`).
///  A look starts housekeeping for no longer than the slice it was given,
/// and says when to look again when it left some of it for a later one,
/// or when the earliest claim it keeps runs out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drainPendingAwaiting(gitDir, handlers, CLAIM_LEASE, Renewal.Timed, { first: undefined, changes: [], plans: undefined }, SLOW_KINDS, housekeeping, host)
/// ```
async fn drain_the_slow_kinds_awaiting<H: WorkHandlers + Sync + ?Sized>(
    git_dir: &Path,
    handlers: &H,
    housekeeping: Duration,
    lease: Duration,
    host: TheHostOfABatch,
    kinds: &'static [WorkKind],
) -> Option<Duration> {
    let mut nothing_to_plan: Replanning = Replanning {
        first: None,
        changes: Vec::new(),
        plans: None,
    };
    return drain_pending_awaiting(
        git_dir,
        handlers,
        &ClaimTime::read(),
        lease,
        Renewal::Timed,
        &mut nothing_to_plan,
        kinds,
        housekeeping,
        host,
    )
    .await;
}
