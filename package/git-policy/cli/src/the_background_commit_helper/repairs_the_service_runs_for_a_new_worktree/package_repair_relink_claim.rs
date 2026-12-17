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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = HeldRelinkClaim.take(workDir, id); // undefined when the service has the record
//! const running = claim.keptFresh(); await relinkHere(); running.giveBack();
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::{
    claim_of,
    find_claim,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    Claimed,
    WorkItem,
};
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
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TakingBackTheRecord;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
use std::thread::JoinHandle;
use std::time::Duration;

/// Tag used for diagnostics from this file's own lines.
const TAG: &str = "packageRepairRelinkClaim";

/// How many times inside one lease a held claim is renewed,
/// so a renewal that is late by up to two intervals still beats the lease.
const RENEWALS_PER_LEASE: u32 = 3;

/// How often a held claim is renewed,
/// a third of the lease the service uses.
const RENEW_EVERY: Duration = Duration::from_secs(CLAIM_LEASE.as_secs() / RENEWALS_PER_LEASE as u64);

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
pub struct HeldRelinkClaim {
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
    pub fn take(
        work_dir: &Path,
        id: &str,
    ) -> Option<HeldRelinkClaim> {
        return match claim_of(work_dir, id, WorkKind::Relink, &ClaimTime::read()) {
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

    /// The record the claim holds.
    pub fn item(&self) -> &WorkItem {
        return &self.claimed.item;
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
    /// const running = claim.keptFresh(); // a renewal every third of the lease, until given back
    /// ```
    pub fn kept_fresh(self) -> RelinkClaimRunning {
        let name: Arc<Mutex<String>> = Arc::new(Mutex::new(self.claimed.name.clone()));
        let current: Arc<Mutex<String>> = Arc::clone(&name);
        let work_dir: PathBuf = self.work_dir.clone();
        let (stop, stopped): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel::<()>();
        let renewal: JoinHandle<()> = std::thread::spawn(move || {
            loop {
                match stopped.recv_timeout(RENEW_EVERY) {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        let held: String = match current.lock() {
                            Ok(name) => name.clone(),
                            Err(_poisoned) => return,
                        };
                        let Some(renewed) = renew_claim(
                            work_dir.as_path(),
                            held.as_str(),
                            &ClaimTime::read(),
                        ) else {
                            return;
                        };
                        if let Ok(mut name) = current.lock() {
                            *name = renewed;
                        }
                    }
                }
            }
        });
        return RelinkClaimRunning {
            work_dir: self.work_dir,
            id: self.id,
            name,
            stop: Mutex::new(Some(stop)),
            renewal: Mutex::new(Some(renewal)),
        };
    }
}

/// What:
///  A relink's claim while the tools of that relink run,
///  and the renewal that keeps it from looking abandoned.
/// Why:
///   The renewal writes a file,
///  so it runs beside the tools and not on the task that waits for them;
///  the pieces are kept in `Mutex` values so this value may be held across the tool waits,
///  which a task of the runtime is allowed to do only with values that may cross threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RelinkClaimRunning = { workDir: string; id: string; name: string; renewal?: Thread };
/// ```
pub struct RelinkClaimRunning {
    /// The work directory the record is in.
    work_dir: PathBuf,
    /// The record's id.
    id: String,
    /// The claim's current file name,
    /// which every renewal changes.
    name: Arc<Mutex<String>>,
    /// The way to tell the renewal to stop.
    stop: Mutex<Option<mpsc::Sender<()>>>,
    /// The renewal itself,
    /// taken out when it is stopped.
    renewal: Mutex<Option<JoinHandle<()>>>,
}

impl RelinkClaimRunning {
    /// What:
    ///  Settle the record as one this command finished,
    ///  and stop the renewal.
    /// Why:
    ///   A record left claimed after its work is done would be requeued by its lease and run again,
    ///  and a claim whose renewal runs on would keep a file nothing reads.
    pub fn give_back(&self) {
        let stop: Option<mpsc::Sender<()>> = match self.stop.lock() {
            Ok(mut held) => held.take(),
            Err(_poisoned) => None,
        };
        if let Some(told) = stop {
            let _sent = told.send(());
        }
        let renewal: Option<JoinHandle<()>> = match self.renewal.lock() {
            Ok(mut held) => held.take(),
            Err(_poisoned) => None,
        };
        if let Some(handle) = renewal {
            let _joined = handle.join();
        }
        self.settle();
    }

    /// Move the record out of `claimed` now that its work is done,
    /// saying so where it could not be moved:
    /// a record that stays claimed is requeued by its lease and run again,
    /// which is the work repeated and never lost.
    fn settle(&self) {
        let name: String = match self.name.lock() {
            Ok(name) => name.clone(),
            Err(_poisoned) => String::new(),
        };
        let moved: Result<(), String> = match settle_named(
            self.work_dir.as_path(),
            name.as_str(),
            DONE,
        ) {
            Ok(()) => Ok(()),
            Err(first) => match settle_by_id(self.work_dir.as_path(), self.id.as_str()) {
                Ok(()) => Ok(()),
                Err(_) => Err(first),
            },
        };
        if let Err(reason) = moved {
            debug(
                TAG,
                format!("the claim of {} stays: {reason}", self.id).as_str(),
            );
        }
    }
}

impl TakingBackTheRecord for RelinkClaimRunning {
    fn take_back(&self) {
        self.give_back();
    }
}

/// Move the claimed record `id` to `done` by the name it is filed under now,
/// for the case the renewal's last name was not the one the queue holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settleById = (workDir, id) => { const path = findClaim(workDir, id); const name = path && basename(path); return name ? settleNamed(workDir, name, DONE) : `not claimed`; };
/// ```
fn settle_by_id(
    work_dir: &Path,
    id: &str,
) -> Result<(), String> {
    let Some(path) = find_claim(work_dir, id) else {
        return Err(format!("{id} is not claimed"));
    };
    let name: String = path.file_name().map_or_else(String::new, |held| {
        return held.to_string_lossy().into_owned();
    });
    return settle_named(work_dir, name.as_str(), DONE);
}
