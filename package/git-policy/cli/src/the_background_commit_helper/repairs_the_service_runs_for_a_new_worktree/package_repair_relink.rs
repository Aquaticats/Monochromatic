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
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake_and_answer;
/// Import what a wake came to:
/// whether the service read the one line that names the record.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken;
/// Import the claim this command takes on the record before it relinks the worktree itself.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_claim::HeldRelinkClaim;
/// Import the check whether a service holds a worktree's address now.
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_server_start_greeting::accepts;
/// Import what finds a record a party already claimed.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::find_claim;
/// Import the record a command takes back after its own run,
/// as the shape a hand-over that did not give the work to the service carries.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TakingBackTheRecord;
/// Import the address a wake is sent to.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
/// Import the bound a hand-over waits for a greeting.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HAND_OVER_GREETING_WAIT;
/// Import what a hand-over may reach:
/// the route finder,
/// the starter,
/// and the bound the greeting is waited with.
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::Reach;
/// Import the runner that does a blocking job on the pool or in this thread.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
/// Import the one wait that enters the process's runtime from a caller outside it.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Import the borrowed and owned filesystem paths a record names.
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "packageRepairRelink";

/// How long the hand-over waits between looks at whether the service claimed its record.
const CLAIM_POLL_PAUSE: std::time::Duration = std::time::Duration::from_millis(25);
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
    return match run_on_runtime(hand_over_to_the_service_awaiting(
        real_git,
        common_dir,
        destination,
        entry,
        start,
    )) {
        Ok(told) => told,
        Err(refusal) => Err(NotTaken {
            reason: format!("{refusal}"),
            queued: None,
        }),
    };
}

/// What:
///  `hand_over_to_the_service` as a wait of the runtime,
///  for the add, whose task must never hold a worker while the wait runs.
/// Why:
///   The record, the wake and the wait for the service to claim the record are storage and socket work,
///  so they run as jobs of the blocking pool,
///  and only the wait between those jobs sleeps on the runtime's timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function handOverToTheServiceAwaiting(realGit, commonDir, destination, entry, start) { const prepared = await prepareInJob(...); return finishAfterPrepare(prepared); }
/// ```
pub(super) async fn hand_over_to_the_service_awaiting(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    start: &Result<PathBuf, String>,
) -> Result<WrittenRecord, NotTaken> {
    let state: TheHandOver = (
        real_git.to_path_buf(),
        common_dir.to_path_buf(),
        destination.to_path_buf(),
        entry.clone(),
        start.clone(),
    );
    let prepared: Prepared = match run_a_job_or_in_turn(state, hand_over_prepare_in_a_job).await {
        Ok(prepared) => prepared,
        Err(refusal) => {
            return Err(NotTaken {
                reason: format!("{refusal}"),
                queued: None,
            });
        }
    };
    return finish_after_prepare(prepared).await;
}

/// What:
///  What the record and the wake left for the add to act on,
///  once the blocking job that wrote the record and woke the service has answered.
/// Why:
///   The wait for the service to claim the record is the runtime's own sleep,
///  and the answer of the wake decides whether there is any wait at all.
///
enum Prepared {
    /// The hand-over has its answer already: the record was known and no wake is needed,
    /// or the record could not be written.
    Finished(Result<WrittenRecord, NotTaken>),
    /// A service read the wake line,
    /// so the add waits for it to claim the record.
    WaitForClaim {
        /// The work directory the record is in.
        work_dir: PathBuf,
        /// The record's id.
        id: String,
        /// The service's address,
        /// so the add can tell a service that still answers from one that ended.
        address: Bind,
        /// How long the wait may last.
        start_wait: std::time::Duration,
        /// The worktree the record was written for.
        destination: PathBuf,
    },
    /// No service took the record,
    /// and the reason is what the add's debug line carries.
    Declined {
        /// The work directory the record is in.
        work_dir: PathBuf,
        /// The record's id.
        id: String,
        /// The worktree the record was written for.
        destination: PathBuf,
        /// Why no service took the record.
        reason: String,
    },
}

/// The state one finish job gets after the service claimed the record.
#[derive(Clone)]
struct ClaimedHandOver {
    /// The work directory the record is in.
    work_dir: PathBuf,
    /// The record's id.
    id: String,
    /// The service's address.
    address: Bind,
    /// The worktree the record was written for.
    destination: PathBuf,
}

/// The state one finish job gets when the add takes the work itself.
#[derive(Clone)]
struct DeclinedHandOver {
    /// The work directory the record is in.
    work_dir: PathBuf,
    /// The record's id.
    id: String,
    /// The worktree the record was written for.
    destination: PathBuf,
    /// Why no service took the record.
    reason: String,
}

/// What:
///  `hand_over_to_the_service` with the route finder and the starter injected,
/// so a control reaches no service and no session bus.
/// Why:
///   The same reach a prewarm is handed over with,
/// so a relink is queued and woken exactly as that work is,
/// and a hand-over that reaches nothing answers as `hand_over_to_the_service` documents.
///  This synchronous face waits inside the runtime,
///  so the wait for the claim is the runtime's timer and can be ended,
///  and every storage or socket wait around it is a job of the blocking pool.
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
    let prepared: Prepared =
        prepare_the_hand_over(real_git, common_dir, destination, entry, reach, start);
    return match prepared {
        Prepared::Finished(told) => told,
        other => match run_on_runtime(finish_after_prepare(other)) {
            Ok(told) => told,
            Err(refusal) => Err(NotTaken {
                reason: format!("{refusal}"),
                queued: None,
            }),
        },
    };
}

/// What:
///  Prepare one hand-over: write its record and wake the service that runs it.
/// Why:
///   The record is written first,
///  so a wake that cannot reach the service leaves the work named rather than lost,
///  and this step is storage and socket work that a blocking job carries in the add's own path.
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
        Err(reason) => return Prepared::Finished(Err(not_written(reason))),
    };
    let work_dir: PathBuf = work_directory(common_dir);
    let id: String = item.id();
    match enqueue(work_dir.as_path(), &item) {
        Ok(Enqueued::Added) => {}
        Ok(Enqueued::Known) => {
            // The id says this add's own record is already queued: the moment is part of the name, so no earlier add's
            //  record answers for this one. A record of this add that is not pending any more was claimed by a service,
            //  which knows what became of it.
            let told: Result<WrittenRecord, NotTaken> = if pending_record(
                work_dir.as_path(),
                id.as_str(),
            )
            .exists()
            {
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
            return Prepared::Finished(told);
        }
        Err(reason) => {
            debug(
                TAG,
                format!("the work item could not be written: {reason}").as_str(),
            );
            return Prepared::Finished(Err(not_written(format!(
                "the work item could not be written: {reason}"
            ))));
        }
    }
    let route = match (reach.router)(real_git, common_dir) {
        None => {
            return Prepared::Declined {
                work_dir,
                id,
                destination: destination.to_path_buf(),
                reason: String::from("no commit service can be started from this session"),
            };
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
        Ok(()) => Prepared::WaitForClaim {
            work_dir,
            id,
            address,
            start_wait: reach.start_wait,
            destination: destination.to_path_buf(),
        },
        Err(reason) => Prepared::Declined {
            work_dir,
            id,
            destination: destination.to_path_buf(),
            reason,
        },
    };
}

/// What:
///  Finish a prepared hand-over: wait for a service to claim the record,
///  or take the record back when no service holds it.
/// Why:
///   The wait on the service's claim is a wait of the runtime,
///  and each step that reads or moves the record is a job of the blocking pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function finishAfterPrepare(prepared) { ... }
/// ```
async fn finish_after_prepare(prepared: Prepared) -> Result<WrittenRecord, NotTaken> {
    return match prepared {
        Prepared::Finished(told) => told,
        Prepared::WaitForClaim {
            work_dir,
            id,
            address,
            start_wait,
            destination,
        } => {
            if the_service_claimed(&work_dir, id.as_str(), start_wait).await {
                let state: ClaimedHandOver = ClaimedHandOver {
                    work_dir,
                    id,
                    address,
                    destination,
                };
                return match run_a_job_or_in_turn(state, finish_claimed_in_a_job).await {
                    Ok(told) => told,
                    Err(refusal) => Err(NotTaken {
                        reason: format!("{refusal}"),
                        queued: None,
                    }),
                };
            }
            let reason: String = format!(
                "the commit service read the wake and did not claim the record {id} within {start_wait:?}"
            );
            let state: DeclinedHandOver = DeclinedHandOver {
                work_dir,
                id,
                destination,
                reason,
            };
            return match run_a_job_or_in_turn(state, own_after_declined_in_a_job).await {
                Ok(told) => told,
                Err(refusal) => Err(NotTaken {
                    reason: format!("{refusal}"),
                    queued: None,
                }),
            };
        }
        Prepared::Declined {
            work_dir,
            id,
            destination,
            reason,
        } => {
            let state: DeclinedHandOver = DeclinedHandOver {
                work_dir,
                id,
                destination,
                reason,
            };
            return match run_a_job_or_in_turn(state, own_after_declined_in_a_job).await {
                Ok(told) => told,
                Err(refusal) => Err(NotTaken {
                    reason: format!("{refusal}"),
                    queued: None,
                }),
            };
        }
    };
}

/// The prepare of an add's hand-over, as a job of the blocking pool.
fn hand_over_prepare_in_a_job(state: TheHandOver) -> Prepared {
    let (real_git, common_dir, destination, entry, start): TheHandOver = state;
    let reach: Reach<'_> = Reach {
        router: &route_from_environment,
        starter: &crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start_the_server_of,
        start_wait: HAND_OVER_GREETING_WAIT,
    };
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
///  Whether the service claimed the record `id` within `wait`,
///  waiting only for this one record's claim under its own name.
/// Why:
///   A service that read the wake line is not yet proven to have taken the record:
///  one that ended right after reading it leaves the record pending,
///  and the add must then do the work itself rather than promise a relink nothing runs.
///  The service claims the record from `pending` as the work of its slow lane,
///  so the record's leaving `pending` (claimed,
///  done or failed) is the proof that it took it.
///  The pause between looks is the runtime's timer,
///  so a wait that ends early stops its task at once,
///  and each look reads the directory in a job of the blocking pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimed = async (workDir, id, wait) => { const until = now() + wait; while (pending(workDir, id).exists()) { if (now() >= until) return false; await sleep(25ms); } return true; };
/// ```
async fn the_service_claimed(
    work_dir: &Path,
    id: &str,
    wait: std::time::Duration,
) -> bool {
    let until: tokio::time::Instant = tokio::time::Instant::now() + wait;
    loop {
        let state: (PathBuf, String) = (work_dir.to_path_buf(), String::from(id));
        let pending: bool = match run_a_job_or_in_turn(state, pending_record_exists_in_a_job).await
        {
            Ok(pending) => pending,
            Err(refusal) => {
                debug(
                    TAG,
                    format!("the claim of {id} was not checked: {refusal}").as_str(),
                );
                return false;
            }
        };
        if !pending {
            return true;
        }
        let remaining: std::time::Duration =
            until.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return false;
        }
        tokio::time::sleep(CLAIM_POLL_PAUSE.min(remaining)).await;
    }
}

/// Whether the record `id` is still pending, as a job of the blocking pool.
fn pending_record_exists_in_a_job(state: (PathBuf, String)) -> bool {
    let (work_dir, id): (PathBuf, String) = state;
    return pending_record(work_dir.as_path(), id.as_str()).exists();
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
/// const finishClaimed = ({workDir, id, address, destination}) => { ... };
/// ```
fn finish_claimed_in_a_job(state: ClaimedHandOver) -> Result<WrittenRecord, NotTaken> {
    let ClaimedHandOver {
        work_dir,
        id,
        address,
        destination,
    } = state;
    if let Some(claim) = claim_of_a_service_that_ended(work_dir.as_path(), id.as_str(), &address) {
        return Err(NotTaken {
            reason: format!(
                "the commit service claimed the record {id} and ended before relinking the worktree"
            ),
            queued: Some(Box::new(claim.kept_fresh())),
        });
    }
    if !pending_record(work_dir.as_path(), id.as_str()).exists() {
        return Ok(WrittenRecord {
            work_dir,
            id,
        });
    }
    let reason: String = format!(
        "the commit service claimed the record {id} and ended before relinking the worktree"
    );
    return own_after_declined(work_dir, id, destination, reason);
}

/// The finish of a hand-over the service declined, as a job of the blocking pool.
fn own_after_declined_in_a_job(state: DeclinedHandOver) -> Result<WrittenRecord, NotTaken> {
    let DeclinedHandOver {
        work_dir,
        id,
        destination,
        reason,
    } = state;
    return own_after_declined(work_dir, id, destination, reason);
}

/// What:
///  Take the record back for the add's own run,
///  or answer the record another party holds.
/// Why:
///   The record stays queued until the add's own run has finished: a record taken back first would leave nothing for a
///  service to recover the repair from after a kill, and a record left queued only names a path the proof above
///  confines to the worktree the record was written for.
///  Whoever relinks the worktree takes the record first, so the service and this command cannot both run the tools;
///  a record another party claimed meanwhile is that party's work and this command starts nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownAfterDeclined = (workDir, id, destination, reason) => { debug(...); const claim = HeldRelinkClaim.take(workDir, id); return claim ? { kind: 'not-taken', reason, queued: claim.keptFresh() } : pending(workDir, id) ? { kind: 'not-taken', reason, queued: WrittenRecord(workDir, id) } : { kind: 'taken', record: WrittenRecord(workDir, id) }; };
/// ```
fn own_after_declined(
    work_dir: PathBuf,
    id: String,
    destination: PathBuf,
    reason: String,
) -> Result<WrittenRecord, NotTaken> {
    debug(
        TAG,
        format!(
            "{}: no service took the relink ({reason})",
            destination.display()
        )
        .as_str(),
    );
    return match HeldRelinkClaim::take(work_dir.as_path(), id.as_str()) {
        Some(claim) => Err(NotTaken {
            reason,
            queued: Some(Box::new(claim.kept_fresh())),
        }),
        None => {
            if pending_record(work_dir.as_path(), id.as_str()).exists() {
                Err(NotTaken {
                    reason,
                    queued: Some(Box::new(WrittenRecord {
                        work_dir,
                        id,
                    })),
                })
            } else {
                Ok(WrittenRecord {
                    work_dir,
                    id,
                })
            }
        }
    };
}

/// What:
///  Take back the claim of a service that claimed the record and ended before relinking,
///  or answer nothing when a service still holds the address or the claim is gone.
/// Why:
///   A service that claimed the record and then ended left the record in `claimed` until its lease runs out;
///  the add waits for a live service to hold the work,
///  and one that no longer answers at its address did not keep it.
///  The claim is moved back to `pending` and taken by the queue's own rename,
///  so a service that starts meanwhile
///  and claims it first keeps the work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimOfAServiceThatEnded = (workDir, id, address) => { if (accepts(address)) return undefined; const path = findClaim(workDir, id); if (!path) return undefined; if (!rename(path, pending(workDir, id))) return undefined; return HeldRelinkClaim.take(workDir, id); };
/// ```
fn claim_of_a_service_that_ended(
    work_dir: &Path,
    id: &str,
    address: &Bind,
) -> Option<HeldRelinkClaim> {
    if accepts(address) {
        return None;
    }
    let claimed: PathBuf = find_claim(work_dir, id)?;
    if std::fs::rename(claimed.as_path(), pending_record(work_dir, id).as_path()).is_err() {
        return None;
    }
    return HeldRelinkClaim::take(work_dir, id);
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
/// type NotTaken = { reason: string; queued?: TakingBackTheRecord };
/// ```
pub struct NotTaken {
    /// Why no service took the record.
    pub reason: String,
    /// What this command takes or settles after its own run,
    /// when a record was written.
    pub queued: Option<Box<dyn TakingBackTheRecord>>,
}

impl std::fmt::Debug for NotTaken {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter
            .debug_struct("NotTaken")
            .field("reason", &self.reason)
            .field("queued", &self.queued.is_some())
            .finish();
    }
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
