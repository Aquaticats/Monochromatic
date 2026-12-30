//! What:
//!  Hand the look at a new worktree's remaining Cargo workspaces to the commit service,
//!  and say whether a service took the record.
//! Why:
//!   The look is an ordinary prewarm-kind queue record whose payload is a look request;
//!  it is written before the wake and a service holds the work only once it claimed the record.
//!  When no service takes it,
//!  the add makes the look itself before it answers,
//!  as the relink does,
//!  and the record stays until that own run finished so a later service pass still finds it after a kill.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = await handTheLookOver(request, manifestDirectories, steps);
//! ```

/// Import the runner that does a blocking job on the pool or in this turn.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
/// Import the debug log line written for a record that could not be written.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Import the client config and the two calls that wake one repository's service.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_commit_input_notes_and_embedded_commit::managed_client_config;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake_and_answer;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::route_from_environment;
/// Import the queue calls that write and wake a record.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    Enqueued,
    enqueue,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
/// Import the wake failure type and the route fields.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
/// Import the prewarm record constructor.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::item_of_payload;
/// Import the look answer functions shared with the claim check.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_cargo_look_answer::{
    ClaimedCheck,
    ClaimedOutcome,
    LookClaim,
    check_claimed,
    held_finding,
    own_after_declined,
    the_look_claimed,
};
/// Import the look request and its encoder.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_look_request::CargoLookRequest;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_look_request::encode as encode_look;
/// Import what a repair reads,
/// measures and answers.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairRequest;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::WhatTheCargoLookCameTo;
/// Import the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the clock and the greeting wait.
use std::time::{
    Duration,
    Instant,
};
/// Import the greeting wait the wake uses.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    HAND_OVER_GREETING_WAIT,
    RELINK_CLAIM_WAIT,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "packageRepairCargoLook";

/// What:
///  The state one prepare job receives:
///  the real Git,
///  the common directory,
///  the worktree,
///  the look,
///  and the add's start directory.
/// Why:
///  The blocking job owns what it reads so the runtime task doing the wait borrows nothing across it.
type TheHandOver = (PathBuf, PathBuf, PathBuf, CargoLookRequest);

/// What:
///  What the prepare job left:
///  the service read the wake and this add waits for a claim,
///  or the hand-over already ended.
/// Why:
///   Only a wake the service read makes the claim wait needed;
///  every other answer is one this add handles at once.
enum Prepared {
    /// The service read the wake,
    /// so this add waits for the record's claim under the address it woke.
    WaitForClaim {
        /// The work directory of the queue.
        work_dir: PathBuf,
        /// The record's id.
        id: String,
        /// The address the service was woken at.
        address: Bind,
        /// The worktree the record names.
        destination: PathBuf,
    },
    /// No service took the record,
    /// or no record was written at all.
    Handled(WhatTheCargoLookCameTo),
}

/// What:
///  Do the prepare of one look hand-over in a blocking job:
///  write the record,
///  wake the service,
///  and say what the wait does next.
/// Why:
///   The record write and the wake are storage and socket waits,
///  so they run off the task that drives the repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareInAJob([realGit, commonDir, destination, look, start]) { const item = itemOfPayload(...); enqueue(...); const route = routeFromEnvironment(realGit, commonDir); if (!route) return declined(...); ... wake ... }
/// ```
fn prepare_in_a_job((real_git, common_dir, destination, look): TheHandOver) -> Prepared {
    let payload: String = match encode_look(&look) {
        Ok(encoded) => encoded,
        Err(reason) => {
            return Prepared::Handled(WhatTheCargoLookCameTo::NotHeld {
                reason,
                queued: None,
            });
        }
    };
    let work_dir: PathBuf = work_directory(common_dir.as_path());
    let item: WorkItem = item_of_payload(common_dir.as_path(), destination.as_path(), payload);
    let id: String = item.id();
    match enqueue(work_dir.as_path(), &item) {
        Ok(Enqueued::Added | Enqueued::Known) => {}
        Err(reason) => {
            debug(
                TAG,
                format!("the work item could not be written: {reason}").as_str(),
            );
            return Prepared::Handled(WhatTheCargoLookCameTo::NotHeld {
                reason: format!("the work item could not be written: {reason}"),
                queued: None,
            });
        }
    }
    let Some(route) = route_from_environment(real_git.as_path(), common_dir.as_path()) else {
        return declined(
            work_dir,
            id,
            destination,
            String::from("no commit service can be started from this session"),
            0,
        );
    };
    let crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::Route {
        address,
        host,
    } = route;
    let reached: Result<(), String> = match host.as_ref() {
        Some(setup) => match crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start_the_server_of(setup) {
            Ok(()) => wake_the_service(address.clone(), Some(setup), common_dir.as_path(), HAND_OVER_GREETING_WAIT),
            Err(failure) => Err(render(&failure)),
        },
        None => wake_the_service(address.clone(), None, common_dir.as_path(), HAND_OVER_GREETING_WAIT),
    };
    return match reached {
        Ok(()) => Prepared::WaitForClaim {
            work_dir,
            id,
            address,
            destination,
        },
        Err(reason) => declined(work_dir, id, destination, reason, 0),
    };
}

/// What:
///  Decline a hand-over with the record still queued.
/// Why:
///   The add tries to take the record itself before it looks,
///  and a record another party took first is that party's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const declined = (workDir, id, destination, reason, millis) => Prepared::Handled(ownAfterDeclined(workDir, id, destination, reason, millis));
/// ```
fn declined(
    work_dir: PathBuf,
    id: String,
    destination: PathBuf,
    reason: String,
    millis: u128,
) -> Prepared {
    return Prepared::Handled(own_after_declined(
        work_dir,
        id,
        destination,
        reason,
        millis,
    ));
}

/// What:
///  Tell the service at `address` that the repository has work to drain,
///  waiting its greeting no longer than `start_wait`.
/// Why:
///   The record is written before this wake,
///  and a service that reads nothing takes nothing,
///  so this add makes the look itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wakeTheService(address, host, commonDir, startWait) { const config = { ...managedClientConfig(address, host), startWait, startCeiling: startWait }; const woken = wakeAndAnswer(config, commonDir, undefined, [], sink); return woken.holdsTheWork() ? ok() : err(woken.whyNothingTookIt()); }
/// ```
fn wake_the_service(
    address: Bind,
    host: Option<&ServiceHost>,
    common_dir: &Path,
    start_wait: Duration,
) -> Result<(), String> {
    let config: crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig =
        crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig {
            start_wait,
            start_ceiling: start_wait,
            ..managed_client_config(address, host)
        };
    let mut silent: std::io::Sink = std::io::sink();
    let woken: Woken =
        wake_and_answer(&config, common_dir, None, &[], &mut silent).map_err(render_failure)?;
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
///  and a named function keeps the mapping in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renderFailure = (failure) => render(failure);
/// ```
fn render_failure(failure: ClientFailure) -> String {
    return render(&failure);
}

/// What:
///  Hand the look at some manifest directories to the commit service,
///  timed as the step `cargoLookHandOver`,
///  and say whether the add makes that look itself.
/// Why:
///   A service that claims the record makes the look after the add answers;
///  any other answer leaves the lookup to the add before it answers,
///  and the record is settled or removed after that run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function handTheLookOver(request, manifestDirectories, steps): Promise<WhatTheCargoLookCameTo> { const began = now(); const prepared = await prepareInAJob(...); ...; steps.note('cargoLookHandOver', now() - began); return answer; }
/// ```
pub(crate) async fn hand_the_look_over(
    request: &RepairRequest<'_>,
    manifest_directories: &[PathBuf],
    steps: &StepTimesMeasured,
) -> WhatTheCargoLookCameTo {
    let began: Instant = Instant::now();
    let common_directory: PathBuf = match request.common_directory.named().await {
        Ok(found) => found,
        Err(reason) => {
            steps.note("cargoLookHandOver", began.elapsed());
            return WhatTheCargoLookCameTo::NotHeld {
                reason,
                queued: None,
            };
        }
    };
    let look: CargoLookRequest = CargoLookRequest {
        source: request.source.to_path_buf(),
        manifest_directories: manifest_directories.to_vec(),
    };
    let state: TheHandOver = (
        request.git_program.to_path_buf(),
        common_directory,
        request.destination.to_path_buf(),
        look,
    );
    let prepared: Prepared = match run_a_job_or_in_turn(state, prepare_in_a_job).await {
        Ok(found) => found,
        Err(refusal) => {
            steps.note("cargoLookHandOver", began.elapsed());
            return WhatTheCargoLookCameTo::NotHeld {
                reason: format!("the hand-over could not run ({refusal})"),
                queued: None,
            };
        }
    };
    let answer: WhatTheCargoLookCameTo = match prepared {
        Prepared::Handled(answer) => answer,
        Prepared::WaitForClaim {
            work_dir,
            id,
            address,
            destination,
        } => match the_look_claimed(work_dir.as_path(), id.as_str(), &address, RELINK_CLAIM_WAIT)
            .await
        {
            LookClaim::Claimed => {
                let millis: u128 = began.elapsed().as_millis();
                let claimed_state: ClaimedCheck = (work_dir, id, address, destination, millis);
                match run_a_job_or_in_turn(claimed_state, check_claimed).await {
                    Ok(ClaimedOutcome::Held(answer)) => answer,
                    Ok(ClaimedOutcome::NotHeld(answer)) => answer,
                    Err(refusal) => WhatTheCargoLookCameTo::NotHeld {
                        reason: format!("the claimed record could not be checked ({refusal})"),
                        queued: None,
                    },
                }
            }
            LookClaim::WaitingBehindRelink => {
                let millis: u128 = began.elapsed().as_millis();
                WhatTheCargoLookCameTo::Held(held_finding(
                    millis,
                    destination.as_path(),
                    work_dir.as_path(),
                    id.as_str(),
                ))
            }
            LookClaim::NotClaimed => {
                let reason: String = format!(
                    "the commit service read the wake and did not claim the record {id} within {RELINK_CLAIM_WAIT:?}"
                );
                let millis: u128 = began.elapsed().as_millis();
                own_after_declined(work_dir, id, destination, reason, millis)
            }
        },
    };
    steps.note("cargoLookHandOver", began.elapsed());
    return answer;
}

/// Controls of the look hand-over stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_cargo_look_hand_over_tests.rs"]
mod tests;
