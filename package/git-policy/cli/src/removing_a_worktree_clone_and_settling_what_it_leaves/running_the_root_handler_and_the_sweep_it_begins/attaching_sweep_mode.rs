//! What:
//!  The clone-mount sweep:
//!  what ZED's own start runs when it hands the program no argument,
//!  and what `boot-reconcile` runs after its own checks.
//! Why:
//!  The sweep enumerates the pinned parent's clone datasets,
//!  reads each clone's durable mount intent and attaches only what that intent asks for
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "ZED reconciliation and mount safety",
//!  "Requests,
//! results and ordering";
//!  it is plan step 8).
//!  Before any attach it reads this boot's start-probe record,
//!  the pool and the checkout,
//!  because a failed prerequisite authorizes no attachment.
//!  Once admitted,
//!  event sweeps share a run claim and a pending mark.
//!  A competing trigger asks for one more pass without waiting.
//!  It reads `.parent` and the record of each slot it reaches and lists no name:
//!  one folder listing per run is what the accepted design's choice 9 does not take,
//!  and a staging file a killed writer left is the adoption's and plan step 18's `doctor`'s to remove
//!  (`doc/decision/cli-git-zfs-slot-identity-store-format.md`,
//!  "Who removes a killed writer's staging file").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const report = run(); // the run's summary and one line per clone it reached
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::CONFIGURATION_PATH;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_step_before_a_sweep::ThePropagationStep;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_checkout_mount::LiveCheckoutMounts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::{
    SweepConfiguration,
    read_configuration,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_preconditions::{
    BootFacts,
    PreparedBoot,
    complete,
    prepare,
};
use super::enumerating_clones_with_the_current_mounts::enumerate_clones;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::{EventIdentity,SweepsFolder};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::merge_pass::run_for_event;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::pass_budget::{ACTIVE_LIMIT,PassBudget,boot_time};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::the_request_named_by_an_event::event_names_unanswered_request;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReceiptsFolder;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::SLOT_IDENTITY_STORE_PATH;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_record::probe_record_path;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::ThreadId;

/// Module tag for diagnostics.
const TAG: &str = "attachingSweepMode";

/// What:
///  Where one run reads and writes,
///  with the installed paths by default.
/// Why:
///   The release path takes the installed configuration,
///  the store under `/var/lib` and the receipts under `/run`,
///  while a control hands in fixture paths and a scripted pool,
///  so the paths travel as one value and no mode hardcodes them twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SweepPlaces = { configuration: string; store: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SweepPlaces {
    /// The root-owned handler configuration.
    pub configuration: PathBuf,
    /// The store of recorded identities.
    pub store: PathBuf,
    /// The start probe's record,
    /// which every run that makes a raw request reads first.
    pub probe_record: PathBuf,
}

impl SweepPlaces {
    /// The installed places.
    pub fn installed() -> Self {
        return SweepPlaces {
            configuration: PathBuf::from(CONFIGURATION_PATH),
            store: PathBuf::from(SLOT_IDENTITY_STORE_PATH),
            probe_record: probe_record_path(),
        };
    }

    /// Fixture places,
    /// which a control hands in so nothing on a machine is read or written.
    pub fn at(
        configuration: PathBuf,
        store: PathBuf,
        probe_record: PathBuf,
    ) -> Self {
        return SweepPlaces {
            configuration,
            store,
            probe_record,
        };
    }
}

/// What:
///  Run one sweep from the places it is given,
///  with the propagation step the release runs.
/// Why:
///  The release path takes the installed places and a control takes fixtures,
///  and the order the checks and the sweep run in is the same for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = runAt(places);
/// ```
///
/// # Errors
/// The configuration,
/// the propagation step,
/// a failed prerequisite,
/// or the device.
pub fn run_at(places: &SweepPlaces) -> Result<String, String> {
    return run_for_history_event(places, &EventIdentity::of(None, None));
}

/// A filtered history event names at most one request that can override the cost rule.
pub(super) fn run_for_history_event(
    places: &SweepPlaces,
    event: &EventIdentity,
) -> Result<String, String> {
    // What: the propagation step one release run makes, which is the record place under `/run` and this boot's identifier.
    // Why: a mode takes the step as a value, so a control hands in its own and no run reads the step's places twice.
    let step: ThePropagationStep<'static> = ThePropagationStep::release()?;
    return run_at_with_the_step(places, &step, event);
}

/// What:
///  The sweep one event-driven pass reads and runs on this thread.
/// Why:
///  The merge pass and the cost budget ask their pass and their unanswered question
///  through parameterless callbacks owned by the root modes,
///  so the event's places and reader travel to those named functions
///  through this per-thread entry and are removed when the run ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSweepThisThreadIsRunning = { event; configuration; store; boot; reader };
/// ```
struct TheSweepThisThreadIsRunning {
    /// The history event this run answers.
    event: EventIdentity,
    /// The configuration the run read.
    configuration: SweepConfiguration,
    /// The store of recorded identities.
    store: PathBuf,
    /// This boot's kernel identifier.
    boot: String,
    /// The open pool reader across both passes.
    reader: ZfsDatasetReader,
}

/// The sweeps this process is running,
/// one entry per thread that is inside a run.
static THE_SWEEPS_OF_THIS_PROCESS: OnceLock<
    Mutex<HashMap<ThreadId, Box<TheSweepThisThreadIsRunning>>>,
> = OnceLock::new();

/// The map one process starts with,
/// which holds no sweep before the first run.
fn the_sweeps_of_this_process_once() -> Mutex<HashMap<ThreadId, Box<TheSweepThisThreadIsRunning>>> {
    return Mutex::new(HashMap::new());
}

/// What:
///  Take the process-wide map of running sweeps,
///  recovering from a poisoned lock.
/// Why:
///  Another thread's panic while holding the map does not corrupt a map of its own entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweeps = theSweepsOfThisProcess();
/// ```
fn the_sweeps_of_this_process()
-> MutexGuard<'static, HashMap<ThreadId, Box<TheSweepThisThreadIsRunning>>> {
    return THE_SWEEPS_OF_THIS_PROCESS
        .get_or_init(the_sweeps_of_this_process_once)
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
}

/// What:
///  Put one sweep in this thread's entry and remember the entry it displaced.
/// Why:
///  A guard restores the displaced entry on every exit and panic,
///  so a nested run cannot hide the outer run's state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const set = new TheSweepSetForThisThread(sweep); // restores the previous entry on drop
/// ```
struct TheSweepSetForThisThread {
    /// The entry this thread had before this run,
    /// if any.
    previous: Option<Box<TheSweepThisThreadIsRunning>>,
}

impl TheSweepSetForThisThread {
    /// Set this thread's sweep entry and keep the one it displaced.
    fn set(sweep: TheSweepThisThreadIsRunning) -> Self {
        let previous: Option<Box<TheSweepThisThreadIsRunning>> =
            the_sweeps_of_this_process().insert(std::thread::current().id(), Box::new(sweep));
        return Self {
            previous,
        };
    }
}

impl Drop for TheSweepSetForThisThread {
    fn drop(&mut self) {
        let mut sweeps = the_sweeps_of_this_process();
        let _removed: Option<Box<TheSweepThisThreadIsRunning>> =
            sweeps.remove(&std::thread::current().id());
        if let Some(previous) = self.previous.take() {
            let _old: Option<Box<TheSweepThisThreadIsRunning>> =
                sweeps.insert(std::thread::current().id(), previous);
        }
    }
}

/// What:
///  Run one activity over this thread's sweep entry.
/// Why:
///  The entry is removed while the activity runs so a panic in it leaves no stale entry,
///  and put back before the activity's answer returns for the merge pass's second pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSweepThisThreadRunsWith(act) { const sweep = remove(); const answer = act(sweep); put(sweep); return answer; }
/// ```
fn the_sweep_this_thread_runs_with<T>(act: fn(&TheSweepThisThreadIsRunning) -> T) -> T {
    let sweep: Box<TheSweepThisThreadIsRunning> = {
        let mut sweeps = the_sweeps_of_this_process();
        let Some(sweep) = sweeps.remove(&std::thread::current().id()) else {
            panic!("no sweep is running on this thread");
        };
        sweep
    };
    let answer: T = act(sweep.as_ref());
    {
        let mut sweeps = the_sweeps_of_this_process();
        let _old: Option<Box<TheSweepThisThreadIsRunning>> =
            sweeps.insert(std::thread::current().id(), sweep);
    }
    return answer;
}

/// What:
///  Ask whether this event's own clone has an unanswered request.
/// Why:
///  The pass budget asks before admitting an idle event,
///  and the question needs the event,
///  configuration,
///  reader and boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = eventNamesUnansweredRequest(event, configuration.parentDataset, reader, receipts', boot);
/// ```
fn the_sweep_has_unanswered_requests() -> Result<bool, String> {
    return the_sweep_this_thread_runs_with(the_sweep_event_has_unanswered_request);
}

/// The unanswered question over one borrowed sweep entry.
fn the_sweep_event_has_unanswered_request(
    sweep: &TheSweepThisThreadIsRunning
) -> Result<bool, String> {
    let origin_snapshot_receipts: ReceiptsFolder = ReceiptsFolder::at(
        PathBuf::from(crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_places::ORIGIN_SNAPSHOT_RECEIPTS_FOLDER),
        0,
    );
    return event_names_unanswered_request(
        &sweep.event,
        &sweep.configuration.parent_dataset,
        &sweep.reader,
        &ReceiptsFolder::live(),
        &origin_snapshot_receipts,
        sweep.boot.as_str(),
    );
}

fn the_active_budget<'a>(
    now: &'a dyn Fn() -> Result<std::time::Duration, String>
) -> Option<PassBudget<'a>> {
    let limit = ACTIVE_LIMIT?;
    return Some(PassBudget {
        limit,
        unanswered: &the_sweep_has_unanswered_requests,
        now,
    });
}

/// What:
///  The cost rule one delivery runs under,
///  or nothing when it carries no event names.
/// Why:
///  A ZED delivery always names a pool and a dataset,
///  while an invocation without either is a manual sweep an administrator asked for,
///  so the idle-event budget has no event to judge there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const budget = theActiveBudgetForEvent(event, now); // undefined for a delivery naming neither
/// ```
pub(crate) fn the_active_budget_for_event<'a>(
    event: &EventIdentity,
    now: &'a dyn Fn() -> Result<std::time::Duration, String>,
) -> Option<PassBudget<'a>> {
    if event.pool().is_none() && event.dataset().is_none() {
        return None;
    }
    return the_active_budget(now);
}

/// What:
///  Run one pass of the event-driven sweep.
/// Why:
///  The merge pass calls its pass with no arguments on each admitted pass,
///  and this reads the current run's entry and enumerates the clone parent again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return enumerateClones(configuration, store, boot, reader).report();
/// ```
///
/// # Errors
/// The enumeration's own refusal,
/// when it stops before the end.
fn the_sweep_pass() -> Result<String, String> {
    return the_sweep_this_thread_runs_with(the_sweep_event_pass);
}

/// The pass over one borrowed sweep entry.
fn the_sweep_event_pass(sweep: &TheSweepThisThreadIsRunning) -> Result<String, String> {
    let run = enumerate_clones(
        &sweep.configuration,
        sweep.store.as_path(),
        sweep.boot.as_str(),
        &sweep.reader,
    );
    return Ok(run.report());
}

/// What:
///  Run one sweep from the places it is given,
///  with the propagation step it is handed.
/// Why:
///  The release hands in the kernel's calls and the installed record place,
///  and a control hands in a fixture place and a script of acts,
///  so what a control proves is the order this very body runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = runAtWithTheStep(places, step);
/// ```
///
/// # Errors
/// Everything `run_at` refuses.
fn run_at_with_the_step(
    places: &SweepPlaces,
    step: &ThePropagationStep<'_>,
    event: &EventIdentity,
) -> Result<String, String> {
    let mounts: LiveCheckoutMounts = LiveCheckoutMounts;
    let table: LiveMountedDatasets = LiveMountedDatasets;
    let configuration: SweepConfiguration =
        match read_configuration(places.configuration.as_path(), &table) {
            Ok(configuration) => configuration,
            Err(refusal) => return Err(refusal.message()),
        };
    // What: the propagation step's answer, which is the line a person reads first, or the sentence its refusal said.
    // Why: the project chose that the gate's first act sets the checkout's mount private
    // (`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`, "V5: the gate makes the
    // checkout private first"), so nothing this run reads comes before it.
    let said: String = step.run_for(&configuration)?;
    let prepared: PreparedBoot =
        match prepare(&configuration, places.probe_record.as_path(), &mounts) {
            Ok(prepared) => prepared,
            Err(refusal) => return Err(format!("{said}\n{}", refusal.message())),
        };
    let reader: ZfsDatasetReader = match ZfsDatasetReader::open() {
        Ok(reader) => reader,
        Err(error) => {
            return Err(format!(
                "{said}\nthe handler could not open the ZFS device: {error}"
            ));
        }
    };
    let facts: BootFacts = match complete(prepared, &reader, configuration.parent_dataset.as_str())
    {
        Ok(facts) => facts,
        Err(refusal) => return Err(format!("{said}\n{}", refusal.message())),
    };
    debug(
        TAG,
        format!(
            "this boot is {} and the pool {} is ready",
            facts.boot, facts.pool_name
        )
        .as_str(),
    );
    let sweep: TheSweepThisThreadIsRunning = TheSweepThisThreadIsRunning {
        event: event.clone(),
        configuration,
        store: places.store.clone(),
        boot: facts.boot.clone(),
        reader,
    };
    let _set_for_this_thread: TheSweepSetForThisThread = TheSweepSetForThisThread::set(sweep);
    // No failed prerequisite can take the claim or clear another trigger's request.
    let budget: Option<PassBudget<'_>> = the_active_budget_for_event(event, &boot_time);
    let report: String = match run_for_event(&SweepsFolder::live(), budget.as_ref(), the_sweep_pass)
    {
        Ok(report) => report,
        Err(reason) => return Err(format!("{said}\n{reason}")),
    };
    return Ok(format!("{said}\n{report}"));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "attaching_sweep_mode_tests.rs"]
mod tests;
