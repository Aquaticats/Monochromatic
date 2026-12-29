//! What:
//!  The reconcile of a rejected push:
//! the one loop that fetches the remote tip,
//! merges it into the local tip,
//! publishes the merge and moves the branch,
//!  written once and awaited by whichever caller it has.
//! Why:
//!  Every read and every merge of the run is awaited work,
//! and the one push that is not is handed up to the caller,
//! so the run is a value that answers with either its end or the merge it needs pushed.
//!  A command that is not a task of the runtime reaches this one body through `auto_push_reconcile.rs`,
//! which enters the runtime for each step and runs the push between two of them;
//! no decision of the reconcile is written twice,
//! so the two callers cannot publish or say different things
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const integrated = await integrateAndPushOnTheRuntime({ git, plan, rejected, pushMerge });
//! ```

/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The awaited push of one merge.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_bounded_push::run_push_awaiting;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::where_a_plain_push_would_send_a_branch::read_destination_awaiting;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::Destination;
/// The words of a push that says its update is stale,
/// which decides whether a refused merge is tried again.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::was_rejected_as_stale;
/// The tag the awaiting file's diagnostics carry,
/// the command builder of a push's arguments,
/// and the words of a push that says its update is stale.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::{
    TAG,
    argv,
};
/// What one run integrates,
/// how it ended,
/// the plan it is built from,
/// and how its answer becomes an attempt.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::{
    Reconcile,
    attempt_of,
    auto_push_plan,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::ReconcileStep;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_run_state::Reconciling;
/// The coordinator's Git,
/// and its error type.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// The attempt a push ended in.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::PushAttempt;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;
use std::ffi::OsString;
use std::future::Future;
use std::pin::Pin;

/// What:
///  What publishes one merge commit to a destination,
/// awaited by a caller that is itself a task of the runtime.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The loop takes its push as a value so controls can stand in for it;
/// a push that starts Git from a task must hand back a future,
/// because a synchronous start is refused from inside the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MergePusherAwaiting { pushMerge(destination: Destination, mergeOid: string): Promise<PushAttempt> }
/// ```
pub trait MergePusherAwaiting: Send {
    /// Push the merge commit `merge_oid` to `destination`.
    fn push_merge_awaiting<'a>(
        &'a mut self,
        destination: &'a Destination,
        merge_oid: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<PushAttempt, SingleFlightError>> + Send + 'a>>;
}

/// What:
///  The automatic push of a merge,
/// awaited by a caller that is itself a task of the runtime:
/// plain `git push` of the merge commit to the destination,
/// through the push coordinator.
/// Why:
///   The reconcile has only the Git context to carry,
/// and the push it makes is the awaited one,
/// with the same arguments and the same Git LFS step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PushMergeThroughGitAwaiting implements MergePusherAwaiting { async pushMerge(target, mergeOid) { return await runPushAwaiting(git, ['push', target.remote, `${mergeOid}:${target.mergeRef}`]); } }
/// ```
pub struct PushMergeThroughGitAwaiting<'a> {
    /// The coordinator's Git.
    pub git: &'a PushGit,
}

impl MergePusherAwaiting for PushMergeThroughGitAwaiting<'_> {
    fn push_merge_awaiting<'a>(
        &'a mut self,
        target: &'a Destination,
        merge_oid: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<PushAttempt, SingleFlightError>> + Send + 'a>> {
        let arguments: Vec<OsString> = argv(&[
            "push",
            &target.remote,
            &format!("{merge_oid}:{}", target.merge_ref),
        ]);
        return Box::pin(async move {
            return run_push_awaiting(self.git, &arguments).await;
        });
    }
}

/// What:
///  Enter the process's runtime for one step of a reconcile run,
///  and leave it again before the caller runs the merge push.
/// Why:
///   Every read and every merge of the run is awaited work,
///  and the push of the merge starts Git synchronously,
///  which the runtime refuses;
///  so the run is awaited here and the push runs on the caller's own thread between two steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await runOnTheRuntime(step());
/// ```
///
/// # Errors
/// The runtime could not be entered,
/// which leaves the push's own report standing.
pub(crate) fn enter_the_runtime<T>(
    step: impl Future<Output = Result<T, SingleFlightError>>
) -> Result<T, SingleFlightError> {
    // What: `Err(refusal)` is a runtime this thread cannot enter, kept as the run's own start failure.
    // Why:  A caller that is already inside the runtime has no second entry, and the words say so where the run reports it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return await runOnTheRuntime(step); } catch (refusal) { throw new SingleFlightStart(refusal); }
    // ```
    return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(step) {
        Ok(answer) => answer,
        Err(refusal) => Err(SingleFlightError::Start(std::io::Error::other(
            refusal.to_string(),
        ))),
    };
}

/// What:
///  The awaited reconcile of a push a moved remote branch rejected,
///  merging the commit the push was allowed to send and never a commit that landed after it.
/// Why:
///   The push of the landing round is a task,
/// and every step below this one is a start of Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function reconcileDivergentPushOnTheRuntime({ git, branchRef, local, rejected }): Promise<PushAttempt>;
/// ```
pub async fn reconcile_divergent_push_awaiting(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    rejected: PushAttempt,
    settle_failed_merge_on_a_task: crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask,
) -> Result<PushAttempt, SingleFlightError> {
    if !was_rejected_as_stale(&rejected.output) {
        return Ok(rejected);
    }
    let Some(destination) = (read_destination_awaiting(git, branch_ref)).await? else {
        debug(
            TAG,
            "the push destination cannot be resolved to a remote branch; no reconcile",
        );
        return Ok(rejected);
    };
    let plan: Reconcile = auto_push_plan(destination, local, branch_ref);
    // The run takes its push as a value so controls can stand in for it; this one carries the Git context.
    let mut push_merge: PushMergeThroughGitAwaiting<'_> = PushMergeThroughGitAwaiting {
        git,
    };
    let mut reconciling: Reconciling =
        Reconciling::start(git.clone(), plan, rejected, settle_failed_merge_on_a_task);
    // What: `next` is what the run does next: end, or ask for its merge to be pushed.
    // Why:  The driver owns the push and the run owns every decision, so neither is written twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let next = await reconciling.step();
    // while (!next.done) { next = await reconciling.answer(await pushMerge(next.pushMerge)); }
    // ```
    let mut next: ReconcileStep = reconciling.step().await?;
    loop {
        match next {
            ReconcileStep::Done(integrated) => return attempt_of(integrated),
            ReconcileStep::PushMerge {
                destination: step_destination,
                merge_oid,
            } => {
                let pushed: PushAttempt =
                    (push_merge.push_merge_awaiting(&step_destination, merge_oid.as_str())).await?;
                next = reconciling.answer(pushed).await?;
            }
        }
    }
}
