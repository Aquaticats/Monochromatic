//! What:
//!  The relink hand-over on the runtime:
//!  writing its record and waking the service as a job of the blocking pool,
//!  waiting for the service to claim the record on the runtime's timer,
//!  and finishing the record as a job of the blocking pool.
//! Why:
//!   The add's task must never hold a worker with a sleeping clock or a storage call,
//!  and the record is the add's own when no service claims it.
//!  The answer is the hand-over's outcome in the shapes the public facade maps to the record and the add's own run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = await handOverToTheServiceAwaiting({ realGit, commonDir, destination, entry, start });
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_commit_input_notes_and_embedded_commit::managed_client_config;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::route_from_environment;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    Enqueued,
    enqueue,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::item_of;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake_and_answer;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_claim::{
    Answer,
    HeldRelinkClaim,
    QueuedBack,
    claim_of_a_service_that_ended,
    pending_record,
    the_service_claimed,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    HAND_OVER_GREETING_WAIT,
    RELINK_CLAIM_WAIT,
};
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::Reach;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// Tag used for diagnostics from this module.
const TAG: &str = "packageRepairRelink";

/// The state one prepare job gets.
type TheHandOver = (
    PathBuf,
    PathBuf,
    PathBuf,
    RelinkEntry,
    Result<PathBuf, String>,
);

/// The state of a hand-over waiting for the service's claim.
type WaitForClaim = (PathBuf, String, Bind, PathBuf);

/// The state of a hand-over the service declined.
type ServiceDeclined = (PathBuf, String, PathBuf, String);

/// The state one finish job gets after the service claimed the record.
type ClaimedHandOver = (PathBuf, String, Bind, PathBuf);

/// The state one finish job gets when the add takes the work itself.
type DeclinedHandOver = (PathBuf, String, PathBuf, String);

/// What:
///  Write a new worktree's record and wake the service,
///  without waiting for its claim and without running any repair here.
/// Why:
///  The add returns after the record and the wake;
///  the service hands the folder to chromapm once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = queueAndWakeInstall(realGit, commonDir, destination, entry, start); // { workDir, id }
/// ```
pub(super) fn queue_and_wake_install(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    start: &Result<PathBuf, String>,
) -> Result<(PathBuf, String), String> {
    let reach: Reach<'_> = session_reach();
    return queue_and_wake_install_with(real_git, common_dir, destination, entry, start, &reach);
}

/// What:
///  Write a new worktree's record and wake the service through the reach a caller injected.
/// Why:
///  A control reaches no service and no session bus,
///  and reads the order of the one start and the wake without a real session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = queueAndWakeInstallWith(realGit, commonDir, destination, entry, start, reach); // { workDir, id }
/// ```
pub(super) fn queue_and_wake_install_with(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    start: &Result<PathBuf, String>,
    reach: &Reach<'_>,
) -> Result<(PathBuf, String), String> {
    let item: WorkItem = item_of(common_dir, destination, entry, start)?;
    let work_dir: PathBuf = work_directory(common_dir);
    let id: String = item.id();
    match enqueue(work_dir.as_path(), &item)? {
        Enqueued::Added => {}
        Enqueued::Known => {
            if !pending_record(work_dir.as_path(), id.as_str()).exists() {
                return Err(format!(
                    "the record {id} of this install was already taken by a service, which holds it"
                ));
            }
            return Ok((work_dir, id));
        }
    }
    let Some(route) = (reach.router)(real_git, common_dir) else {
        return Err(String::from(
            "no commit service can be started from this session",
        ));
    };
    let crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::Route {
        address,
        host,
    } = route;
    let reached: Result<(), String> = match host.as_ref() {
        Some(setup) => match (reach.starter)(setup) {
            Ok(()) => wake_the_service(address.clone(), Some(setup), common_dir, reach.start_wait),
            Err(failure) => Err(render(&failure)),
        },
        None => wake_the_service(address.clone(), None, common_dir, reach.start_wait),
    };
    return match reached {
        Ok(()) => Ok((work_dir, id)),
        Err(reason) => Err(reason),
    };
}

/// What:
///  The reach this session has to its commit service.
/// Why:
///  One value names the route finder,
///  the starter and the greeting wait for every hand-over of an add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reach = { router: routeFromEnvironment, starter: startTheServerOf, startWait: HAND_OVER_GREETING_WAIT };
/// ```
pub(super) fn session_reach() -> Reach<'static> {
    return Reach {
        router: &route_from_environment,
        starter: &crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start_the_server_of,
        start_wait: HAND_OVER_GREETING_WAIT,
    };
}

/// What:
///  What the caller does when a service read the wake and did not claim the record within the wait.
/// Why:
///  The add runs the tools itself when no service claimed its record,
///  while a merge leaves the record queued for the service that read the wake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhenTheServiceDoesNotClaim = 'this-command-relinks' | 'the-service-relinks-later';
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WhenTheServiceDoesNotClaim {
    /// This command claims the record and runs the relink's tools itself.
    ThisCommandRelinks,
    /// The record stays queued for the service,
    /// which read the wake and is busy.
    TheServiceRelinksLater,
}

/// What the record and the wake left for the runtime to act on.
enum Prepared {
    /// The hand-over has its answer already.
    Finished(Answer),
    /// A service read the wake line,
    /// so the add waits for it to claim the record.
    WaitForClaim(WaitForClaim),
    /// No service took the record.
    Declined(ServiceDeclined),
}

/// What:
///  Write the record and wake the service with the reach a caller injected.
/// Why:
///   A control reaches no service and no session bus,
///  and its wait runs inside the runtime so the timer can end it.
///
pub(super) fn hand_over_with(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    reach: &Reach<'_>,
    start: &Result<PathBuf, String>,
    when_the_service_does_not_claim: WhenTheServiceDoesNotClaim,
) -> Answer {
    let prepared: Prepared =
        prepare_the_hand_over(real_git, common_dir, destination, entry, reach, start);
    return match prepared {
        Prepared::Finished(answer) => answer,
        other => match run_on_runtime(finish_after_prepare(other, when_the_service_does_not_claim))
        {
            Ok(answer) => answer,
            Err(refusal) => Answer::NotWritten(format!("{refusal}")),
        },
    };
}

/// What:
///  The add's hand-over as a wait of the runtime.
/// Why:
///   Every storage and socket step is a job of the blocking pool,
///  and the wait for the claim sleeps on the runtime's timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function handOverToTheServiceAwaiting(realGit, commonDir, destination, entry, start) { ... }
/// ```
pub(super) async fn hand_over_to_the_service_awaiting(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    start: &Result<PathBuf, String>,
    when_the_service_does_not_claim: WhenTheServiceDoesNotClaim,
) -> Answer {
    let state: TheHandOver = (
        real_git.to_path_buf(),
        common_dir.to_path_buf(),
        destination.to_path_buf(),
        entry.clone(),
        start.clone(),
    );
    let prepared: Prepared = match run_a_job_or_in_turn(state, hand_over_prepare_in_a_job).await {
        Ok(prepared) => prepared,
        Err(refusal) => return Answer::NotWritten(format!("{refusal}")),
    };
    return finish_after_prepare(prepared, when_the_service_does_not_claim).await;
}

/// What:
///  Prepare one hand-over:
///  write its record and wake the service that runs it.
/// Why:
///   The record is written first,
///  so a wake that cannot reach the service leaves the work named rather than lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareTheHandOver(realGit, commonDir, destination, entry, reach, start): Prepared
/// ```
fn prepare_the_hand_over(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    reach: &Reach<'_>,
    start: &Result<PathBuf, String>,
) -> Prepared {
    let item: WorkItem = match item_of(common_dir, destination, entry, start) {
        Ok(item) => item,
        Err(reason) => return Prepared::Finished(Answer::NotWritten(reason)),
    };
    let work_dir: PathBuf = work_directory(common_dir);
    let id: String = item.id();
    match enqueue(work_dir.as_path(), &item) {
        Ok(Enqueued::Added) => {}
        Ok(Enqueued::Known) => {
            // The id says this add's own record is already queued: the moment is part of the name, so no earlier add's
            //  record answers for this one. A record of this add that is not pending any more was claimed by a service,
            //  which knows what became of it.
            let answer: Answer = if pending_record(work_dir.as_path(), id.as_str()).exists() {
                Answer::Held(work_dir, id)
            } else {
                Answer::AlreadyWithAService {
                    reason: format!(
                        "the record {id} of this relink was already taken by a service, which holds it"
                    ),
                    work_dir,
                    id,
                }
            };
            return Prepared::Finished(answer);
        }
        Err(reason) => {
            debug(
                TAG,
                format!("the work item could not be written: {reason}").as_str(),
            );
            return Prepared::Finished(Answer::NotWritten(format!(
                "the work item could not be written: {reason}"
            )));
        }
    }
    let route = match (reach.router)(real_git, common_dir) {
        None => {
            return Prepared::Declined((
                work_dir,
                id,
                destination.to_path_buf(),
                String::from("no commit service can be started from this session"),
            ));
        }
        Some(route) => route,
    };
    let crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::Route {
        address,
        host,
    } = route;
    let reached: Result<(), String> = match host.as_ref() {
        Some(setup) => match (reach.starter)(setup) {
            Ok(()) => wake_the_service(address.clone(), Some(setup), common_dir, reach.start_wait),
            Err(failure) => Err(render(&failure)),
        },
        None => wake_the_service(address.clone(), None, common_dir, reach.start_wait),
    };
    return match reached {
        // A service read the line; the record is the service's only once that service claimed it,
        //  because a service that read the line and ended without claiming it took nothing.
        Ok(()) => Prepared::WaitForClaim((work_dir, id, address, destination.to_path_buf())),
        Err(reason) => Prepared::Declined((work_dir, id, destination.to_path_buf(), reason)),
    };
}

/// What:
///  Finish a prepared hand-over:
///  wait for a service to claim the record,
///  or take the record back when no service holds it.
/// Why:
///   The wait on the service's claim is a wait of the runtime,
///  and each step that reads or moves the record is a job of the blocking pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function finishAfterPrepare(prepared) { ... }
/// ```
async fn finish_after_prepare(
    prepared: Prepared,
    when_the_service_does_not_claim: WhenTheServiceDoesNotClaim,
) -> Answer {
    return match prepared {
        Prepared::Finished(answer) => answer,
        Prepared::WaitForClaim((work_dir, id, address, destination)) => {
            if the_service_claimed(&work_dir, id.as_str(), RELINK_CLAIM_WAIT).await {
                let state: ClaimedHandOver = (work_dir, id, address, destination);
                return match run_a_job_or_in_turn(state, finish_claimed_in_a_job).await {
                    Ok(answer) => answer,
                    Err(refusal) => Answer::NotWritten(format!("{refusal}")),
                };
            }
            let reason: String = format!(
                "the commit service read the wake and did not claim the record {id} within {RELINK_CLAIM_WAIT:?}"
            );
            if when_the_service_does_not_claim == WhenTheServiceDoesNotClaim::TheServiceRelinksLater
            {
                return Answer::QueuedForTheService {
                    work_dir,
                    id,
                    reason,
                };
            }
            let state: DeclinedHandOver = (work_dir, id, destination, reason);
            return match run_a_job_or_in_turn(state, own_after_declined_in_a_job).await {
                Ok(answer) => answer,
                Err(refusal) => Answer::NotWritten(format!("{refusal}")),
            };
        }
        Prepared::Declined((work_dir, id, destination, reason)) => {
            let state: DeclinedHandOver = (work_dir, id, destination, reason);
            return match run_a_job_or_in_turn(state, own_after_declined_in_a_job).await {
                Ok(answer) => answer,
                Err(refusal) => Answer::NotWritten(format!("{refusal}")),
            };
        }
    };
}

/// The prepare of an add's hand-over,
/// as a job of the blocking pool.
fn hand_over_prepare_in_a_job(state: TheHandOver) -> Prepared {
    let (real_git, common_dir, destination, entry, start): TheHandOver = state;
    let reach: Reach<'_> = session_reach();
    return prepare_the_hand_over(
        real_git.as_path(),
        common_dir.as_path(),
        destination.as_path(),
        &entry,
        &reach,
        &start,
    );
}

/// What:
///  The finish of a hand-over the service claimed,
///  as a job of the blocking pool.
/// Why:
///   A service that claimed the record and then ended did not keep it,
///  and a claim it still holds is the service's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finishClaimed = (claimedHandOver) => { ... };
/// ```
fn finish_claimed_in_a_job(state: ClaimedHandOver) -> Answer {
    let (work_dir, id, address, destination): ClaimedHandOver = state;
    if let Some(claim) = claim_of_a_service_that_ended(work_dir.as_path(), id.as_str(), &address) {
        return Answer::Stays(
            format!(
                "the commit service claimed the record {id} and ended before relinking the worktree"
            ),
            Some(QueuedBack::Claim(claim.kept_fresh())),
        );
    }
    if !pending_record(work_dir.as_path(), id.as_str()).exists() {
        return Answer::Held(work_dir, id);
    }
    let reason: String = format!(
        "the commit service claimed the record {id} and ended before relinking the worktree"
    );
    return own_after_declined(work_dir, id, destination, reason);
}

/// The finish of a hand-over the service declined,
/// as a job of the blocking pool.
fn own_after_declined_in_a_job(state: DeclinedHandOver) -> Answer {
    let (work_dir, id, destination, reason): DeclinedHandOver = state;
    return own_after_declined(work_dir, id, destination, reason);
}

/// What:
///  Take the record back for the add's own run,
///  or answer the record another party holds.
/// Why:
///   The record stays queued until the add's own run has finished:
///  a record taken back first would leave nothing for a service to recover the repair from after a kill,
///  and a record left queued only names a path the proof above confines to the worktree the record was written for.
///  Whoever relinks the worktree takes the record first,
///  so the service and this command cannot both run the tools;
///  a record another party claimed meanwhile is that party's work and this command starts nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownAfterDeclined = (workDir, id, destination, reason) => { ... };
/// ```
fn own_after_declined(
    work_dir: PathBuf,
    id: String,
    destination: PathBuf,
    reason: String,
) -> Answer {
    debug(
        TAG,
        format!(
            "{}: no service took the relink ({reason})",
            destination.display()
        )
        .as_str(),
    );
    return match HeldRelinkClaim::take(work_dir.as_path(), id.as_str()) {
        Some(claim) => Answer::Stays(reason, Some(QueuedBack::Claim(claim.kept_fresh()))),
        None => {
            if pending_record(work_dir.as_path(), id.as_str()).exists() {
                Answer::Stays(reason, Some(QueuedBack::Pending(work_dir, id)))
            } else {
                Answer::Held(work_dir, id)
            }
        }
    };
}

/// What:
///  Tell the service at `address` that the repository has work to drain,
///  waiting `start_wait` for its greeting and no longer than that for a start.
/// Why:
///   The wake's lines are not the add's:
/// it says once what became of the relinking,
/// so the client's output is dropped here,
/// and the wait is the reach's,
/// which a control sets short enough that a service which never answers cannot hold it.
/// The record is written before this wake,
/// so the bound is the hand-over's own greeting wait and never the commit's start wait:
/// a greeting that does not come within it means this command does the relinking itself
/// (`wait_ceilings.rs`,
/// `HAND_OVER_GREETING_WAIT`),
/// and the ceiling moves with it so no other bound lengthens the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wakeTheService = (address, commonDir, startWait) => { const config = { ...managedClientConfig(address), startWait, startCeiling: startWait }; wake(config, commonDir, undefined, silent) };
/// ```
fn wake_the_service(
    address: Bind,
    host: Option<&ServiceHost>,
    common_dir: &Path,
    start_wait: Duration,
) -> Result<(), String> {
    let config: ClientConfig = ClientConfig {
        start_wait,
        start_ceiling: start_wait,
        ..managed_client_config(address, host)
    };
    let mut silent: std::io::Sink = std::io::sink();
    let woken: Woken =
        wake_and_answer(&config, common_dir, None, &[], &mut silent).map_err(render_failure)?;
    // The record stays queued, so this answer is what the add relinks the worktree on.
    return if woken.holds_the_work() {
        Ok(())
    } else {
        Err(woken.why_nothing_took_it())
    };
}

/// What:
///  The words a client failure is reported with.
/// Why:
///   The wake's failure is the person's,
/// and a named function stands where a closure that only forwarded its argument stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renderFailure = (failure) => render(failure);
/// ```
fn render_failure(failure: ClientFailure) -> String {
    return render(&failure);
}

/// The client configuration type the wake takes,
/// named here so the import list stays one word per line.
type ClientConfig = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig;
