//! What:
//!  Hand the relinking of a new worktree's copied package state to the commit service instead of
//!  waiting for it inside the add.
//! Why:
//!  pnpm and the toolchain program both rewrite state that a copy left naming another location:
//! pnpm's `node_modules` for the new depth,
//! and the toolchain launchers for the new checkout.
//! A traced `git worktree add` of the installed wrapper spent 49.6 s in `pnpm install` and 11.8 s in
//!  the toolchain install
//! (`doc/planning/cli-git-worktree-add-package-repair.md`),
//! and the second of them started `pnpm list --global` eleven times.
//! Neither run needs the worktree's files:
//! both rewrite link layouts in place,
//! so a person's first command in the worktree can come before or after them,
//! and the add does not have to wait while dozens of adds queue on one disk.
//! The record names the worktree and the tools it needs,
//! so the service runs each tool's own frozen,
//! offline install there,
//! and the add returns after one record and one wake.
//! A record that cannot reach a service stays,
//! and the line the add prints names the command that does the same work by hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! handOverRelink({ realGit, commonDir, destination, entry }); // enqueue one `relink` item, wake the service
//! ```
//!
//! Files in this module,
//! each using only the files listed before it:
//!
//! - `package_repair_relink_record.rs`:
//!   the record one worktree's relink is queued as,
//!   and the tools it may ask for.
//! - `package_repair_relink_work_item.rs`:
//!   the work item that record becomes,
//!   its object name,
//!   and the add's own directories a relative search path is read from.

/// Import the one diagnostic log this crate writes.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Import the client configuration every session of this wrapper reaches a service with.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_commit_input_notes_and_embedded_commit::managed_client_config;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
/// Import the words and the rendering of a client's failure.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
/// Import the route a session's environment names.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::route_from_environment;
/// Import the queue's own names:
/// its record,
/// its pending state,
/// the work to add,
/// and the directory a state lives in.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    Enqueued,
    enqueue,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
/// Import the directory the queue's states live in.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    state_directory,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::item_of;
/// Import the client that wakes a service,
/// and the configuration a wake is given.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake;
/// Import the address a wake is sent to.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
/// Import the bound a hand-over waits for a greeting.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HAND_OVER_GREETING_WAIT;
/// Import what a hand-over may reach:
/// the route finder,
/// the starter,
/// and the bound the greeting is waited with.
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::Reach;
/// Import the borrowed and owned filesystem paths a record names.
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "packageRepairRelink";
/// What:
///  Write the relink's record and wake the service that runs it,
/// or take the record back when no service holds it.
/// Why:
///   The record is written first,
/// so a wake that cannot reach the service leaves the work named rather than lost,
/// and the add never waits for the relinking.
/// A record nobody took owes nothing,
/// because the add relinks the worktree itself,
/// and it must go:
/// a record names a path and the tools for it,
/// and a service that drained it later would run those tools in whatever directory holds that path by then,
/// which need not be the worktree the add relinked.
/// Taking the pending record back is one unlink,
/// which the queue's claim answers by finding nothing to take,
/// so the two never both do the work.
///
/// Ok:
///  A service holds the record,
/// so the relinking is its work,
/// and the answer is the record the queue holds,
/// named so the add's line can say where its progress shows.
/// Err:
///  No service holds the record and none can be given it,
/// so the add relinks the worktree itself;
/// the answer says why,
/// and the record it leaves is taken back after that run finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverToTheService({ realGit, commonDir, destination, entry });
/// ```
pub fn hand_over_to_the_service(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    start: &Result<PathBuf, String>,
) -> Result<WrittenRecord, NotTaken> {
    return hand_over_with(
        real_git,
        common_dir,
        destination,
        entry,
        &Reach {
            router: &route_from_environment,
            starter: &crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start_the_server_of,
            start_wait: HAND_OVER_GREETING_WAIT,
        },
        start,
    );
}

/// What:
///  `hand_over_to_the_service` with the route finder and the starter injected,
/// so a control reaches no service and no session bus.
/// Why:
///   The same reach a prewarm is handed over with,
/// so a relink is queued and woken exactly as that work is,
/// and a hand-over that reaches nothing answers as `hand_over_to_the_service` documents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverWith({ realGit, commonDir, destination, entry, reach });
/// ```
pub fn hand_over_with(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    reach: &Reach<'_>,
    start: &Result<PathBuf, String>,
) -> Result<WrittenRecord, NotTaken> {
    let item: WorkItem = item_of(common_dir, destination, entry, start).map_err(not_written)?;
    let work_dir: PathBuf = work_directory(common_dir);
    let id: String = item.id();
    match enqueue(work_dir.as_path(), &item) {
        Ok(Enqueued::Added) => {}
        Ok(Enqueued::Known) => {
            // The id says this add's own record is already queued: the moment is part of the name, so no earlier add's
            //  record answers for this one. A record of this add that is not pending any more was claimed by a service,
            //  which knows what became of it.
            return if pending_record(work_dir.as_path(), id.as_str()).exists() {
                Ok(WrittenRecord {
                    work_dir,
                    id,
                })
            } else {
                Err(NotTaken {
                    reason: format!(
                        "the record {id} of this relink was already taken by a service, which holds it"
                    ),
                    queued: None,
                })
            };
        }
        Err(reason) => {
            debug(
                TAG,
                format!("the work item could not be written: {reason}").as_str(),
            );
            return Err(not_written(format!(
                "the work item could not be written: {reason}"
            )));
        }
    }
    let reason: String = match (reach.router)(real_git, common_dir) {
        None => String::from("no commit service can be started from this session"),
        Some(route) => {
            let crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::Route {
                address,
                host,
            } = route;
            let reached: Result<(), String> = match host.as_ref() {
                Some(setup) => match (reach.starter)(setup) {
                    Ok(()) => wake_the_service(address, Some(setup), common_dir, reach.start_wait),
                    Err(failure) => Err(render(&failure)),
                },
                None => wake_the_service(address, None, common_dir, reach.start_wait),
            };
            match reached {
                Ok(()) => {
                    return Ok(WrittenRecord {
                        work_dir,
                        id,
                    });
                }
                Err(reason) => reason,
            }
        }
    };
    debug(
        TAG,
        format!(
            "{}: no service took the relink ({reason})",
            destination.display()
        )
        .as_str(),
    );
    // The record stays queued until the add's own run has finished: a record taken back first would leave nothing for a
    //  service to recover the repair from after a kill, and a record left queued only names a path the proof above
    //  confines to the worktree the record was written for.
    return Err(NotTaken {
        reason,
        queued: Some(WrittenRecord {
            work_dir,
            id,
        }),
    });
}

/// The answer of a hand-over whose record was never written.
fn not_written(reason: String) -> NotTaken {
    return NotTaken {
        reason,
        queued: None,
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
    start_wait: std::time::Duration,
) -> Result<(), String> {
    let config: ClientConfig = ClientConfig {
        start_wait,
        start_ceiling: start_wait,
        ..managed_client_config(address, host)
    };
    let mut silent: std::io::Sink = std::io::sink();
    return wake(&config, common_dir, None, &[], &mut silent).map_err(render_failure);
}

/// What:
///  What a hand-over that no service took leaves the add:
///  the words the person reads,
///  and the record still queued.
/// Why:
///   The add relinks the worktree itself,
/// but the record may only be taken back once that run has finished:
/// a record removed first leaves nothing for a service to recover the repair from after a kill,
/// and the worktree then keeps copied links that name the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NotTaken = { reason: string; queued?: WrittenRecord };
/// ```
#[derive(Debug)]
pub struct NotTaken {
    /// Why no service took the record.
    pub reason: String,
    /// The record still queued when one was written,
    /// taken back by the add after its own run.
    pub queued: Option<WrittenRecord>,
}

/// What:
///  The record one hand-over wrote,
///  as the queue holds it:
///  the id every state directory files it under,
///  and the work directory those states live in.
/// Why:
///   The add's line names the record a service was given,
/// so the id must be the one the hand-over wrote and never one spelled again where the line is built;
/// and a record no service took is taken back by the id the same answer carries,
/// so the add's own run and a service's claim are one decision:
/// one unlink against one rename,
/// whichever wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenRecord = { workDir: string; id: string };
/// ```
#[derive(Debug)]
pub struct WrittenRecord {
    /// The work directory the record's states live in.
    pub work_dir: PathBuf,
    /// The record's id,
    /// as every state directory of the queue names it.
    pub id: String,
}

impl WrittenRecord {
    /// What:
    ///  Take the record back,
    ///  now that the add's own run has finished.
    /// Why:
    ///   The record owes nothing from here on,
    /// and a record that cannot be removed stays while the service may relink this worktree again,
    /// which is said here rather than failing the add:
    /// a worktree whose copied links were relinked twice is right either way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const takeBack = ({ workDir, id }) => { try { unlink(pending(workDir, id)) } catch (error) { log(`the record ${id} stays: ${error.message}`) } };
    /// ```
    pub fn take_back(&self) {
        match std::fs::remove_file(pending_record(self.work_dir.as_path(), self.id.as_str()).as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                debug(TAG, format!("the record {} was taken by a service, whose run this add's own run stood beside", self.id).as_str())
            }
            Err(error) => debug(TAG, format!("the record {} stays ({error}), so the commit service may relink this worktree again", self.id).as_str()),
        }
    }
}

/// The pending record of one id.
fn pending_record(
    work_dir: &Path,
    id: &str,
) -> PathBuf {
    return state_directory(work_dir, PENDING).join(id);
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
///  The hand-over of a relink record as a job of the process's blocking pool.
/// Why:
///  Writing a record and waking a service that may have to be started are storage and socket waits,
/// and the task that runs the Cargo repair beside it must never do either:
/// a service that never answered would stop that repair's waits with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handOverInAJob = ([realGit, commonDir, destination, entry, start]) => handOverToTheService(realGit, commonDir, destination, entry, start);
/// ```
pub(super) fn hand_over_in_a_job(state: TheHandOver) -> Result<WrittenRecord, NotTaken> {
    let (real_git, common_dir, destination, entry, start): TheHandOver = state;
    return hand_over_to_the_service(
        real_git.as_path(),
        common_dir.as_path(),
        destination.as_path(),
        &entry,
        &start,
    );
}

/// What a hand-over job reads:
/// the real Git program the route is named to,
/// the repository's common directory,
/// the new worktree,
/// the entry,
/// and the directory the add was started in.
/// Why:
///   A job reads only what it was handed,
/// so the five travel together as owned values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHandOver = [string, string, string, RelinkEntry, string | Error];
/// ```
pub(super) type TheHandOver = (
    PathBuf,
    PathBuf,
    PathBuf,
    RelinkEntry,
    Result<PathBuf, String>,
);

/// Relink controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_relink_tests.rs"]
mod tests;
