//! What:
//!  The clone-mount sweep:
//!  what ZED's own start runs when it hands the program no argument,
//!  and what `boot-reconcile` runs after its own checks.
//! Why:
//!  The sweep enumerates the pinned parent's clone datasets,
//!  reads each clone's durable mount intent and attaches only what that intent
//!  asks for
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "ZED reconciliation and mount safety",
//!  "Requests,
//! results and ordering";
//!  it is plan step 8).
//!  Before any attach it reads this boot's start-probe record,
//!  the pool and the checkout,
//!  because a failed prerequisite authorizes no attachment.
//!  It reads `.parent` and the record of each slot it reaches and lists no
//!  name:
//!  one folder listing per run is what the accepted design's choice 9 does not
//!  take,
//!  and a staging file a killed writer left is the adoption's and plan step 18's
//!  `doctor`'s to remove
//!  (`doc/decision/cli-git-zfs-slot-identity-store-format.md`,
//!  "Who removes a killed writer's staging file").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const report = run(); // the run's summary and one line per clone it reached
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::CONFIGURATION_PATH;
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
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::SLOT_IDENTITY_STORE_PATH;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_record::probe_record_path;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_standing_mounts::LiveStandingMounts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::SweepContext;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use std::path::PathBuf;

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
    // What: the propagation step one release run makes, which is the record place under `/run` and this boot's identifier.
    // Why: a mode takes the step as a value, so a control hands in its own and no run reads the step's places twice.
    let step: ThePropagationStep<'static> = ThePropagationStep::release()?;
    return run_at_with_the_step(places, &step);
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
) -> Result<String, String> {
    let mounts: LiveCheckoutMounts = LiveCheckoutMounts;
    let table: LiveMountedDatasets = LiveMountedDatasets;
    let configuration: SweepConfiguration =
        read_configuration(places.configuration.as_path(), &table)
            .map_err(|refusal| return refusal.message())?;
    // What: the propagation step's answer, which is the line a person reads first, or the sentence its refusal said.
    // Why: the project chose that the gate's first act sets the checkout's mount private
    // (`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`, "V5: the gate makes the
    // checkout private first"), so nothing this run reads comes before it.
    let said: String = step.run_for(&configuration)?;
    let prepared: PreparedBoot = prepare(&configuration, places.probe_record.as_path(), &mounts)
        .map_err(|refusal| return format!("{said}\n{}", refusal.message()))?;
    let reader: ZfsDatasetReader = ZfsDatasetReader::open().map_err(|error| {
        return format!("{said}\nthe handler could not open the ZFS device: {error}");
    })?;
    let facts: BootFacts = complete(prepared, &reader, configuration.parent_dataset.as_str())
        .map_err(|refusal| return format!("{said}\n{}", refusal.message()))?;
    debug(
        TAG,
        format!(
            "this boot is {} and the pool {} is ready",
            facts.boot, facts.pool_name
        )
        .as_str(),
    );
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
        boot: facts.boot.as_str(),
        time: &clock,
        reader: &reader,
        attach: &attach,
        first_attach: &first_attach,
        standing: &standing,
    };
    let run: SweepRun = sweep(&context);
    return Ok(format!("{said}\n{}", run.report()));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "attaching_sweep_mode_tests.rs"]
mod tests;
