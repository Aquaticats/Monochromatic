//! What:
//!  The service's work that can take minutes:
//! a lane of its own,
//! one repository at a time,
//! and inside one work directory one item per worktree at a time and different worktrees' items side by side,
//!  beside the round that serves the person's pushes.
//! Why:
//!  A round holds the after-commit work until it ends,
//! and a landing's push is claimed by the round that its wake starts,
//! so every step a round runs stands between a landing and its push.
//! On `2026-11-10` that was measured:
//! the round of the main checkout emptied trashes of removed worktrees for 18 minutes
//!  (`18:16:11` to `18:34:47`) while seven landings of `refs/heads/main` waited,
//! and the day holds four more such intervals,
//! the longest 4 946 s
//! (`doc/planning/git-policy-cli-push-jams-2026-11-10.md`).
//! The owner's rules this serves are "nothing should ever wait forever or indefinitely" and "Do not disturb,
//! delay or slow other agents":
//! a step that can take minutes is waited for by nobody,
//! so it runs here and the round is left with the pushes
//!  (`PUSH_KINDS` and `SLOW_KINDS` in `service_work_handlers_replanning_and_acceptance.rs`).
//! One lane per service,
//! so one repository's records are drained by one task and a worktree's items are never taken twice;
//! inside that drain the items of different worktrees run beside each other
//! (`service_work_items_side_by_side.rs`),
//! and one worktree's trashes keep their turn
//! (`worktree_trash_dispose.rs`).
//! The claims are the drain's own:
//! the lane claims `SLOW_KINDS` and the round claims `PUSH_KINDS`,
//! so the two never take each other's records and no lock is needed.
//! A claim the lane keeps (a retryable answer,
//! or a settling step that could not run) is looked at again by the lane at the moment its lease runs out,
//! so the retry the answer promised needs no other request and no periodic poll;
//! a wake that arrives before that moment ends the wait at once,
//!  because no claim covers a record written and announced
//! while the lane waits.
//!  A look that panicked is kept as a look that left its work for a later one,
//! so one repository's defect ends that look and not the lane,
//!  and the count that keeps the service up is given back even then.
//! What a person waits for is kept free of the lane's queue as well:
//! every storage step of these kinds asks through the gate that leaves one blocking place to the round
//! (`run_a_slow_job_within_the_budget` in `blocking_jobs_within_the_budget.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lane = SlowLane.start(handlers, busy); lane.ask(wake); // for await (const wake of inbox) await drainSlow(wake.gitDir)
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::TheHostOfABatch;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::{
    HOUSEKEEPING_OF_ONE_ROUND,
    LOOK_AGAIN_AFTER_DEFERRING,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::{
    OTHER_SLOW_KINDS,
    PREWARM_KINDS,
    RELINK_KINDS,
    Wake,
};
use super::service_work_slow_lane_waited::{
    TheLaneIsBusy,
    a_look_that_may_panic,
    drain_the_slow_work_of_kinds_awaiting,
    run_waited,
};
#[cfg(test)]
pub(crate) use super::service_work_slow_lane_waited::drain_the_slow_work_awaiting;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_review_credential_that_hides_its_value::service_review_key::ReviewKey;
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
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
    unbounded_channel,
};

/// What:
///  The way the after-commit loop asks the lane to work on a repository.
/// Why:
///   The lane is a task of the process's runtime,
/// so what reaches it is a message and never a call:
/// the loop sends the wake it was given,
/// with the review credential it carried,
///  and goes on to run the round that serves the pushes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SlowLane { ask(wake: Wake): void }
/// ```
pub struct SlowLane {
    /// Where the lane takes its slow work;
    /// dropped with the lane,
    /// which ends the task.
    inbox: UnboundedSender<Wake>,
    /// Where the lane takes its prewarm work,
    /// in a task of its own so a filling starts without waiting behind it.
    prewarm_inbox: UnboundedSender<Wake>,
    /// Where the lane takes the relink work a person waits for,
    /// in tasks of its own so no housekeeping item and no other relink stands in front of a claim.
    relink_inbox: UnboundedSender<Wake>,
}

impl SlowLane {
    /// What:
    ///  Start the lane on the runtime this call is made from,
    /// with a copy of `handlers` that holds no credential of its own.
    /// Why:
    ///   The lane outlives every round,
    /// so it may not borrow the handlers of one:
    /// a copy is made here and a copy per request carries the credential of that request's wake,
    /// which the lane drops when the request is over.
    /// The lane counts itself busy for as long as it works,
    /// so the service does not exit idle while a claim of it is held.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lane = SlowLane.start(handlers, busy); // tokio.spawn(run(lane, handlers.copy(), busy))
    /// ```
    pub fn start(
        handlers: &GitHandlers,
        busy: Arc<AtomicUsize>,
    ) -> SlowLane {
        return SlowLane::start_with_slice_and_lease(
            handlers,
            busy,
            HOUSEKEEPING_OF_ONE_ROUND,
            CLAIM_LEASE,
        );
    }

    /// What:
    ///  Start the lane with the housekeeping one look at a repository may start
    /// and the lease of the claims it takes given,
    /// which the shipped service takes from `HOUSEKEEPING_OF_ONE_ROUND` and `CLAIM_LEASE`.
    /// Why:
    ///   A control states a slice it can spend in a moment,
    /// so the bound that separates one look from the next is a state the control reaches instead of a duration it waits out;
    /// and it states a short lease,
    /// so a claim running out is a wait a control takes in a moment rather than the shipped 120 seconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lane = SlowLane.startWithSliceAndLease(handlers, busy, slice, lease);
    /// ```
    fn start_with_slice_and_lease(
        handlers: &GitHandlers,
        busy: Arc<AtomicUsize>,
        housekeeping: Duration,
        lease: Duration,
    ) -> SlowLane {
        return SlowLane::start_with_slice_lease_and_host(
            handlers,
            busy,
            housekeeping,
            lease,
            TheHostOfABatch::TheMachinesOwn,
        );
    }

    /// `start_with_slice_and_lease` with where a batch's width comes from given,
    /// so a control states a host whose housekeeping workers it can fill.
    fn start_with_slice_lease_and_host(
        handlers: &GitHandlers,
        busy: Arc<AtomicUsize>,
        housekeeping: Duration,
        lease: Duration,
        host: TheHostOfABatch,
    ) -> SlowLane {
        let (inbox, taken): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
            unbounded_channel::<Wake>();
        let (prewarm_inbox, prewarm_taken): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
            unbounded_channel::<Wake>();
        let (relink_inbox, relink_taken): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
            unbounded_channel::<Wake>();
        let owned: GitHandlers =
            handlers.for_round(std::collections::HashMap::<PathBuf, ReviewKey>::new());
        let prewarm_owned: GitHandlers =
            handlers.for_round(std::collections::HashMap::<PathBuf, ReviewKey>::new());
        let relink_owned: Arc<GitHandlers> =
            Arc::new(handlers.for_round(std::collections::HashMap::<PathBuf, ReviewKey>::new()));
        let _running: tokio::task::JoinHandle<()> = tokio::spawn(run_awaiting(
            taken,
            owned,
            Arc::clone(&busy),
            housekeeping,
            lease,
            host,
            OTHER_SLOW_KINDS,
        ));
        let _running_prewarm: tokio::task::JoinHandle<()> = tokio::spawn(run_awaiting(
            prewarm_taken,
            prewarm_owned,
            Arc::clone(&busy),
            housekeeping,
            lease,
            host,
            PREWARM_KINDS,
        ));
        let _running_relink: tokio::task::JoinHandle<()> = tokio::spawn(run_waited(
            relink_taken,
            relink_owned,
            busy,
            housekeeping,
            lease,
            host,
            RELINK_KINDS,
        ));
        return SlowLane {
            inbox,
            prewarm_inbox,
            relink_inbox,
        };
    }

    /// Ask the lane to look at the repository `wake` names.
    /// A lane that ended is a service that is stopping:
    /// the records keep their places and the service started next drains them.
    pub fn ask(
        &self,
        wake: Wake,
    ) {
        let _asked: Result<(), tokio::sync::mpsc::error::SendError<Wake>> =
            self.inbox.send(wake.clone());
        let _relink: Result<(), tokio::sync::mpsc::error::SendError<Wake>> =
            self.relink_inbox.send(wake.clone());
        let _prewarm: Result<(), tokio::sync::mpsc::error::SendError<Wake>> =
            self.prewarm_inbox.send(wake);
    }
}

/// What:
///  The lane itself:
/// take the wake it was given,
/// then every wake already queued behind it,
/// look at each repository once,
/// and wait for the next.
/// Why:
///   One look per repository and not one per wake keeps a burst of landings to one pass over the directory,
/// as the round does.
/// A wake that arrives while a step runs waits in the channel and is served when that step ends,
/// which is the bound the lane exists for:
/// a push never waits here,
/// because a push is never claimed here.
///  A look that could not start every housekeeping item it found leaves the rest `pending` and asks to be looked at again
///  (`housekeeping_of_one_round.rs`),
/// so one repository's backlog is taken in slices:
/// the repositories queued with it are looked at first,
/// and it is looked at again after the pause the drain asked for.
///  A look that keeps a claim asks to be looked at again when that claim runs out,
/// so the lane itself is what tries the item again:
/// nothing else would wake the service for a claim only this lane holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for await (const wake of inbox) { busy.add(1); let left = [wake, ...drain(inbox)]; while (left.length) { left = await lookOnce(housekeeping, left) } busy.sub(1) }
/// ```
async fn run_awaiting(
    mut inbox: UnboundedReceiver<Wake>,
    handlers: GitHandlers,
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
        // The count is this frame's until the looks it covers end, and a look that panicked gives it back too.
        let _busy: TheLaneIsBusy = TheLaneIsBusy::raising(&busy);
        let mut wakes: Vec<Wake> = vec![first];
        while let Ok(queued) = inbox.try_recv() {
            wakes.push(queued);
        }
        while !wakes.is_empty() {
            if monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::is_stopping() {
                return;
            }
            let mut left: Vec<Wake> = Vec::new();
            let mut soonest: Option<Duration> = None;
            let mut looked_at: Vec<PathBuf> = Vec::new();
            for (git_dir, review_key) in std::mem::take(&mut wakes) {
                if looked_at.contains(&git_dir) {
                    continue;
                }
                looked_at.push(git_dir.clone());
                let mut keys: std::collections::HashMap<PathBuf, ReviewKey> =
                    std::collections::HashMap::new();
                if let Some(key) = review_key.clone() {
                    keys.insert(git_dir.clone(), key);
                }
                // What: the host every batch of this look is sized by: this machine, read as each batch is sized.
                // Why:  a look can run for minutes, and a reading taken before it began can be wrong by the time its
                //       last batch starts; a control reaches the same batches by stating a host of its own
                //       (issue 6567).
                if let Some(wait) = a_look_that_may_panic(drain_the_slow_work_of_kinds_awaiting(
                    git_dir.as_path(),
                    &handlers.for_round(keys),
                    housekeeping,
                    lease,
                    host,
                    kinds,
                ))
                .await
                {
                    soonest = Some(match soonest {
                        Some(already) => already.min(wait),
                        None => wait,
                    });
                    left.push((git_dir, review_key));
                }
            }
            // Nothing was left for a later look, so the lane waits for the next wake.
            let Some(wait) = soonest else { break };
            // What: The wait before that look, which a wake that arrives meanwhile ends at once.
            // Why:  The wait is the end of a claim (a retry's, or another instance's), so it can be a whole lease, and no
            //       claim covers a record written and announced during it: nothing else would look at that record until the
            //       wait ended (`binary_fault_remote_tests.rs`, a commit whose push failed left its upkeep pending for the
            //       rest of the control's wait). The look that serves the wake answers its own wait again, so the claim's end
            //       this one named is not lost.
            let mut next: Vec<Wake> = left;
            match tokio::time::timeout(wait, inbox.recv()).await {
                // The wait ended with nothing said: look at what asked to be looked at again.
                Err(_passed) => {}
                // The lane is the service's, so a closed queue is a service that is stopping.
                Ok(None) => return,
                Ok(Some(arrived)) => next.push(arrived),
            }
            // A wake that arrived during the look is served with the repository that asked to be looked at again.
            wakes = next;
            while let Ok(queued) = inbox.try_recv() {
                wakes.push(queued);
            }
        }
    }
}

/// Controls for the lane stay out of the release executable.
#[cfg(test)]
#[path = "service_work_slow_lane_tests.rs"]
mod tests;
