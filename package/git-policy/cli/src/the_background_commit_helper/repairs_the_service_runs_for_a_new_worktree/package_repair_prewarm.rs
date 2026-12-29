//! What:
//!  Hand the filling of a new worktree's Cargo build directories to the commit service instead of
//!  waiting for it inside the add.
//! Why:
//!  Cargo keys its build directory by the workspace's path,
//! so a new worktree starts with none of the dependency builds its source checkout already has.
//! The repair therefore cloned the source's build directory and then cleaned the worktree's own
//!  crates out of the copy.
//! That clone is the heaviest step of the repair:
//! a traced `git worktree add` on 2026-11-10 spent 111 s of its 160 s repair phase inside one
//!  workspace's clone (`strace -f` of the installed wrapper,
//! `doc/planning/cli-git-worktree-add-package-repair.md`).
//! The clone only ever fills a directory the worktree does not have yet,
// so it can happen after the add returns:
//! the record names each workspace's source directory,
//! its destination and its members,
//! and the service clones into a staging directory,
//! cleans the staging directory,
//! and publishes it under the destination's name with a rename that never replaces.
//! A worktree whose first build got there first keeps its own build directory,
//! and the staging directory is dropped:
//! the prewarm only ever adds state a build would otherwise compile.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! handOverPrewarm({ realGit, commonDir, destination, entries, notices }); // enqueue one `prewarm` item, wake the service
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_commit_input_notes_and_embedded_commit::managed_client_config;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::route_from_environment;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
/// Import the entry one workspace's filling is asked for,
/// and the text a record carries its entries in,
/// which the library the split gives the repair owns.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::{
    PrewarmEntry,
    encode,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HAND_OVER_GREETING_WAIT;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::Reach;

use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "packageRepairPrewarm";

/// The reference a prewarm record carries.
/// It names no branch:
/// the record is about a directory,
/// and a Git reference is only what the queue's record format asks every kind for.
pub const PREWARM_REFERENCE: &str = "refs/monochromatic/cargo-prewarm";

/// What:
///  The record's object name for one hand-over:
/// a digest of the worktree's path and the moment the add asked for the filling.
/// Why:
///   A work item's id is its idempotency key,
/// and the queue answers an id it already knows as known in every state.
/// With the path alone,
/// a worktree removed and added again at the same path would be answered by the earlier record,
/// and a filling that failed could never be asked for again.
/// The moment tells two hand-overs of one path apart,
/// and the path keeps two worktrees apart.
/// The moment comes from `now_iso_never_the_same_twice`,
/// so two hand-overs the millisecond clock cannot tell apart still get names of their own:
/// a moment written again would name the second record as the first one,
/// and its filling would never run.
/// Forty hexadecimal digits is what a work item's object name must be,
/// and a SHA-256 slice is cheap to compute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const objectNameOf = (destination, queuedAt) => sha256(utf8(`${destination}\n${queuedAt}`)).toString('hex').slice(0, 40);
/// ```
pub fn object_name_of(
    destination: &Path,
    queued_at: &str,
) -> String {
    let mut text: Vec<u8> = Vec::new();
    text.extend_from_slice(destination.as_os_str().as_bytes());
    text.push(b'\n');
    text.extend_from_slice(queued_at.as_bytes());
    let digest: [u8; 32] = crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(text.as_slice());
    return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(&digest[..20]);
}

/// What:
///  The record a worktree's prewarm is queued as.
/// Why:
///   The producer and its controls both write exactly this,
/// so a control can compare a record without reaching a service.
/// The stamp is read once and is both the record's `created` and part of its object name,
/// so a control can tell which record it is looking at from the record alone,
/// and it is a stamp this process has not written before,
/// so two hand-overs of one path asked for in one millisecond still get records of their own
/// (`iso_time.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const itemOf = ({ context, commonDir, destination, entries }) => { const created = nowISONeverTheSameTwice(); return { kind: 'prewarm', repository: destination, gitDir: commonDir, ref: PREWARM_REFERENCE, oid: objectNameOf(destination, created), parent: encode(entries), created, tries: 0 }; };
/// ```
pub fn item_of(
    common_dir: &Path,
    destination: &Path,
    entries: &[PrewarmEntry],
) -> Result<WorkItem, String> {
    return Ok(item_of_payload(common_dir, destination, encode(entries)?));
}

/// What:
///  A prewarm-kind record whose payload is already encoded,
///  either a list of fill entries or a Cargo look request.
/// Why:
///   The filling and the later Cargo look travel in the same kind of queue record,
///  and both need the one moment-based object name so two records of one worktree never collide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const itemOfPayload = (commonDir, destination, payload) => { const created = nowISONeverTheSameTwice(); return { kind: 'prewarm', repository: destination, gitDir: commonDir, ref: PREWARM_REFERENCE, oid: objectNameOf(destination, created), parent: payload, created, tries: 0, transport: false }; };
/// ```
pub(crate) fn item_of_payload(
    common_dir: &Path,
    destination: &Path,
    payload: String,
) -> WorkItem {
    let created: String = now_iso_never_the_same_twice();
    return WorkItem {
        kind: WorkKind::Prewarm,
        repository: destination.to_path_buf(),
        git_dir: common_dir.to_path_buf(),
        branch_ref: String::from(PREWARM_REFERENCE),
        oid: object_name_of(destination, created.as_str()),
        parent: payload,
        created,
        tries: 0,
        transport: false,
    };
}

/// What:
///  Which side of the queue write failed and what that step reported.
/// Why:
///   A failed wake leaves a record the service can still claim.
///   A failed write leaves no confirmed work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PrewarmProblem = { kind: 'write' | 'wake'; reason: string };
/// ```
#[derive(Debug)]
pub(super) enum PrewarmProblem {
    /// There is no receipt for the work.
    NoReceipt(String),
    /// The record was written before the service was called.
    Wake(String),
}

/// What:
///  The error text for a caller that only reports why the hand-over failed.
/// Why:
///   The add uses the structured answer.
///   The existing public functions return the original words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = (problem: PrewarmProblem) => problem.reason;
/// ```
fn reason(problem: PrewarmProblem) -> String {
    return match problem {
        PrewarmProblem::NoReceipt(text) | PrewarmProblem::Wake(text) => text,
    };
}

/// What:
///  How both entry points wake the service.
/// Why:
///   They must use the same route and greeting bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serviceReach = () => ({ router, starter, startWait });
/// ```
fn service_reach() -> Reach<'static> {
    return Reach {
            router: &route_from_environment,
            starter: &crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start_the_server_of,
            start_wait: HAND_OVER_GREETING_WAIT,
        };
}

/// What:
///  Write the prewarm's record and wake the service that runs it.
/// Why:
///   The record is written first,
/// so a wake that cannot reach the service leaves the work named rather than lost,
/// and the add never waits for the filling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverToTheService({ realGit, commonDir, destination, entries });
/// ```
pub fn hand_over_to_the_service(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entries: &[PrewarmEntry],
) -> Result<(), String> {
    return hand_over_with(real_git, common_dir, destination, entries, &service_reach());
}

/// What:
///  `hand_over_to_the_service` with the route finder and the starter injected,
/// so a control reaches no service and no session bus.
/// Why:
///   The same reach a trash is handed over with,
/// so a prewarm is queued and woken exactly as that work is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverWith({ realGit, commonDir, destination, entries, reach });
/// ```
pub fn hand_over_with(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entries: &[PrewarmEntry],
    reach: &Reach<'_>,
) -> Result<(), String> {
    return write_and_wake(real_git, common_dir, destination, entries, reach).map_err(reason);
}

/// What:
///  Report whether a failed hand-over still left a record for a later service.
/// Why:
///   Only a successful enqueue proves it is useful to look for work in the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = await write(entries); await wake(record);
/// ```
fn write_and_wake(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entries: &[PrewarmEntry],
    reach: &Reach<'_>,
) -> Result<(), PrewarmProblem> {
    if entries.is_empty() {
        return Ok(());
    }
    let item: WorkItem =
        item_of(common_dir, destination, entries).map_err(PrewarmProblem::NoReceipt)?;
    if let Err(reason) = enqueue(work_directory(common_dir).as_path(), &item) {
        debug(
            TAG,
            format!("the work item could not be written: {reason}").as_str(),
        );
        return Err(PrewarmProblem::NoReceipt(format!(
            "the work item could not be written: {reason}"
        )));
    }
    let Some(route) = (reach.router)(real_git, common_dir) else {
        return Err(PrewarmProblem::Wake(String::from(
            "no commit service can be started from this session",
        )));
    };
    let crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::Route {
        address,
        host,
    } = route;
    if let Some(setup) = host.as_ref()
        && let Err(failure) = (reach.starter)(setup)
    {
        return Err(PrewarmProblem::Wake(render(&failure)));
    }
    // What: The record is written before this wake, so the wake waits the hand-over's own greeting bound and never the
    //       commit's start wait.
    // Why:  The worktree must work for the person's next command either way: an answer that does not come within the bound
    //       means this command does the filling itself instead of waiting on a service
    //       (`wait_ceilings.rs`, `HAND_OVER_GREETING_WAIT`).
    let config: ClientConfig = ClientConfig {
        start_wait: reach.start_wait,
        start_ceiling: reach.start_wait,
        ..managed_client_config(address, host.as_ref())
    };
    // The wake's lines are not the add's: it says once what became of the filling.
    let mut silent: std::io::Sink = std::io::sink();
    return wake(&config, common_dir, None, &[], &mut silent)
        .map_err(render_failure)
        .map_err(PrewarmProblem::Wake);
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

/// What:
///  The hand-over of a prewarm record as a job of the process's blocking pool.
/// Why:
///  Writing a record and waking a service that may have to be started are storage and socket waits,
/// and the task that polls the three repairs must never do either:
/// a service that never answered would stop the pnpm repair's quiet window and its ceiling with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handOverInAJob = ([realGit, commonDir, destination, entries]) => handOverToTheService(realGit, commonDir, destination, entries);
/// ```
pub(super) fn hand_over_in_a_job(state: TheHandOver) -> Result<(), PrewarmProblem> {
    let (real_git, common_dir, destination, entries): TheHandOver = state;
    return write_and_wake(
        real_git.as_path(),
        common_dir.as_path(),
        destination.as_path(),
        entries.as_slice(),
        &service_reach(),
    );
}

/// What a hand-over job reads:
/// the Git context,
/// the repository's common directory,
/// the new worktree,
/// and the workspaces.
/// Why:
///   A job reads only what it was handed,
/// so the four travel together as owned values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHandOver = [string, string, string, PrewarmEntry[]];
/// ```
pub(super) type TheHandOver = (PathBuf, PathBuf, PathBuf, Vec<PrewarmEntry>);

/// Prewarm controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_prewarm_tests.rs"]
mod tests;
