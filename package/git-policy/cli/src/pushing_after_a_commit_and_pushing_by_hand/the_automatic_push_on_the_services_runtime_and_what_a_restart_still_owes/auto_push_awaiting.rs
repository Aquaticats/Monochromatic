//! What:
//!  The automatic push of a landed commit's branch as a task of the runtime:
//! the same plan,
//! the same refspec and the same words as the synchronous push,
//! awaited rather than waited on,
//!  and the plain-thread face that enters the runtime for it.
//! Why:
//!  The service's push is a task of its runtime,
//! and every Git start below it is refused from inside the runtime when it is made synchronously,
//! so the plan,
//!  the bounded push,
//! the held-reference retry and the reconcile each have an awaited face.
//! They are the synchronous face's questions,
//! arguments and wording,
//! so a push cannot differ between the two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = await pushOnceOnTheRuntime({ gitPath, cwd }, branchRef, sentUpTo, blocked, undecided);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict;
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_bounded_push::run_push_awaiting;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::pushing_a_landed_commit::{
    AutoPushOutcome,
    AutoPushResult,
    PUSH_LOCK_PAUSE,
    PUSH_LOCK_RETRIES,
    REFERENCE_LOCK_REFUSAL,
    TAG,
    push_arguments,
    pushed_tracking_ref,
    reported,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_awaiting::reconcile_divergent_push_awaiting;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
};
/// Whether a push Git reported as failed published the recorded branch all the same.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::matching_push_delivered_the_recorded_branch::{
    MatchingPush,
    delivered_although_git_failed_awaiting,
};
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_held_back_by_a_blocked_commit::WhereThePushStops;
/// Import what a push decides before Git sends anything.
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::deciding_what_a_push_would_send::{
    Prepared,
    PushReady,
    prepare_push_awaiting,
};
use std::ffi::OsString;
use std::io::Write;

/// What:
///  Push a landed commit's branch once,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The push of the landing round is a task,
/// and every step below it starts Git,
/// which the synchronous face enters the runtime for and is refused from there.
/// The plan,
/// the held-reference retry,
/// the reconcile and the words the push shows are the synchronous face's,
/// so a push and its retry cannot differ between the two.
///  The pause between the retries is the runtime's own,
/// so no worker is held while the other worktree's lock is waited out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await pushOnceOnTheRuntime({ gitPath, cwd }, branchRef, sentUpTo, blocked, undecided);
/// ```
pub async fn push_once_awaiting(
    git: &PushGit,
    branch_ref: &str,
    sent_up_to: &str,
    blocked: &[BlockedVerdict],
    undecided: &[String],
    err: &mut (dyn Write + Send),
    settle_failed_merge_on_a_task: crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask,
) -> Result<AutoPushResult, SingleFlightError> {
    let PushReady {
        pushed_ref,
        upstream,
        destination_tracking_ref,
        sent,
        stop,
        pinned,
        refspec,
    } = match prepare_push_awaiting(git, branch_ref, sent_up_to, blocked, undecided, err).await? {
        Prepared::Send(ready) => ready,
        Prepared::Nothing(result) => return Ok(result),
        // Nothing to back up and nothing to say.
        Prepared::AlreadyHeld(_remote) => {
            return Ok(AutoPushResult {
                outcome: AutoPushOutcome::Skipped,
                exit_code: 0,
                shown: String::new(),
            });
        }
    };
    let pushing_whole: bool = stop == WhereThePushStops::Nothing;
    let arguments: Vec<String> =
        push_arguments(refspec.source.as_str(), &sent, refspec.set_upstream);
    let argument_views: Vec<&str> = arguments.iter().map(String::as_str).collect();
    debug(
        TAG,
        &format!("pushing {sent_up_to} with {argument_views:?} on {pushed_ref}"),
    );
    let mut attempt: PushAttempt =
        run_push_command_awaiting(git, argument_views.as_slice()).await?;
    // The instances of two worktrees share the repository's references. While another holds the lock of the remote-tracking
    //  reference this push updates, Git still delivers the push, prints the refusal to update the reference, and exits 0, which
    //  leaves the reference stale; the same push again finds nothing to deliver and brings the reference up to date.
    let mut pause: u32 = 0;
    while attempt.output.contains(REFERENCE_LOCK_REFUSAL) && pause < PUSH_LOCK_RETRIES {
        pause += 1;
        tokio::time::sleep(PUSH_LOCK_PAUSE * pause).await;
        attempt = run_push_command_awaiting(git, argument_views.as_slice()).await?;
    }
    // The push delivered, and Git may have been refused the update of the branch's remote-tracking reference while another Git
    //  held its lock; the repeats above write it when that lock went in the meantime, and one that outlives them leaves the
    //  reference behind, so it is written here and the state is said when it could not be
    //  (`push_tracking_ref_repair.rs`). Nothing a person asked for waits on it: the push is over.
    let mut note: String = String::new();
    if attempt.exit_code == 0
        && let Some(of) = pushed_tracking_ref(
            destination_tracking_ref.as_deref(),
            &sent,
            pushed_ref.as_str(),
        )
    {
        // The reference is written by its full name: the name a branch's upstream is answered with, `origin/main`, is no ref.
        let full: String =
            match crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_tracking_ref_repair::resolve_awaiting(git, of).await {
                Some(named) => named,
                None => of.to_owned(),
            };
        if !crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_tracking_ref_repair::bring_up_to_date_awaiting(
            git,
            full.as_str(),
            pinned.as_str(),
        )
        .await
        {
            note =
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_tracking_ref_repair::still_behind(full.as_str(), pinned.as_str());
        }
    }
    // A push held back by a verdict is never reconciled: the merge the reconcile publishes is made above the local tip, so it would
    //  carry the very commit the gate refused. It stays a plain push of the base, and the branch is tried again by itself.
    if upstream.is_some() && pushing_whole && attempt.exit_code != 0 {
        attempt = reconcile_divergent_push_awaiting(
            git,
            &pushed_ref,
            sent_up_to,
            attempt,
            settle_failed_merge_on_a_task,
        )
        .await?;
    }
    // Under `push.default=matching` this one push carried every branch the remote has, so Git's status is the worst of them: a
    //  sibling the remote refused makes it non-zero while this branch arrived. The remote says which, and a delivery it proves is
    //  not reported as a failure nor retried.
    let delivered: bool = delivered_although_git_failed_awaiting(
        git,
        &MatchingPush {
            git_matched: sent.targets.is_empty(),
            remote: sent.remote.as_str(),
            branch_ref: pushed_ref.as_str(),
            exit_code: attempt.exit_code,
            landed_oid: sent_up_to,
        },
    )
    .await?;
    return reported(
        attempt,
        delivered,
        &stop,
        pushed_ref.as_str(),
        note.as_str(),
        err,
    );
}

/// What:
///  Run one real `git push` and capture its interleaved output,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The awaited push is the synchronous one with its wait on the runtime,
/// so the arguments and the captured output are the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempt = await runPushAwaiting(git, pushArgs);
/// ```
async fn run_push_command_awaiting(
    git: &PushGit,
    arguments: &[&str],
) -> Result<PushAttempt, SingleFlightError> {
    let argv: Vec<OsString> = arguments.iter().map(OsString::from).collect();
    return run_push_awaiting(git, &argv).await;
}

/// What:
///  Push a landed commit's branch once,
///  with no coordination with other processes,
///  from a caller that is not a task of the runtime.
/// Why:
///   The push itself is the one body,
/// `push_once_awaiting`,
/// because the service's push is a task of the runtime and every step below it starts Git,
/// which a task cannot do synchronously.
///  This face enters the process's runtime once and waits there,
/// as every other synchronous face of the wrapper does,
/// so a push is planned,
/// sent,
/// retried,
/// reconciled and worded in one place and the two faces cannot answer differently.
///   The service's push consumer is the only pusher of the repositories it serves and coalesces pending pushes of one
///  branch into this single call,
/// so it needs no lock.
///   `sent_up_to` is the commit the branch named before `blocked` and `undecided` were read,
/// and it is what a push that no verdict holds back sends:
/// the branch may move between that reading and this push,
/// a commit that lands in between has no verdict in the reading,
/// and sending the branch's reference would publish it before its own gate answers.
///   Where this process can build no runtime,
/// or this face is called from inside the runtime,
/// the refusal is the push's answer and nothing is sent,
/// which is the state a start of Git refused from there leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = pushOnce({ gitPath, cwd }, branchRef, sentUpTo, blocked, undecided);
/// ```
pub fn push_once(
    git: &PushGit,
    branch_ref: &str,
    sent_up_to: &str,
    blocked: &[BlockedVerdict],
    undecided: &[String],
    err: &mut (dyn Write + Send),
    settle_failed_merge_on_a_task: crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask,
) -> Result<AutoPushResult, SingleFlightError> {
    // What:     `monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(future)` waits on this thread for `future` to finish on the process's one
    //           runtime. `push_once_awaiting(...)` is that future: the push's body, whose every step awaits its Git start.
    //           The writer it carries must travel with the future, which is why this face takes a `Send` writer.
    // Why:      One body and one set of words, so a push cannot behave differently on the two faces.
    // Gotcha:   `run_on_runtime` answers `Err` from inside the runtime itself ("asked for from inside itself") and where no
    //           runtime can be built; it never runs the future there, so a task cannot reach this face.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = runOnRuntime(pushOnceAwaiting({ git, branchRef, sentUpTo, blocked, undecided, err }))
    // ```
    let answered = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(push_once_awaiting(
        git, branch_ref, sent_up_to, blocked, undecided, err, settle_failed_merge_on_a_task,
    ));
    // What:     `match` splits the two shapes that answer has: the push's own answer, or the runtime's refusal.
    // Why:      The two are different error types, and a refusal is the failure the callers already report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answered.kind === 'refused' ? { kind: 'error', why: answered.reason } : answered.value;
    // ```
    return match answered {
        // What:     `Ok(pushed)` is the push's own answer, handed on unchanged.
        // Why:      Nothing the body decided changes on the way out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pushed;
        // ```
        Ok(pushed) => pushed,
        // What:     `Err(refusal)` puts the runtime's refusal, in its own sentence, where a caller's start failure goes.
        // Why:      The push did not run, so nothing was sent and nothing is reported as pushed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'error', why: new Error(String(refusal)) };
        // ```
        Err(refusal) => Err(SingleFlightError::Start(std::io::Error::other(
            refusal.to_string(),
        ))),
    };
}
