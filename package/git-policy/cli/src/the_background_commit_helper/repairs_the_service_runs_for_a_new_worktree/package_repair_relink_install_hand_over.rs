//! What:
//!  Write one new worktree's install record and wake its commit service.
//! Why:
//!  The add returns after the record and the wake without waiting for a claim or running any repair;
//!  the service hands the folder to chromapm once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record = queueAndWakeInstall(realGit, commonDir, destination, entry, start);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    Enqueued,
    enqueue,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake_and_answer;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::route_from_environment;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_commit_input_notes_and_embedded_commit::managed_client_config;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_claim::pending_record;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::item_of;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HAND_OVER_GREETING_WAIT;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::Reach;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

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
pub(super) fn wake_the_service(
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
