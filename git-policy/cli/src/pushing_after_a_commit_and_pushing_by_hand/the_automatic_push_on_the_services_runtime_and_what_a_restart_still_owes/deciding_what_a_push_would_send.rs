//! What:
//!  Everything a push of one branch decides before Git sends anything:
//!  where the settings send it,
//!  what holds it back,
//!  whether the remote already holds the commit,
//!  and the refspec that is left.
//! Why:
//!  The service's push and the words about a push the service cannot make ask these questions with one code,
//!  so the two cannot answer differently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const prepared = await preparePush(git, branchRef, sentUpTo, blocked, undecided, err);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::pushing_a_landed_commit::{
    AutoPushOutcome,
    AutoPushResult,
    Planned,
    Refspec,
    Sent,
    TAG,
    held_back_result,
    moved_past_the_pin,
    refspec_of,
    skipped_with,
    source_of,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::where_a_plain_push_would_send_a_branch::{
    named_by_settings_awaiting,
    no_remote_note,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_by_push_default::tracking_ref_of_push;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::NamedPush;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::{
    names_a_remote,
    read_push_settings_awaiting,
    upstream_of,
};
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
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
///   Both the upstream the branch's pushes follow and the destination come from that one reading,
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
    // What:     The remote-tracking reference of the branch the service pushes to, which is where publication is asked.
    // Why:      A branch following another name is pushed under its own name, and its tracked upstream is not that branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destinationTrackingRef = trackingRefOfPush(branchRef, settings);
    // ```
    let destination_tracking_ref: Option<String> = tracking_ref_of_push(branch_ref, &settings);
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
        destination_tracking_ref,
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
/// type PushReady = { pushedRef: string; upstream?: string; destinationTrackingRef?: string; sent: Sent; stop: WhereThePushStops; pinned: string; refspec: Refspec };
/// ```
pub(crate) struct PushReady {
    /// The branch the push is of.
    pub(crate) pushed_ref: String,
    /// The remote-tracking reference the branch's pushes follow,
    /// and nothing when it has no upstream.
    pub(crate) upstream: Option<String>,
    /// The remote-tracking reference of the push destination,
    /// and nothing when the branch has no upstream.
    pub(crate) destination_tracking_ref: Option<String>,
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
    let (pushed_ref, upstream, destination_tracking_ref, sent, set_upstream): (
        String,
        Option<String>,
        Option<String>,
        Sent,
        bool,
    ) = match planned {
        Planned::Skip(result) => return Ok(Prepared::Nothing(result)),
        Planned::Push {
            branch_ref: planned_ref,
            upstream,
            destination_tracking_ref,
            sent,
            set_upstream,
        } => (
            planned_ref,
            upstream,
            destination_tracking_ref,
            sent,
            set_upstream,
        ),
    };
    // A post-commit verdict on the branch's way out decides whether this push may send the branch's tip or only the base below it,
    //  and so does a commit whose own checks still run.
    let stop: WhereThePushStops = where_the_push_stops_awaiting(
        git,
        pushed_ref.as_str(),
        destination_tracking_ref.as_deref(),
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
            format!(
                "{} already holds {pinned}; skipping auto-push of {pushed_ref}",
                sent.remote
            )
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
        destination_tracking_ref,
        sent,
        stop,
        pinned,
        refspec,
    }));
}
