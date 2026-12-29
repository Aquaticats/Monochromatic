//! What:
//!  Publishing a landed commit when the remote branch advanced after the commit landed,
//! from a command that is not a task of the runtime:
//!  the run that does the whole work is one value of the awaited file
//! (`auto_push_reconcile_awaiting.rs`),
//!  and this side enters the runtime for each of its steps
//!  and runs the merge push it asks for on the caller's own thread between two of them.
//! Why:
//!  A rejected `push` of a branch that the remote moved cannot succeed again,
//! and an ordinary merge in the active worktree can be blocked,
//! or made unsafe,
//! by another consumer's uncommitted files.
//!  `git merge-tree --write-tree` and `git commit-tree` read and write only objects,
//! so the active worktree,
//!  its index and its untracked files are never touched while merging,
//! and both histories stay reachable from the published tip.
//!  Only after the push succeeds is the branch fast-forwarded,
//! and only where nothing can be lost:
//! a dirty worktree follows too when the move changes none of the files its uncommitted work touches.
//!  An amended or rebased branch is merged like any other:
//! nothing already published is lost,
//! and the replaced commits stay in the remote history beside the new ones.
//!  The reconcile of an explicit `git push` is here rather than in the awaited file because its
//!  merge push is a command the top level runs
//! (`push_stacking.rs`):
//! the run stops at that push and this side runs it,
//! which is a start of Git
//! and would be refused from inside the runtime.
//!  So this file holds no decision of the reconcile:
//! it drives the one run between its steps,
//! and never starts Git from a task of the runtime
//! (`doc/planning/git-policy-cli-full-tokio.md`).

/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The auto-push's bounded `git push` with the Git LFS upload.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_bounded_push::run_push;
/// The destination of the plain push of a branch,
/// from the settings alone.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::where_a_plain_push_would_send_a_branch::read_destination;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::Destination;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_awaiting::enter_the_runtime;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::Integrated;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::Reconcile;
/// The plan an automatic push's reconcile is run with,
/// and the attempt it answers with,
/// which both faces build and answer with.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::{
    attempt_of,
    auto_push_plan,
};
/// The one reconcile run that is the only body of these decisions,
/// the step it answers with,
/// the way into the runtime for one step,
/// and the seam a task publishes its merge through.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::ReconcileStep;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_run_state::Reconciling;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// The coordinator's Git,
/// its command builder,
/// queries and error type.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};

/// The failed-attempt value a control of the loop still builds.
#[cfg(test)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::unpublished;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::was_rejected_as_stale;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::{
    TAG,
    argv,
};
/// The synchronous branch move the control that compares the two faces still asks.
#[cfg(test)]
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_branch_advance::advance_local_branch;
/// The synchronous merge commit the control that compares the two faces still asks.
#[cfg(test)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::the_merge_commit_of_a_reconcile::commit_merge;

/// What:
///  What publishes one merge commit to a destination.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The loop takes its push as a value so controls can stand in for it;
/// the state a push needs (the Git context,
/// the tokens,
/// the planner) is a small struct that implements this.
///  A pusher travels to the thread that calls it,
/// so it must be sendable there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MergePusher { pushMerge(destination: Destination, mergeOid: string): PushAttempt }
/// ```
pub trait MergePusher: Send {
    /// Push the merge commit `merge_oid` to `destination`.
    fn push_merge(
        &mut self,
        destination: &Destination,
        merge_oid: &str,
    ) -> Result<PushAttempt, SingleFlightError>;
}

/// What:
///  The automatic push of a merge:
/// plain `git push` of the merge commit to the destination,
/// through the push coordinator.
/// Why:
///   The auto-push reconcile has only the Git context to carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PushMergeThroughGit implements MergePusher { pushMerge(target, mergeOid) { return runPush(git, ['push', target.remote, `${mergeOid}:${target.mergeRef}`]); } }
/// ```
struct PushMergeThroughGit<'a> {
    /// The coordinator's Git.
    git: &'a PushGit,
}

impl MergePusher for PushMergeThroughGit<'_> {
    fn push_merge(
        &mut self,
        target: &Destination,
        merge_oid: &str,
    ) -> Result<PushAttempt, SingleFlightError> {
        let arguments = argv(&[
            "push",
            &target.remote,
            &format!("{merge_oid}:{}", target.merge_ref),
        ]);
        return run_push(self.git, &arguments);
    }
}

/// What:
///  Run one reconcile run to its end,
///  with the merge push this side supplied carried out on the calling thread.
/// Why:
///   The run is a task's work,
/// and a command outside the runtime reaches it by entering the runtime for each step
/// (`enter_the_runtime`),
/// as every other synchronous face of the wrapper does.
///  The merge push itself runs between two steps,
/// on this thread and outside the runtime,
/// because it starts Git synchronously and that is refused from inside the runtime;
/// so no thread and no channel stand between the run and its push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function integrateAndPush({ git, plan, rejected, pushMerge }): Integrated
/// ```
pub fn integrate_and_push(
    git: &PushGit,
    plan: &Reconcile,
    rejected: PushAttempt,
    push_merge: &mut dyn MergePusher,
    settle_failed_merge_on_a_task: crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask,
) -> Result<Integrated, SingleFlightError> {
    let mut reconciling: Reconciling = Reconciling::start(
        git.clone(),
        plan.clone(),
        rejected,
        settle_failed_merge_on_a_task,
    );
    // What: `next` is what the run does next: end, or ask for its merge to be pushed.
    // Why:  The driver owns the push and the run owns every decision, so neither is written twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let next = enterTheRuntime(reconciling.step());
    // while (!next.done) { next = enterTheRuntime(reconciling.answer(pushMerge(next.pushMerge))); }
    // ```
    let mut next: ReconcileStep = enter_the_runtime(reconciling.step())?;
    loop {
        match next {
            ReconcileStep::Done(integrated) => return integrated,
            ReconcileStep::PushMerge {
                destination,
                merge_oid,
            } => {
                let pushed: PushAttempt =
                    push_merge.push_merge(&destination, merge_oid.as_str())?;
                next = enter_the_runtime(reconciling.answer(pushed))?;
            }
        }
    }
}

/// What:
///  Merge the remote tip into the pushed branch's tip and publish the result,
/// from a command that is not a task of the runtime.
/// Why:
///   Another worktree advancing the remote makes the plain push fail for good,
/// while both histories are valid and must both be kept;
/// the merge is published as a new commit above the local tip,
/// so the landed commit stays reachable and nothing is forced.
///   Once the merge is published,
/// the branch and its worktree are fast-forwarded to it when that cannot lose or overwrite anything;
/// otherwise they are left as they are and the report says why.
///   A push destination Git cannot name,
/// a conflict,
/// an exhausted retry budget and every failure of a command are reported,
/// and only the first leaves the original rejection unchanged.
///   `local` is the commit the push was allowed to send,
/// fixed before the worktree's verdicts were read:
/// merging it,
/// and never the branch's reference,
/// is what keeps a commit that landed after that reading out of the merge this publishes,
/// because that commit's own gate may still refuse it.
/// A branch that moved since is left where it is and the report says why.
///   The plan it builds and the attempt it answers with are `auto_push_plan` and `attempt_of`,
/// which the awaited entry builds and answers with too,
/// so the two entries differ only in their waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function reconcileDivergentPush({ git, branchRef, local, rejected }): Promise<PushAttempt>;
/// ```
pub fn reconcile_divergent_push(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    rejected: PushAttempt,
    settle_failed_merge_on_a_task: crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask,
) -> Result<PushAttempt, SingleFlightError> {
    if !was_rejected_as_stale(&rejected.output) {
        return Ok(rejected);
    }
    let Some(destination) = read_destination(git, branch_ref)? else {
        debug(
            TAG,
            "the push destination cannot be resolved to a remote branch; no reconcile",
        );
        return Ok(rejected);
    };
    let plan: Reconcile = auto_push_plan(destination, local, branch_ref);
    // The loop takes its push as a value so controls can stand in for it; this one carries the Git context.
    let mut push_merge: PushMergeThroughGit<'_> = PushMergeThroughGit {
        git,
    };
    return attempt_of(integrate_and_push(
        git,
        &plan,
        rejected,
        &mut push_merge,
        settle_failed_merge_on_a_task,
    ));
}

/// Reconcile behavior is controlled in the test module.
#[cfg(test)]
#[path = "auto_push_reconcile_tests.rs"]
mod tests;
