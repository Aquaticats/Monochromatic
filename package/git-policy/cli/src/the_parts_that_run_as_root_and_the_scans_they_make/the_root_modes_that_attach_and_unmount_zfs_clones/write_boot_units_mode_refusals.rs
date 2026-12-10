//! What:
//!  Why one `write-boot-units` run wrote no file,
//!  one cause per variant,
//!  and the sentence a person reads for each.
//! Why:
//!  The run writes root-owned unit files systemd reads at every boot,
//!  so every way it can stop has to name what it left untouched and what to do
//!  next,
//!  and a refusal that stopped because a file another writer left differs must
//!  read differently from one that stopped because the plan refused a value:
//!  the first is repaired by re-running with `--replace`,
//!  the second by changing the value the place names
//!  (`doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
//!  "Write the units";
//!  `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
//!  "The host setup").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WriteBootUnitsFailure = { kind: 'not-root'; user: number } | { kind: 'no-record'; path } | { kind: 'not-the-recorded-checkout'; asked; recorded } | { kind: 'plan'; refusal } | { kind: 'outside'; path } | { kind: 'differs'; path } | { kind: 'unreadable'; path; reason } | { kind: 'unwritable'; path; reason };
//! ```

use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_facts::UnitTextRefusal;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::record_checkout_mode_record::RecordCheckoutFailure;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::root_mode_caller::NotRootRefusal;
use std::path::PathBuf;

/// What:
///  Every way one `write-boot-units` run wrote nothing.
/// Why:
///  A person repairs each cause differently,
///  so the variants are the repairs:
///  run as root,
///  record the checkout,
///  name the recorded checkout,
///  hand the plan a value a unit line can carry,
///  or ask for the replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Failure = { kind: 'not-root'; effectiveUser: number } | { kind: 'plan'; refusal } | ...;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WriteBootUnitsFailure {
    /// The process is not root,
    /// so it may write no unit file.
    NotRoot {
        /// The effective user the kernel reported.
        effective_user: u32,
    },
    /// The route's checkout record could not be read,
    /// or an account other than root's could write its folder.
    Record(RecordCheckoutFailure),
    /// No record stands at the path,
    /// so nothing proves which checkout these units serve.
    NoRecord {
        /// The path the record is read from.
        path: PathBuf,
    },
    /// The record names a checkout other than the one the caller named.
    NotTheRecordedCheckout {
        /// The checkout the caller named.
        asked: PathBuf,
        /// The checkout the record holds.
        recorded: PathBuf,
    },
    /// The plan refused a value one of its texts would carry.
    Plan(UnitTextRefusal),
    /// The plan names a file outside the folder systemd reads this route's
    /// units from.
    OutsideTheUnitFolder {
        /// The path the plan named.
        path: PathBuf,
    },
    /// A file at one of the plan's paths holds bytes another writer left.
    Differs {
        /// The path whose bytes are not this build's.
        path: PathBuf,
    },
    /// A file at one of the plan's paths could not be read,
    /// so whether it holds this build's text is unknown.
    Unreadable {
        /// The path.
        path: PathBuf,
        /// Why the read gave no answer.
        reason: String,
    },
    /// A file could not be written.
    Unwritable {
        /// The path.
        path: PathBuf,
        /// What the write failed with.
        reason: String,
    },
}

impl WriteBootUnitsFailure {
    /// The refusal in words,
    /// naming the value,
    /// what was left untouched and the way forward.
    pub fn message(&self) -> String {
        return match self {
            WriteBootUnitsFailure::NotRoot {
                effective_user,
            } => NotRootRefusal {
                mode: "write-boot-units",
                nothing: "written, replaced or printed",
                because: "the files it writes are the ones root's boot and shutdown units run, and an account that could write them could make a boot run another program",
                way: "run the mode as root, by hand for this machine's setup",
                effective_user: *effective_user,
            }
            .sentence(),
            WriteBootUnitsFailure::Record(failure) => failure.message(),
            WriteBootUnitsFailure::NoRecord {
                path,
            } => format!(
                "no checkout record stands at {}, and the units name the checkout that record proved against the kernel. Nothing was written. Ways forward: run the mode `record-checkout` as root with that checkout, in the group `{}` answers, which proves the checkout's path, dataset, GUID, container and pool first and writes the record this mode reads.",
                path.display(),
                super::handler_install_paths::root_modes_name()
            ),
            WriteBootUnitsFailure::NotTheRecordedCheckout {
                asked,
                recorded,
            } => format!(
                "the checkout you named is `{}`, and the route's record holds `{}`. Nothing was written. Ways forward: name the recorded checkout, or record the one you named with `record-checkout` if this machine's route moved.",
                asked.display(),
                recorded.display()
            ),
            WriteBootUnitsFailure::Plan(refusal) => format!(
                "{}\nno file was written, because the plan builds every text before it answers one.",
                refusal.message()
            ),
            WriteBootUnitsFailure::OutsideTheUnitFolder {
                path,
            } => format!(
                "the plan names `{}`, which is outside {}, the one folder this mode writes. Nothing was written. Ways forward: run this build's own plan; a path outside that folder is a defect of the build rather than of this machine.",
                path.display(),
                crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::SYSTEM_UNIT_DIRECTORY
            ),
            WriteBootUnitsFailure::Differs {
                path,
            } => format!(
                "{} holds bytes another writer left, and this mode replaces no file nobody asked it to replace. Nothing was written. Ways forward: read that file, and if this build's text is what you want there, run the mode again with `--replace`, which writes this build's text over whatever stands; `{} doctor` prints what the boot setup's checks make of the files that stand.",
                path.display(),
                super::handler_install_paths::root_modes_name()
            ),
            WriteBootUnitsFailure::Unreadable {
                path,
                reason,
            } => format!(
                "{} could not be read ({reason}), so whether it already holds this build's text is unknown. Nothing was written. Ways forward: read that path by hand and give this account access to it, or remove it if it is not a unit file.",
                path.display()
            ),
            WriteBootUnitsFailure::Unwritable {
                path,
                reason,
            } => format!(
                "{} could not be written ({reason}). The files this run wrote before it stand as this build writes them, and every file after it was not tried. Ways forward: give this account write access to that path and run the mode again, which writes only the files that do not stand as this build writes them.",
                path.display()
            ),
        };
    }
}
