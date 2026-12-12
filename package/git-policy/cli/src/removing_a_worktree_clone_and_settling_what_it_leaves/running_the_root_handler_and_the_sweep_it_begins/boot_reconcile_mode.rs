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
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::per_slot_root_claim::SlotClaimDirectory;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_step_before_a_sweep::ThePropagationStep;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_checkout_mount::LiveCheckoutMounts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::{
    SweepConfiguration,
    read_configuration,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_first_attach::LiveFirstAttach;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_preconditions::{
    BootFacts,
    PreparedBoot,
    complete,
    prepare,
};
use super::sweep_run::{
    SweepRun,
    sweep,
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
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_standing_mounts::LiveStandingMounts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::SweepContext;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    ReadinessFile,
    ReadinessRecord,
    ReceiptsFolder,
    SweepState,
};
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
        read_configuration(places.configuration.as_path(), &table)
            .map_err(|refusal| return refusal.message())?;
    // What: the propagation step's answer, which is the line a person reads first, or the sentence its refusal said.
    // Why: the project chose that the gate's first act sets the checkout's mount private
    // (`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`, "V5: the gate makes the
    // checkout private first"), so everything else this run says is read after that answer.
    let said: String = step.run_for(&configuration)?;
    let prepared: PreparedBoot = prepare(&configuration, places.probe_record.as_path(), &mounts)
        .map_err(|refusal| return format!("{said}\n{}", refusal.message()))?;
    let reader: ZfsDatasetReader = ZfsDatasetReader::open().map_err(|error| {
        return format!(
            "{said}\nthe handler could not open the ZFS device, so this boot's clones are not reconciled: {error}"
        );
    })?;
    let facts: BootFacts = complete(prepared, &reader, configuration.parent_dataset.as_str())
        .map_err(|refusal| return format!("{said}\n{}", refusal.message()))?;
    record_or_check_the_parent(facts.checkout.as_path(), places.store.as_path())
        .map_err(|reason| return format!("{said}\n{reason}"))?;
    let boot: String = facts.boot.clone();
    readiness
        .publish(&record_of(&facts, SweepState::Running))
        .map_err(|refusal| return format!("{said}\n{}", refusal.message()))?;
    let said: String = before_boot_enumeration(&SweepsFolder::live(), said);
    let receipts: ReceiptsFolder = ReceiptsFolder::live();
    let claims: SlotClaimDirectory = SlotClaimDirectory::live();
    let clock = || {
        return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso();
    };
    let standing: LiveStandingMounts = LiveStandingMounts::read();
    // The step asks this same reader when the walk stops at a slot that already stands on this clone's own mount, so one
    // copy of the kernel's table answers both the answer before the walk and the answer at it.
    let attach: crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step::RealAttachStep<
        '_,
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step_calls::RealRollbackCalls,
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step_calls::RealCloneMountCall,
    > = crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step::RealAttachStep::release(&standing);
    let first_attach: LiveFirstAttach = LiveFirstAttach::live();
    let context: SweepContext<'_> = SweepContext {
        parent_dataset: configuration.parent_dataset.as_str(),
        checkout: configuration.checkout.as_path(),
        checkout_dataset: configuration.checkout_dataset.as_str(),
        store: places.store.as_path(),
        claims: &claims,
        receipts: &receipts,
        boot: boot.as_str(),
        time: &clock,
        reader: &reader,
        attach: &attach,
        first_attach: &first_attach,
        standing: &standing,
    };
    let run: SweepRun = sweep(&context);
    let state: SweepState = if run.completed() && run.failed() == 0 {
        SweepState::Finished
    } else {
        SweepState::Failed
    };
    if state == SweepState::Failed {
        warn(TAG, run.summary().as_str());
    }
    readiness
        .publish(&record_of(&facts, state))
        .map_err(|refusal| return format!("{said}\n{}", refusal.message()))?;
    debug(TAG, "this boot's readiness is published after the sweep");
    return Ok(format!(
        "{said}\n{}\n{}",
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
    let held: HeldWorktreesParent =
        hold_the_worktrees_parent(checkout).map_err(|refusal| return refusal.message())?;
    let fresh: HeldWorktreesParent =
        hold_the_worktrees_parent(checkout).map_err(|refusal| return refusal.message())?;
    if held.identity != fresh.identity {
        return Err(format!(
            "the worktrees folder under {} changed during boot setup. No parent record was written. Check the folder and run reconciliation again once it is stable.",
            checkout.display()
        ));
    }
    return publish_parent_identity_under_root_control(store, &held.identity, &fresh.identity)
        .map_err(|refusal| return refusal.message());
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
    _folder: &SweepsFolder,
    propagation: String,
) -> String {
    return propagation;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "boot_reconcile_mode_tests.rs"]
mod tests;
