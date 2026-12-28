//! What:
//!  The drain's step that runs the landed sweeps a merge handed to the commit service:
//!  every still-held `landed-sweep` item runs its handler,
//!  and the verdict it answers is settled with the words the person reads.
//! Why:
//!   A merge records the worktrees its branch landed and returns,
//!  so the examination of every finished worktree happens here,
//!  where no command waits for it and where a service killed in the middle retries the item.
//!  The step sits in a file of its own
//!  because the drain that calls it has a line budget of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runLandedSweepsAwaiting(held, workDir, sweeps, handlers);
//! ```

use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::HeldClaims;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_housekeeping_and_upkeep::remember_housekeeping_run;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_settling_with_words::settle_with_the_words;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::still_held_awaiting;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::{
    Verdict,
    WorkKind,
};
use std::path::Path;

/// What:
///  The answer a sweep gives when its own removal hand-over needs no wake:
///  the service whose lane runs the sweep claims the removal record itself on its next look.
/// Why:
///   The sweep runs inside the commit service,
///  so waking the service from inside its own slow lane would wait on itself.
pub(crate) fn no_wake(
    _context: &GitContext,
    _git_dir: &Path,
) -> Result<(), String> {
    return Ok(());
}

/// What:
///  Run every still-held landed sweep through the handler and settle it with its verdict.
/// Why:
///   A claim another instance took over is not this round's work:
///  it is left out and the set is handed back,
///  so the caller settles what is left and carries the set on.
///  `None` means the set went with a job the system refused a thread for,
///  which ends the round rather than the set.
pub(crate) async fn run_landed_sweeps_awaiting<H: WorkHandlers + Sync + ?Sized>(
    mut held: HeldClaims,
    work_dir: &Path,
    sweeps: Vec<Claimed>,
    handlers: &H,
) -> Option<HeldClaims> {
    let runnable: Vec<Claimed> = match still_held_awaiting(held, work_dir, sweeps).await {
        Some((back, mine)) => {
            held = back;
            mine
        }
        None => return None,
    };
    for item in runnable {
        let ran: std::time::Instant = std::time::Instant::now();
        let verdict: Verdict = handlers.landed_sweep_awaiting(&item.item).await;
        remember_housekeeping_run(work_dir, WorkKind::LandedSweep, ran.elapsed());
        match settle_with_the_words(held, work_dir, item, verdict, "landed sweep").await {
            Some(back) => held = back,
            None => return None,
        }
    }
    return Some(held);
}
