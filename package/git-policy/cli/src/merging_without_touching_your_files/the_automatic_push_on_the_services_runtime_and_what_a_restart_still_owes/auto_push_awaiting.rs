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
    Planned,
    REFERENCE_LOCK_REFUSAL,
    Refspec,
    Sent,
    TAG,
    held_back_result,
    moved_past_the_pin,
    push_arguments,
    pushed_tracking_ref,
    refspec_of,
    reported,
    skipped_with,
    source_of,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::where_a_plain_push_would_send_a_branch::{
    named_by_settings_awaiting,
    no_remote_note,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::NamedPush;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::{
    names_a_remote,
    read_push_settings_awaiting,
    upstream_of,
};
use crate::merging_without_touching_your_files::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_awaiting::reconcile_divergent_push_awaiting;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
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
/// Where the push of one branch stops when its questions go to a Git awaited on the runtime,
/// which is what a task of the runtime asks.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_held_back_by_a_blocked_commit_awaiting::where_the_push_stops_awaiting;
use std::ffi::OsString;
use std::io::Write;

/// What:
///  The same plan of a push,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The plan reads one listing of the configuration and asks Git nothing else,
/// and every start is refused from inside the runtime.
///   Both the upstream the branch's pushes update and the destination come from that one reading,
/// because `git rev-parse <branch>@{upstream}` answers nothing once the remote-tracking ref is gone
///  and the branch's `branch.<name>.remote` and `branch.<name>.merge` still name it,
/// and because a branch whose settings name a `pushRemote` or a `remote.pushDefault` is sent there
///  by Git and not to a remote this code would have to spell out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = await planNamedPushOnTheRuntime({ gitPath, cwd }, branchRef);
/// ```
pub(crate) async fn plan_named_push_awaiting(
    git: &PushGit,
    branch_ref: &str,
    err: &mut (dyn Write + Send),
) -> Result<Planned, SingleFlightError> {
    let Some(settings) = read_push_settings_awaiting(git, branch_ref).await? else {
        // A ref outside `refs/heads` names no `branch.<name>` settings and no remote, so Git has nowhere to send it.
        return Ok(skipped_with(no_remote_note(branch_ref), err));
    };
    // What:     The upstream the settings name, read from `branch.<name>.remote` and `branch.<name>.merge`.
    // Why:      The remote-tracking ref a fetch or a prune removed says nothing about whether the branch has one,
    //           and Git reads the settings, not that ref, when it decides where a push goes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const upstream = upstreamOf(settings);
    // ```
    let upstream: Option<String> = upstream_of(&settings);
    if !names_a_remote(settings.push_remote.as_str()) {
        // What:     A branch that names no remote and whose repository holds no `origin`, and one tracked on a local branch.
        // Why:      Git's own last fallback is the remote `origin`, and neither state has one to push to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!namesARemote(settings.pushRemote)) return skipWithoutAWord();
        // ```
        match settings.tracked_remote.is_empty() && settings.push_remote.is_empty() {
            true => {
                debug(
                    TAG,
                    "no remote to push to and no origin; skipping auto-push",
                );
                return Ok(Planned::Skip(AutoPushResult {
                    outcome: AutoPushOutcome::Skipped,
                    exit_code: 0,
                    shown: String::new(),
                }));
            }
            false => return Ok(skipped_with(no_remote_note(branch_ref), err)),
        }
    }
    let named: NamedPush = named_by_settings_awaiting(git, branch_ref, &settings).await?;
    let (remote, targets): (String, Vec<String>) = match named {
        NamedPush::Push {
            remote,
            targets,
        } => (remote, targets),
        // Git matches the branches itself: the plain push of the remote, with no refspec.
        NamedPush::Matching {
            remote,
        } => (remote, Vec::new()),
        NamedPush::Skip(note) => return Ok(skipped_with(note, err)),
    };
    // What:     The push the settings name, and whether it is the one that gives the branch its upstream.
    // Why:      A branch the settings name no upstream for is given one by the push that delivers it,
    //           which is what `--set-upstream` needs; one that has an upstream keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'push', branchRef, upstream, sent: { remote, targets }, setUpstream: upstream === undefined };
    // ```
    return Ok(Planned::Push {
        branch_ref: branch_ref.to_owned(),
        set_upstream: upstream.is_none(),
        upstream,
        sent: Sent {
            remote,
            targets,
        },
    });
}

/// What:
///  Whether the remote-tracking references of `remote` hold `tip`,
///  and the one of the branch's own name is not `tip` itself.
/// Why:
///   A remote that holds the commit needs no new branch for it.
///   The branch of its own name standing at exactly this commit is the exception:
///  that push creates nothing and gives the branch its upstream,
///  which a push that delivered and was tried again relies on.
///   A question Git refuses answers no,
///  so the push runs as it did before this reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refs = await git(['for-each-ref', '--contains=' + tip, '--format=%(objectname) %(refname)', `refs/remotes/${remote}/`]);
/// return refs.length > 0 && !refs.includes(`${tip} refs/remotes/${remote}/${branch}`);
/// ```
async fn remote_holds_it_under_another_name_awaiting(
    git: &PushGit,
    remote: &str,
    branch_ref: &str,
    tip: &str,
) -> Result<bool, SingleFlightError> {
    let Some(branch) = branch_ref.strip_prefix("refs/heads/") else {
        return Ok(false);
    };
    let arguments: Vec<OsString> = [
        String::from("for-each-ref"),
        format!("--contains={tip}"),
        String::from("--format=%(objectname) %(refname)"),
        format!("refs/remotes/{remote}/"),
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let output = run_query_awaiting(git, &arguments).await?;
    if output.code != Some(0) {
        return Ok(false);
    }
    let listed: std::borrow::Cow<'_, str> = String::from_utf8_lossy(output.stdout.as_slice());
    let own: String = format!("{tip} refs/remotes/{remote}/{branch}");
    let lines: Vec<&str> = listed.lines().collect();
    return Ok(!lines.is_empty() && !lines.contains(&own.as_str()));
}

/// What:
///  Whether the branch still names `commit`,
///  awaited by a caller that is itself a task of the runtime.
/// Why:
///   A matching push leaves the refspec to Git,
///  and the one push that would give a branch its upstream names the branch,
///  so both ask the branch what it names now,
///  and the synchronous face asks the same question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const branchNamesThePin = async ({ gitPath, cwd }, branchRef, commit) => (await gitText(gitPath, ['rev-parse', '--verify', '--quiet', `${branchRef}^{commit}`], { cwd })) === commit;
/// ```
async fn branch_names_the_pin_awaiting(
    git: &PushGit,
    branch_ref: &str,
    commit: &str,
) -> Result<bool, SingleFlightError> {
    let asked: String = format!("{branch_ref}^{{commit}}");
    let arguments: Vec<OsString> = ["rev-parse", "--verify", "--quiet", asked.as_str()]
        .iter()
        .map(OsString::from)
        .collect();
    let output = run_query_awaiting(git, &arguments).await?;
    if output.code != Some(0) {
        // The branch names no commit at all, so it does not name this one.
        return Ok(false);
    }
    return Ok(String::from_utf8_lossy(output.stdout.as_slice()).trim() == commit);
}

/// A push with everything decided that is decided before Git sends anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushReady = { pushedRef: string; upstream?: string; sent: Sent; stop: WhereThePushStops; pinned: string; refspec: Refspec };
/// ```
pub(crate) struct PushReady {
    /// The branch the push is of.
    pub(crate) pushed_ref: String,
    /// The remote-tracking reference the branch's pushes update,
    /// and nothing when it has no upstream.
    pub(crate) upstream: Option<String>,
    /// Where the push goes.
    pub(crate) sent: Sent,
    /// What holds the push back,
    /// or nothing.
    pub(crate) stop: WhereThePushStops,
    /// The commit the push may send.
    pub(crate) pinned: String,
    /// The source the refspec names.
    pub(crate) refspec: Refspec,
}

/// What the push of one branch would do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Prepared = { send: PushReady } | { nothing: AutoPushResult } | { alreadyHeld: string };
/// ```
pub(crate) enum Prepared {
    /// Git is run.
    Send(PushReady),
    /// Nothing is sent,
    /// and the result says why;
    /// a skip without words is a branch with no remote to push to.
    Nothing(AutoPushResult),
    /// The named remote already holds the commit under another name,
    /// and the branch has no upstream.
    AlreadyHeld(String),
}

/// What:
///  Everything a push of `branch_ref` decides before Git sends anything.
/// Why:
///   The service's push and the words about a push it cannot make ask the same questions with this code,
///  so the command the words print sends nothing the service would hold back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = await preparePush(git, branchRef, sentUpTo, blocked, undecided, err);
/// ```
pub(crate) async fn prepare_push_awaiting(
    git: &PushGit,
    branch_ref: &str,
    sent_up_to: &str,
    blocked: &[BlockedVerdict],
    undecided: &[String],
    err: &mut (dyn Write + Send),
) -> Result<Prepared, SingleFlightError> {
    let planned: Planned = plan_named_push_awaiting(git, branch_ref, err).await?;
    let (pushed_ref, upstream, sent, set_upstream): (String, Option<String>, Sent, bool) =
        match planned {
            Planned::Skip(result) => return Ok(Prepared::Nothing(result)),
            Planned::Push {
                branch_ref: planned_ref,
                upstream,
                sent,
                set_upstream,
            } => (planned_ref, upstream, sent, set_upstream),
        };
    // A post-commit verdict on the branch's way out decides whether this push may send the branch's tip or only the base below it,
    //  and so does a commit whose own checks still run.
    let stop: WhereThePushStops = where_the_push_stops_awaiting(
        git,
        pushed_ref.as_str(),
        upstream.as_deref(),
        blocked,
        undecided,
    )
    .await;
    let Some(pinned) = source_of(&stop, &sent, sent_up_to) else {
        return Ok(Prepared::Nothing(held_back_result(
            pushed_ref.as_str(),
            &stop,
            err,
        )));
    };
    // What:     A branch with no upstream is not pushed when the push remote already holds, under another name, the commit
    //           this push would send.
    // Why:      A fast-forward of a new branch onto a published commit adds nothing to back up, and pushing it would make a
    //           remote branch of nothing new. The commit asked about is the one sent: a verdict can pin the push below the
    //           branch's tip, to a commit the remote has while the tip is one it has not. Such a push stays held back and is
    //           tried again; one nothing holds back is skipped without a word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (setUpstream && await heldOnlyElsewhere(git, remote, branch, pinned)) return stop === nothing ? skipWithoutAWord() : heldBack(stop);
    // ```
    if set_upstream
        && remote_holds_it_under_another_name_awaiting(
            git,
            sent.remote.as_str(),
            pushed_ref.as_str(),
            pinned.as_str(),
        )
        .await?
    {
        debug(
            TAG,
            format!("{} already holds {pinned}; skipping auto-push of {pushed_ref}", sent.remote)
                .as_str(),
        );
        return Ok(match stop {
            WhereThePushStops::Nothing => Prepared::AlreadyHeld(sent.remote),
            _ => Prepared::Nothing(held_back_result(pushed_ref.as_str(), &stop, err)),
        });
    }
    // Two pushes ask the branch what it names now: a matching one, which leaves the refspec to Git, and the one that would give
    //  the branch its upstream, because Git sets an upstream only from a refspec that names a branch (measured with Git 2.56.0:
    //  `git push --set-upstream origin <commit>:refs/heads/new` delivers the commit and leaves `branch.new.merge` unset).
    //  Both may name the branch only while it still names the commit this push may send.
    let names_the_pin: bool = match sent.targets.is_empty() || set_upstream {
        true => branch_names_the_pin_awaiting(git, pushed_ref.as_str(), pinned.as_str()).await?,
        false => false,
    };
    // A matching push names no refspec at all, so Git resolves the branch itself and sends whatever it names by then: a commit that
    //  landed after the reading has no verdict in it, and its own gate may still keep it local. Nothing is sent while the branch has
    //  moved past the commit this push may send, and the retry plan tries the branch again.
    if sent.targets.is_empty() && !names_the_pin {
        return Ok(Prepared::Nothing(moved_past_the_pin(
            pushed_ref.as_str(),
            err,
        )));
    }
    let refspec: Refspec = refspec_of(pinned.as_str(), pushed_ref.as_str(), names_the_pin);
    return Ok(Prepared::Send(PushReady {
        pushed_ref,
        upstream,
        sent,
        stop,
        pinned,
        refspec,
    }));
}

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
) -> Result<AutoPushResult, SingleFlightError> {
    let PushReady {
        pushed_ref,
        upstream,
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
        && let Some(of) = pushed_tracking_ref(upstream.as_deref(), &sent, pushed_ref.as_str())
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
        attempt = reconcile_divergent_push_awaiting(git, &pushed_ref, sent_up_to, attempt).await?;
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
        git, branch_ref, sent_up_to, blocked, undecided, err,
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
