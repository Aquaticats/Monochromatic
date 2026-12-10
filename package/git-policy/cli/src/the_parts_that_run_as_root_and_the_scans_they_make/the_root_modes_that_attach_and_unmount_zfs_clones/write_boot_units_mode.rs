//! What:
//!  The `write-boot-units` mode:
//!  the checkout the route's record proved,
//!  the plan this build builds from that checkout,
//!  the files written at the paths systemd reads,
//!  and the `--print` that answers the same texts and writes nothing.
//! Why:
//!  `the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::install_plan` builds every boot and shutdown unit of
//!  the route,
//!  and until this mode existed no command reached it:
//!  a person following the runbook had six file names and no text to write
//!  into them
//!  (`doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
//!  "Write the units";
//!  `package/git-policy/cli/SPEC.md`,
//!  "The boot and shutdown units,
//!  written by one root mode").
//!  The texts stay the release's:
//!  this mode retypes no line,
//!  reads the checkout from the record another root run proved against the
//!  kernel,
//!  and refuses before it writes anything when the plan refuses a value
//!  (`the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_install_plan`,
//!  `# Errors`).
//!  It installs no unit and starts none:
//!  the manager's own re-read of the unit files it holds,
//!  `enable` and the root-owned file's own install are the person's acts,
//!  and the answer says so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = runWith(places, { checkout: '/home/user/Monochromatic', print: false, replace: false }, true, 0);
//! ```

use super::handler_install_paths::{
    CHECKOUT_RECORD_PATH,
    ROOT_MODE_INSTALL_PATH,
};
use super::record_checkout_mode_record::RecordedCheckout;
use super::record_checkout_mode_record_file::read_record;
use super::write_boot_units_mode_refusals::WriteBootUnitsFailure;
use super::write_boot_units_mode_writing::{
    WhatOneFileNeeds,
    what_each_file_needs,
    write_each,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::InstalledUnitFile;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_facts::CheckoutBootFacts;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_install_plan::install_plan;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::SYSTEM_UNIT_DIRECTORY;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::WriteBootUnitsRequest;
use rustix::process::geteuid;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Where one `write-boot-units` run reads and writes,
///  with the installed places by default.
/// Why:
///  the release path reads the record under `/var/lib` and writes the folder
///  systemd reads,
///  and a control hands in a fixture record and a fixture folder,
///  so no control reads this machine's record and none writes under `/etc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Places = { record: '/var/lib/…/git-worktree-clone-checkout.json'; unitRoot: '/etc/systemd/system' };
/// ```
pub struct WriteBootUnitsPlaces {
    /// The checkout record the facts are read from.
    pub record: PathBuf,
    /// The folder that stands in for the plan's own folder,
    /// which is `/etc/systemd/system` for the release and a fixture's folder for a control.
    pub unit_root: PathBuf,
}

impl WriteBootUnitsPlaces {
    /// The installed places,
    /// which is what a person's setup run reaches.
    pub fn installed() -> Self {
        return WriteBootUnitsPlaces {
            record: PathBuf::from(CHECKOUT_RECORD_PATH),
            unit_root: PathBuf::from(SYSTEM_UNIT_DIRECTORY),
        };
    }
}

/// What:
///  Run the mode as the release runs it:
///  as root,
///  against the installed record and the folder systemd reads.
/// Why:
///  the release path takes the installed places,
///  and every control drives `run_with` instead,
///  so this function is the only place the live ones are chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = run({ checkout: '/home/user/Monochromatic', print: false, replace: false });
/// ```
///
/// # Errors
/// Everything `run_with` refuses.
pub fn run(request: &WriteBootUnitsRequest) -> Result<String, WriteBootUnitsFailure> {
    let effective_user = geteuid();
    return run_with(
        &WriteBootUnitsPlaces::installed(),
        request,
        effective_user.is_root(),
        effective_user.as_raw(),
    );
}

/// What:
///  Run the mode from the places,
///  the caller's answer to whether this process is root,
///  and the root the files are written under.
/// Why:
///  the record and the folder are arguments,
///  so a control proves every refusal and both arms of the write without root
///  and without this machine's own record,
///  and the effective user is an argument for the same reason it is one in the
///  record mode:
///  a control cannot set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = runWith(places, request, true, 0);
/// ```
///
/// # Errors
/// Every refusal in `WriteBootUnitsFailure`.
pub fn run_with(
    places: &WriteBootUnitsPlaces,
    request: &WriteBootUnitsRequest,
    running_as_root: bool,
    effective_user: u32,
) -> Result<String, WriteBootUnitsFailure> {
    if !running_as_root {
        return Err(WriteBootUnitsFailure::NotRoot {
            effective_user,
        });
    }
    let recorded: PathBuf = recorded_checkout(places, request)?;
    let facts: CheckoutBootFacts = CheckoutBootFacts {
        checkout: recorded,
        root_file: PathBuf::from(ROOT_MODE_INSTALL_PATH),
        key_unit: None,
    };
    let plan: Vec<InstalledUnitFile> =
        install_plan(&facts, &[]).map_err(WriteBootUnitsFailure::Plan)?;
    if request.print {
        return Ok(printed(&plan));
    }
    return write_plan(places.unit_root.as_path(), &plan, request.replace);
}

/// What:
///  The checkout the route's own record holds,
///  proved to be the one the caller named.
/// Why:
///  the units' lines name that path,
///  so a text built from a checkout nobody recorded would serve a folder this
///  machine's route does not own;
///  the record's read is the same one every reader of the route's checkout
///  asks,
///  which refuses a record another account could write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkout = recordedCheckout(places, request); // throws when no record stands or it names another checkout
/// ```
///
/// # Errors
/// No record,
/// a record that could not be read,
/// and a record that names another checkout.
fn recorded_checkout(
    places: &WriteBootUnitsPlaces,
    request: &WriteBootUnitsRequest,
) -> Result<PathBuf, WriteBootUnitsFailure> {
    let recorded: Option<RecordedCheckout> =
        read_record(places.record.as_path()).map_err(WriteBootUnitsFailure::Record)?;
    let Some(record) = recorded else {
        return Err(WriteBootUnitsFailure::NoRecord {
            path: places.record.clone(),
        });
    };
    if record.checkout != request.checkout {
        return Err(WriteBootUnitsFailure::NotTheRecordedCheckout {
            asked: request.checkout.clone(),
            recorded: record.checkout,
        });
    }
    return Ok(record.checkout);
}

/// What:
///  Write the plan under the root and answer one line per file.
/// Why:
///  each answer names a path systemd reads and whether this run wrote it,
///  which is the list a person compares with `doctor`'s boot setup check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = writePlan('/', plan, false);
/// ```
///
/// # Errors
/// A file another writer left,
/// a path outside the folder and a write that failed.
fn write_plan(
    root: &Path,
    plan: &[InstalledUnitFile],
    replace: bool,
) -> Result<String, WriteBootUnitsFailure> {
    let needs: Vec<WhatOneFileNeeds> = what_each_file_needs(root, plan, replace)?;
    let lines: Vec<String> = write_each(plan, &needs)?;
    let wrote: usize = lines
        .iter()
        .filter(|line| return line.starts_with("wrote: "))
        .count();
    let stood: usize = lines.len() - wrote;
    return Ok(format!(
        "the plan's {} file(s) under {SYSTEM_UNIT_DIRECTORY}: {} written and {} already as this build writes them\n{}\nnothing was loaded or enabled: the manager's own re-read of the unit files it holds and the enabling of the gate are the person's acts, and this mode starts no unit, runs no other program and installs none of the root-owned files",
        plan.len(),
        wrote,
        stood,
        lines.join("\n")
    ));
}

/// What:
///  Every file of the plan,
///  each with its path and its whole text,
///  and nothing written.
/// Why:
///  a person comparing the release's texts with the files that stand,
///  or writing them by hand on a machine this build cannot reach,
///  reads one answer that names every path and holds every line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = printed(plan); // '--- /etc/…\n<text>\n--- /etc/…\n<text>'
/// ```
fn printed(plan: &[InstalledUnitFile]) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(plan.len());
    for file in plan {
        parts.push(format!("--- {}", file.path.display()));
        parts.push(file.text.clone());
    }
    return format!(
        "nothing was written: this is the plan's {} file(s), in the order a setup run writes them\n{}",
        plan.len(),
        parts.join("\n")
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "write_boot_units_mode_tests.rs"]
mod tests;
