//! What:
//!  The claim this command holds on the relinking of one new worktree,
//!  so that only one of the two who can relink it runs the tools.
//! Why:
//!   Two parties can relink one worktree:
//!  the add that wrote the record and runs the tools itself when no service took it,
//!  and the commit service,
//!  which claims `pending` records on every wake and on its own look.
//!  The queue's own claim is the one step only one of them can win:
//!  a rename out of `pending`.
//!  So whoever is about to run the tools takes the record first,
//!  and the other,
//!  finding nothing to take,
//!  does not start.
//!   The claim is kept fresh while the tools run,
//!  because a claim's lease is what recovers it after a kill
//!  and one tool may run longer than the lease.
//!  The renewal is a task of the runtime that sleeps on the runtime's clock and moves the storage rename
//!  to a job of the blocking pool,
//!  so the workers that run the tools and end their waits are never held by it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = HeldRelinkClaim.take(workDir, id); // undefined when the service has the record
//! const running = claim.keptFresh(); await relinkHere(); await running.giveBack();
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::{
    claim_of,
    find_claim,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::{
    renew_claim,
    settle_named,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::{
    CLAIM_LEASE,
    ClaimTime,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    PENDING,
    state_directory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_server_start_greeting::accepts;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TakingBackTheRecord;
use std::future::Future;
use std::path::{
    Path,
    PathBuf,
};
use std::pin::Pin;
use std::time::Duration;

/// Tag used for diagnostics from this file's own lines.
const TAG: &str = "packageRepairRelinkClaim";

/// What:
///  What the hand-over left the add to do:
///  the service holds the record,
///  the add takes it,
///  or no record was written.
/// Why:
///   The orchestration names only what it needs without the public facade's types,
///  and the facade turns this answer into the add's own record or its own run.
///
pub(crate) enum Answer {
    /// The service holds the record:
    /// work directory and id.
    Held(PathBuf, String),
    /// A service already took the record before this hand-over wrote it:
    /// work directory,
    /// id and the reason.
    AlreadyWithAService {
        /// The work directory the queue files the record in.
        work_dir: PathBuf,
        /// The id the record is filed under.
        id: String,
        /// Why this hand-over wrote no second record.
        reason: String,
    },
    /// The record stays queued for the service,
    /// which read the wake and did not claim it within the wait:
    /// work directory,
    /// id and the reason.
    QueuedForTheService {
        /// The work directory the queue files the record in.
        work_dir: PathBuf,
        /// The id the record is filed under.
        id: String,
        /// Why the service did not claim the record within the wait.
        reason: String,
    },
    /// No service holds the record:
    /// reason and what remains queued.
    Stays(String, Option<QueuedBack>),
    /// No record was written,
    /// with the reason.
    NotWritten(String),
}

/// What:
///  The record a hand-over that no service took leaves the add to settle.
/// Why:
///   The public facade wraps a pending record as its own record value,
///  and a claim carries its renewal until its run ends.
///
pub(crate) enum QueuedBack {
    /// A pending record the add takes back after its own run:
    /// work directory and id.
    Pending(PathBuf, String),
    /// A claim the add holds while the tools run.
    Claim(RelinkClaimRunning),
}

/// How many times inside one lease a held claim is renewed,
/// so a renewal that is late by up to two intervals still beats the lease.
const RENEWALS_PER_LEASE: u32 = 3;

/// How long the hand-over waits between looks at whether the service claimed its record.
pub(crate) const CLAIM_POLL_PAUSE: Duration = Duration::from_millis(25);

/// How often a held claim is renewed,
/// a third of the lease the service uses.
const RENEW_EVERY: Duration =
    Duration::from_secs(CLAIM_LEASE.as_secs() / RENEWALS_PER_LEASE as u64);

/// What:
///  One relink record this command claimed,
///  and the record itself,
///  so the work it names is this command's alone.
/// Why:
///   The claim is the queue's own,
///  taken by the same rename the service takes,
///  so no service can claim the record while this value lives,
///  and a record the service already claimed is no claim to take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldRelinkClaim = { workDir: string; id: string; claimed: Claimed };
/// ```
#[derive(Debug)]
pub(crate) struct HeldRelinkClaim {
    /// The work directory the record was read from.
    work_dir: PathBuf,
    /// The record's id,
    /// which names it in every state directory but the claim.
    id: String,
    /// The claim as it was taken.
    claimed: Claimed,
}

impl HeldRelinkClaim {
    /// What:
    ///  Take the claim of the record `id` of one worktree's relink,
    ///  or answer nothing when another party holds it.
    /// Why:
    ///   The rename out of `pending` is what one consumer of the directory wins,
    ///  so answering nothing is how this command learns that the relinking is the service's work now
    ///  and not to start a second run of the tools.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const claim = (workDir, id) => { const claimed = claimOf(workDir, id, RELINK); return claimed && { workDir, id, claimed }; };
    /// ```
    pub(crate) fn take(
        work_dir: &Path,
        id: &str,
    ) -> Option<HeldRelinkClaim> {
        return HeldRelinkClaim::take_of_kind(work_dir, id, WorkKind::Relink);
    }

    /// What:
    ///  Take the claim of a record of `kind` under `id`,
    ///  or answer nothing when another party holds it.
    /// Why:
    ///  A Cargo look record is of the prewarm kind and is claimed by the same rename as a relink,
    ///  so the kind is a parameter and one implementation serves both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const takeOfKind = (workDir, id, kind) => claimOf(workDir, id, kind);
    /// ```
    pub(crate) fn take_of_kind(
        work_dir: &Path,
        id: &str,
        kind: WorkKind,
    ) -> Option<HeldRelinkClaim> {
        return match claim_of(work_dir, id, kind, &ClaimTime::read()) {
            Ok(Some(claimed)) => Some(HeldRelinkClaim {
                work_dir: work_dir.to_path_buf(),
                id: String::from(id),
                claimed,
            }),
            // A claim that could not be taken and a record another party holds are the same answer to this command: it does
            //  not run the tools. A record left in `pending` is still a record a service will claim.
            Ok(None) => None,
            Err(_unclaimed) => None,
        };
    }

    /// What:
    ///  Keep this claim fresh while the work it names runs.
    /// Why:
    ///   A claim's lease is what recovers the record after a holder is killed,
    ///  and one tool runs for as long as its own quiet window and ceiling allow,
    ///  which is longer than one lease:
    ///  a claim that expired mid-run would be requeued and claimed by the service,
    ///  which is the second run of the tools this claim exists to prevent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const running = claim.keptFresh(); // a renewal task every third of the lease, until given back
    /// ```
    pub(crate) fn kept_fresh(self) -> RelinkClaimRunning {
        let work_dir: PathBuf = self.work_dir;
        let id: String = self.id;
        let item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem = self.claimed.item;
        // The renewal is no slow work, although the relink is: a relink can run longer than `CLAIM_LEASE`, and a renewal
        //  that waited behind long jobs for a slow place would let the claim run out and a second relink start.
        let renewal: Option<tokio::task::JoinHandle<()>> =
            spawn_on_runtime(renew_until_stopped(work_dir.clone(), self.claimed.name));
        if renewal.is_none() {
            debug(
                TAG,
                format!("no worker can renew the claim of {id}, so it expires with its lease")
                    .as_str(),
            );
        }
        return RelinkClaimRunning {
            work_dir,
            id,
            item,
            renewal,
        };
    }
}

/// What:
///  A relink's claim while the tools of that relink run,
///  and the renewal task that keeps it from looking abandoned.
/// Why:
///   The renewal writes a file,
///  so it runs beside the tools on the runtime's blocking pool rather than on a task that waits for them,
///  and its task sleeps on the runtime's own clock.
///  Dropping this value,
///  as a command that ends early does,
///  stops the renewal;
///  giving the claim back waits for the task to stop and then settles the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RelinkClaimRunning = { workDir: string; id: string; renewal?: Task };
/// ```
pub(crate) struct RelinkClaimRunning {
    /// The work directory the record is in.
    work_dir: PathBuf,
    /// The record's id.
    id: String,
    /// The decoded record,
    /// so a successful run can write its note into the claim before settling it done.
    item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem,
    /// The renewal task,
    /// taken out when it is stopped.
    renewal: Option<tokio::task::JoinHandle<()>>,
}

impl RelinkClaimRunning {
    /// What:
    ///  Settle the record as one this command finished,
    ///  and wait for the renewal task to stop.
    /// Why:
    ///   A record left claimed after its work is done would be requeued by its lease and run again,
    ///  and a task that renewed it after the command's early end would keep a file nothing reads.
    ///  The settle runs on the blocking pool because a task may not read or move storage itself.
    async fn give_back(
        &mut self,
        note: Option<String>,
    ) {
        if let Some(handle) = self.renewal.take() {
            handle.abort();
            if let Err(error) = handle.await
                && !error.is_cancelled()
            {
                debug(
                    TAG,
                    format!("the renewal of the claim of {} ended with {error}", self.id).as_str(),
                );
            }
        }
        let state: (PathBuf, String, crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem, Option<String>) = (self.work_dir.clone(), self.id.clone(), self.item.clone(), note);
        match run_a_job_or_in_turn(state, settle_claim_in_a_job).await {
            Ok(Ok(())) => {}
            Ok(Err(reason)) => {
                debug(
                    TAG,
                    format!("the claim of {} stays: {reason}", self.id).as_str(),
                );
            }
            Err(refusal) => {
                debug(
                    TAG,
                    format!("the claim of {} stays: {refusal}", self.id).as_str(),
                );
            }
        }
    }
}

impl Drop for RelinkClaimRunning {
    fn drop(&mut self) {
        if let Some(handle) = self.renewal.take() {
            handle.abort();
        }
    }
}

impl TakingBackTheRecord for RelinkClaimRunning {
    fn take_back(
        self: Box<Self>,
        note: Option<String>,
    ) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        return Box::pin(async move {
            let mut running: RelinkClaimRunning = *self;
            running.give_back(note).await;
        });
    }
}

/// What:
///  Keep one claim fresh until this future is cancelled,
///  sleeping on the runtime's clock and renewing the file in a job of the blocking pool.
/// Why:
///   A renewal is a storage rename and a clock wait,
///  and neither may hold a worker:
///  the runtime ends the sleep when the task is aborted,
///  and the rename runs where the blocking pool can carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function renewUntilStopped(workDir, name) { for (;;) { await sleep(every); name = await renewInJob(workDir, name); if (!name) return; } }
/// ```
async fn renew_until_stopped(
    work_dir: PathBuf,
    claim_name: String,
) {
    let mut held: String = claim_name;
    loop {
        tokio::time::sleep(RENEW_EVERY).await;
        let state: (PathBuf, String) = (work_dir.clone(), held.clone());
        let renewed: Result<Option<String>, _> = run_a_job_or_in_turn(state, renew_in_a_job).await;
        match renewed {
            Ok(Some(next)) => held = next,
            Ok(None) => return,
            Err(refusal) => {
                debug(
                    TAG,
                    format!(
                        "the renewal of a claim in {} stopped: {refusal}",
                        work_dir.display()
                    )
                    .as_str(),
                );
                return;
            }
        }
    }
}

/// The renewal of one claim,
/// as a job of the blocking pool.
fn renew_in_a_job(state: (PathBuf, String)) -> Option<String> {
    let (work_dir, held): (PathBuf, String) = state;
    return renew_claim(work_dir.as_path(), held.as_str(), &ClaimTime::read());
}

/// The settle of one claim,
/// as a job of the blocking pool.
fn settle_claim_in_a_job(
    state: (PathBuf, String, crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem, Option<String>)
) -> Result<(), String> {
    let (work_dir, id, item, note): (PathBuf, String, crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem, Option<String>) = state;
    return settle_by_id_with_note(work_dir.as_path(), id.as_str(), &item, note.as_deref());
}

/// Move the claimed record `id` to `done` by the name it is filed under now,
/// writing `note` into its bytes first when there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settleById = (workDir, id, item, note) => { const path = findClaim(workDir, id); const name = path && basename(path); if (!name) return 'not claimed'; if (note) nameTheNote(workDir, name, item, note); return settleNamed(workDir, name, DONE); };
/// ```
fn settle_by_id_with_note(
    work_dir: &Path,
    id: &str,
    item: &crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem,
    note: Option<&str>,
) -> Result<(), String> {
    let Some(path) = find_claim(work_dir, id) else {
        return Err(format!("{id} is not claimed"));
    };
    let name: String = path.file_name().map_or_else(String::new, text_of_file_name);
    if let Some(said) = note {
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::name_the_note(
            work_dir,
            name.as_str(),
            item,
            said,
        )?;
    }
    return settle_named(work_dir, name.as_str(), DONE);
}

/// The text of a claim file's name.
fn text_of_file_name(held: &std::ffi::OsStr) -> String {
    return held.to_string_lossy().into_owned();
}

/// The pending record of one id.
pub(crate) fn pending_record(
    work_dir: &Path,
    id: &str,
) -> PathBuf {
    return state_directory(work_dir, PENDING).join(id);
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
pub(crate) async fn the_service_claimed(
    work_dir: &Path,
    id: &str,
    wait: Duration,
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
        let remaining: Duration = until.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return false;
        }
        tokio::time::sleep(CLAIM_POLL_PAUSE.min(remaining)).await;
    }
}

/// Whether the record `id` is still pending,
/// as a job of the blocking pool.
fn pending_record_exists_in_a_job(state: (PathBuf, String)) -> bool {
    let (work_dir, id): (PathBuf, String) = state;
    return pending_record(work_dir.as_path(), id.as_str()).exists();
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
pub(crate) fn claim_of_a_service_that_ended(
    work_dir: &Path,
    id: &str,
    address: &Bind,
) -> Option<HeldRelinkClaim> {
    return claim_of_a_service_that_ended_of_kind(work_dir, id, address, WorkKind::Relink);
}

/// What:
///  `claim_of_a_service_that_ended` for a record of `kind`,
///  which a Cargo look record uses with the prewarm kind.
/// Why:
///  The claim is the queue's own record name and its kind is the record's own,
///  so recovering a claim a dead service left takes the same kind the record was queued as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimOfAServiceThatEndedOfKind = (workDir, id, address, kind) => { if (accepts(address)) return undefined; const path = findClaim(workDir, id); if (!path || !rename(path, pending(workDir, id))) return undefined; return HeldRelinkClaim.takeOfKind(workDir, id, kind); };
/// ```
pub(crate) fn claim_of_a_service_that_ended_of_kind(
    work_dir: &Path,
    id: &str,
    address: &Bind,
    kind: WorkKind,
) -> Option<HeldRelinkClaim> {
    if accepts(address) {
        return None;
    }
    let claimed: PathBuf = find_claim(work_dir, id)?;
    if std::fs::rename(claimed.as_path(), pending_record(work_dir, id).as_path()).is_err() {
        return None;
    }
    return HeldRelinkClaim::take_of_kind(work_dir, id, kind);
}
