//! What:
//!  The facts plan steps 19 and 20's checks read,
//!  at the state a healthy machine shows:
//!  a protected covered entry,
//!  every boot file installed unchanged beside a `canmount=noauto` dataset,
//!  and a Sanoid comparison that found nothing.
//! Why:
//!  every check takes its facts as a value,
//!  so one healthy set lets each control change exactly the field it judges,
//!  and the values are the ones this machine's design states rather than a made-up route.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = healthyRouteFacts(); facts.bootSetup.nested[0].canmount = 1;
//! const line = route_checks(facts).find((one) => one.check === 'service-unit');
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::ControlHome;
use super::boot_protection_checks::BootProtectionFacts;
use super::cancel_command_checks::CancelCommandFacts;
use super::check_outcome::{
    CheckOutcome,
    pass,
};
/// The checkout record's facts and the three states one read of it answers.
use super::checkout_record_checks::{
    CheckoutRecordFacts,
    TheRecordAtThePath,
};
use super::route_test_facts_names::{
    ACCOUNT,
    CHECKOUT,
    CHECKOUT_DATASET,
    CONTAINER_DATASET,
    POOL,
};
use super::sanoid_report::SanoidReport;
use super::zfs_checks_limits::{
    CANMOUNT_NOAUTO,
    CANMOUNT_PROPERTY,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_facts::{
    CheckoutBootFacts,
    InstalledUnitFile,
    NestedDatasetMount,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_install_plan::install_plan;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::BOOT_GATE_UNIT_PATH;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::boot_setup_facts::{
    BootSetupFacts,
    FileAtInstallPath,
    NestedDatasetSetting,
    PlannedFileReading,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_read::CoveredEntryFacts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::{
    CHECKOUT_RECORD_PATH,
    ROOT_MODE_INSTALL_PATH,
};
/// The record's own format version,
/// and the record as its reader answers one.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::record_checkout_mode_record::{
    RECORD_VERSION,
    RecordedCheckout,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::PropertyValue;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::{
    CANCEL_COMMAND_WORD,
    usage,
};
use std::path::PathBuf;

/// The dataset this machine kept inside the checkout until 2026-11-30,
/// as the owner's answer V4 names it;
/// the name stands in these fixtures only now.
const NESTED_DATASET: &str = "zpcachyos/nosnap/vm-builder-output";

/// The mountpoint that dataset is mounted at.
const NESTED_MOUNTPOINT: &ControlHome =
    &ControlHome::named("user", "Monochromatic/package/vm-builder/cli/output");

/// The covered entry of an unmounted,
/// immutable,
/// account-owned checkout.
pub(crate) fn healthy_boot_protection() -> BootProtectionFacts {
    return BootProtectionFacts {
        entry: Ok(CoveredEntryFacts {
            device: 42,
            inode: 1001,
            owner: ACCOUNT,
            mode: 0o040755,
            directory: true,
            immutable: true,
            attributes_reported: true,
            same_device_as_parent: true,
        }),
        wanted_owner: ACCOUNT,
    };
}

/// The GUID the healthy record names,
/// as decimal digits the way the record writes one.
/// It stands for no dataset's GUID,
/// because the record's GUID is read from a dataset and no control here opens a pool.
pub(crate) const THE_RECORDED_GUID: &str = "17492315886244000624";

/// The checkout record of a machine whose recording run wrote it:
/// this repository's checkout on the checkout dataset,
/// beside the clone container,
/// in the pool both are in.
pub(crate) fn healthy_checkout_record() -> CheckoutRecordFacts {
    return CheckoutRecordFacts {
        path: PathBuf::from(CHECKOUT_RECORD_PATH),
        checkout: PathBuf::from(CHECKOUT),
        reading: TheRecordAtThePath::Recorded(RecordedCheckout {
            version: RECORD_VERSION,
            checkout: PathBuf::from(CHECKOUT),
            dataset: String::from(CHECKOUT_DATASET),
            guid: String::from(THE_RECORDED_GUID),
            container: String::from(CONTAINER_DATASET),
            pool: String::from(POOL),
        }),
    };
}

/// The values the setup's unit texts are built from,
/// as the design states them on this machine.
fn boot_facts() -> CheckoutBootFacts {
    return CheckoutBootFacts {
        checkout: PathBuf::from(CHECKOUT),
        root_file: PathBuf::from(ROOT_MODE_INSTALL_PATH),
        key_unit: None,
    };
}

/// The one dataset inside the checkout,
/// as the plan is given it.
fn nested_mount() -> NestedDatasetMount {
    return NestedDatasetMount {
        dataset: String::from(NESTED_DATASET),
        mountpoint: PathBuf::from(NESTED_MOUNTPOINT),
        slug: String::from("output"),
    };
}

/// The one dataset inside the checkout,
/// set the way V4 decides.
fn nested() -> NestedDatasetSetting {
    return NestedDatasetSetting {
        dataset: String::from(NESTED_DATASET),
        canmount: PropertyValue::Number(CANMOUNT_NOAUTO),
    };
}

/// The healthy boot setup:
/// every file this build's plan writes installed unchanged,
/// and the dataset under the checkout `canmount=noauto`.
pub(crate) fn healthy_boot_setup() -> BootSetupFacts {
    let plan: Vec<InstalledUnitFile> =
        install_plan(&boot_facts(), &[nested_mount()]).expect("the route's own plan");
    let gate_path: PathBuf = PathBuf::from(BOOT_GATE_UNIT_PATH);
    let mut gate: Option<PlannedFileReading> = None;
    let mut others: Vec<PlannedFileReading> = Vec::new();
    for file in plan {
        let reading: PlannedFileReading = PlannedFileReading {
            at_the_path: FileAtInstallPath::Content(file.text.clone()),
            path: file.path,
            planned_text: file.text,
        };
        if reading.path == gate_path {
            gate = Some(reading);
        } else {
            others.push(reading);
        }
    }
    return BootSetupFacts {
        gate: gate.expect("the plan writes the gate"),
        others,
        key_unit: None,
        nested: vec![nested()],
    };
}

/// The cancel command's facts,
/// read from the command's own grammar,
/// which is the copy the wiring run also reads.
pub(crate) fn healthy_cancel_command() -> CancelCommandFacts {
    let text: String = usage();
    let first_line: String = String::from(text.lines().next().expect("the usage has a line"));
    return CancelCommandFacts {
        word: String::from(CANCEL_COMMAND_WORD),
        usage_line: first_line,
    };
}

/// The Sanoid comparison of a machine whose configuration and tree agree,
/// with no drift and no correction below the line.
pub(crate) fn healthy_sanoid() -> SanoidReport {
    let outcome: CheckOutcome = pass(format!(
        "every dataset under the recursive ancestor is covered, the dataset the coverage names as excluded carries `{CANMOUNT_PROPERTY}` beside its section, and the store lies under a dataset the coverage reaches"
    ));
    return SanoidReport::new(outcome, Vec::new());
}
