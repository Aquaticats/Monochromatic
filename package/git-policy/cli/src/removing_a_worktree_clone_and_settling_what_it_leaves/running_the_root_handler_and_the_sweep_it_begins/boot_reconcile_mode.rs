//! What:
//!  The boot unit's reconciliation:
//!  the start-time compatibility gate the dispatch ran,
//!  this boot's start-probe record,
//!  the keys and the checkout,
//!  the identity of its worktrees folder,
//!  the durable intent of every clone,
//!  and this boot's readiness.
//! Why:
//!  ZED alone cannot order a sweep after the checkout is ready,
//!  so a systemd unit runs this mode at boot
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Boot and shutdown unit";
//!  the build order is `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 8).
//!  The mode's order is the design's:
//!  its own checks,
//!  then the sweep,
//!  then this boot's readiness record,
//!  which is what step 19's unit makes a boot wait for.
//!  The project adopted one deviation with its veto open:
//!  a `running` record is published before the sweep as well,
//!  so a crash mid-sweep leaves a state `doctor` can show,
//!  while the design's sentence names only the publish after the reconciliation
//!  (`doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
//!  "Adopted with the project's veto open").
//!  A readiness record published instead of a failed prerequisite would promise a route the boot does not have:
//!  a failed prerequisite therefore publishes nothing and authorizes no attachment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const report = run(); // the readiness line, then the sweep's report
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::SweepsFolder;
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
use super::sweep_run::SweepRun;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::pass_mark::{
    remove_the_mark,
    remove_the_waiting_request_mark,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    HeldWorktreesParent,
    SLOT_IDENTITY_STORE_PATH,
    hold_the_worktrees_parent,
    publish_parent_identity_under_root_control,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::CONFIGURATION_PATH;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_record::probe_record_path;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    ReadinessFile,
    ReadinessRecord,
    ReadyState,
    SweepState,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_folders_record::RootFoldersFile;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_folders_record_text::RootFoldersRecord;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_folders::prepare_base;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_places::OriginSnapshotMountPlaces;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use std::path::{Path, PathBuf};

/// Module tag for diagnostics.
const TAG: &str = "bootReconcileMode";

/// What:
///  Where one reconciliation reads and writes,
///  with the installed paths by default.
/// Why:
///   The unit runs the installed configuration and the store under `/var/lib`,
///  while a control hands in fixtures,
///  so the places are one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReconcilePlaces = { configuration: string; store: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReconcilePlaces {
    /// The root-owned handler configuration.
    pub configuration: PathBuf,
    /// The store of recorded identities.
    pub store: PathBuf,
    /// The start probe's record,
    /// which every run that makes a raw request reads first.
    pub probe_record: PathBuf,
}

impl ReconcilePlaces {
    /// The installed places.
    pub fn installed() -> Self {
        return ReconcilePlaces {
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
        return ReconcilePlaces {
            configuration,
            store,
            probe_record,
        };
    }
}

/// What:
///  Run the reconciliation against the given places and readiness file,
///  with the propagation step the release runs.
/// Why:
///  The release path takes the installed places and a control takes fixtures,
///  and the order the checks and the sweep and the two readiness writes run in is the same for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = runAt(places, readiness);
/// ```
///
/// # Errors
/// The configuration,
/// the propagation step,
/// a failed prerequisite,
/// the device,
/// or a readiness record the writer would not read back.
pub fn run_at(
    places: &ReconcilePlaces,
    readiness: &ReadinessFile,
) -> Result<String, String> {
    // What: the propagation step one release run makes, which is the record place under `/run` and this boot's identifier.
    // Why: a mode takes the step as a value, so a control hands in its own and no run reads the step's places twice.
    let step: ThePropagationStep<'static> = ThePropagationStep::release()?;
    return run_at_with_the_step(places, readiness, &step);
}

/// What:
///  Run the reconciliation against the given places and readiness file,
///  with the propagation step it is handed.
/// Why:
///  The release hands in the kernel's calls and the installed record place,
///  and a control hands in a fixture place and a script of acts,
///  so what a control proves is the order this very body runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = runAtWithTheStep(places, readiness, step);
/// ```
///
/// # Errors
/// Everything `run_at` refuses.
fn run_at_with_the_step(
    places: &ReconcilePlaces,
    readiness: &ReadinessFile,
    step: &ThePropagationStep<'_>,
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
    // checkout private first"), so everything else this run says is read after that answer.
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
                "{said}\nthe handler could not open the ZFS device, so this boot's clones are not reconciled: {error}"
            ));
        }
    };
    let facts: BootFacts = match complete(prepared, &reader, configuration.parent_dataset.as_str())
    {
        Ok(facts) => facts,
        Err(refusal) => return Err(format!("{said}\n{}", refusal.message())),
    };
    match record_or_check_the_parent(facts.checkout.as_path(), places.store.as_path()) {
        Ok(()) => {}
        Err(reason) => return Err(format!("{said}\n{reason}")),
    }
    // What: root writes what it could make of its folders into its own record beside the v1 readiness record.
    // Why:  the v1 record keeps its exact shape for a mixed install, and doctor alone reads this one; a missing one is no finding.
    let folders_file: RootFoldersFile =
        RootFoldersFile::at(readiness.directory().to_path_buf(), readiness.owner());
    if let Err(refusal) = folders_file.publish(&folders_record(&facts)) {
        warn(TAG, refusal.as_str());
    }
    match readiness.publish(&record_of(&facts, SweepState::Running)) {
        Ok(()) => {}
        Err(refusal) => return Err(format!("{said}\n{}", refusal.message())),
    }
    let opening: String = before_boot_enumeration(&SweepsFolder::live(), said);
    let run: SweepRun = enumerate_clones(
        &configuration,
        places.store.as_path(),
        facts.boot.as_str(),
        &reader,
    );
    let state: SweepState = if run.completed() && run.failed() == 0 {
        SweepState::Finished
    } else {
        SweepState::Failed
    };
    if state == SweepState::Failed {
        warn(TAG, run.summary().as_str());
    }
    match readiness.publish(&record_of(&facts, state)) {
        Ok(()) => {}
        Err(refusal) => return Err(format!("{opening}\n{}", refusal.message())),
    }
    debug(TAG, "this boot's readiness is published after the sweep");
    return Ok(format!(
        "{opening}\n{}\n{}",
        readiness_line(&facts, state),
        run.report()
    ));
}

/// What:
///  Publish the first worktrees parent identity or check the one already there.
/// Why:
///  The pool,
///  checkout mount and its covered entry have passed their checks.
///  Even with no clones yet,
///  the first event needs a parent it can compare.
///  Hold the first folder while looking it up again before publication.
///  Only an administrator's adoption can replace a different recorded folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordOrCheckTheParent(checkout, store);
/// ```
///
/// # Errors
/// Refuses a failed or changing walk and any store the boot cannot safely use.
fn record_or_check_the_parent(
    checkout: &Path,
    store: &Path,
) -> Result<(), String> {
    let held: HeldWorktreesParent = match hold_the_worktrees_parent(checkout) {
        Ok(held) => held,
        Err(refusal) => return Err(refusal.message()),
    };
    let fresh: HeldWorktreesParent = match hold_the_worktrees_parent(checkout) {
        Ok(fresh) => fresh,
        Err(refusal) => return Err(refusal.message()),
    };
    if held.identity != fresh.identity {
        return Err(format!(
            "the worktrees folder under {} changed during boot setup. No parent record was written. Check the folder and run reconciliation again once it is stable.",
            checkout.display()
        ));
    }
    return match publish_parent_identity_under_root_control(store, &held.identity, &fresh.identity)
    {
        Ok(()) => Ok(()),
        Err(refusal) => Err(refusal.message()),
    };
}

/// What:
///  The root half's folders record for this boot.
/// Why:
///  `prepare_base` makes and proves every folder the origin snapshot mount route needs,
///  so its answer is what the installed root half knows about its folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = foldersRecord(facts);
/// ```
fn folders_record(facts: &BootFacts) -> RootFoldersRecord {
    let (state, detail): (ReadyState, String) =
        match prepare_base(&OriginSnapshotMountPlaces::live(), None) {
            Ok(_folders) => (ReadyState::Ready, String::new()),
            Err(refusal) => (ReadyState::NotReady, refusal),
        };
    return RootFoldersRecord {
        boot: facts.boot.clone(),
        state,
        detail,
        time: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
    };
}

/// What:
///  This boot's readiness record,
///  built from the facts the checks read.
/// Why:
///  The record's fields are exactly those facts,
///  and a field longer than the record's bound is refused before the writer is asked,
///  so a record the reader would refuse is never published.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = recordOf(facts, 'finished', 'none');
/// ```
fn record_of(
    facts: &BootFacts,
    sweep_state: SweepState,
) -> ReadinessRecord {
    return ReadinessRecord {
        boot: facts.boot.clone(),
        pool_name: facts.pool_name.clone(),
        pool_state: facts.pool_state,
        checkout_path: facts.checkout.display().to_string(),
        checkout_state: facts.checkout_state,
        sweep_nonce: None,
        sweep_state,
        time: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
    };
}

/// The one line the mode says about the readiness it published.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `readiness published for boot ${boot} with the sweep ${state}`;
/// ```
fn readiness_line(
    facts: &BootFacts,
    state: SweepState,
) -> String {
    return format!(
        "this boot's readiness is published: boot {}, pool {} {}, checkout {} {}, sweep {}. Managed attaches are admitted only when both the pool and the checkout are ready for this boot.",
        facts.boot,
        facts.pool_state.word(),
        facts.pool_name,
        facts.checkout_state.word(),
        facts.checkout.display(),
        state.word()
    );
}

/// What:
///  A boot pass covers a request already waiting for the event handler.
/// Why:
///  Boot must never wait for another pass or remove the mark when its own checks fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const opening = beforeBootEnumeration(folder, propagationReport);
/// ```
fn before_boot_enumeration(
    folder: &SweepsFolder,
    propagation: String,
) -> String {
    // Only touch a mark in the route's own verified folder, even when no event has used it yet.
    if let Err(reason) = folder.prepare() {
        return format!(
            "{propagation}\n{reason}. Boot reconciliation continues without clearing a pending sweep."
        );
    }
    let mut report: String = propagation;
    if let Err(reason) = remove_the_waiting_request_mark(folder) {
        report = format!(
            "{report}\n{reason}. Boot reconciliation continues. A later event may repeat the sweep."
        );
    }
    if let Err(reason) = remove_the_mark(folder) {
        report = format!(
            "{report}\n{reason}. Boot reconciliation continues. A later event may repeat the sweep."
        );
    }
    return report;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "boot_reconcile_mode_tests.rs"]
mod tests;
