//! What:
//!  Whether the branch a reconcile run was planned on has moved since,
//!  so the run merges nothing onto the old tip.
//! Why:
//!  A merge of the old tip published beside a saved merge that landed first
//!  leaves two merges where one belongs;
//!  the branch's own push record reconciles
//!  what the branch names now.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const moved = await branchMovedFrom(git, branchRef, local);
//! ```

/// The reconcile plan's destination and branch.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::Reconcile;
/// The probe's Git runner and its awaited queries.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
/// Import the module's runner's argument builder.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::argv;
/// The error type of a Git query that failed,
/// the attempt a reconcile answers with,
/// and what the run integrates.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::Integrated;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::ReconcileStep;

/// What:
///  Whether the branch names a commit other than `local`.
/// Why:
///  The plan's `local` was read when the push that lost the race was allowed to send it;
///  a branch that moved since is reconciled by its own push record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function branch_moved_from_awaiting(git, plan, local): Promise<boolean>;
/// ```
pub(crate) async fn branch_moved_step_awaiting(
    git: &PushGit,
    plan: &Reconcile,
    local: &str,
    line_prefix: &str,
    remote: &str,
    short: &str,
) -> Result<Option<ReconcileStep>, SingleFlightError> {
    let Some(branch_ref) = plan.branch_ref.as_deref() else {
        return Ok(None);
    };
    let named = run_query_awaiting(
        git,
        &argv(&["rev-parse", "--verify", "--quiet", branch_ref]),
    )
    .await?;
    if named.code != Some(0) {
        return Ok(None);
    }
    if String::from_utf8_lossy(named.stdout.as_slice()).trim() == local {
        return Ok(None);
    }
    return Ok(Some(ReconcileStep::Done(Ok(Integrated::Finished(
        PushAttempt {
            exit_code: 0,
            signal: None,
            output: format!(
                "{line_prefix}{remote}/{short} moved after this push read it, so nothing was merged into the old tip; its own push publishes the branch as it is."
            ),
        },
    )))));
}
