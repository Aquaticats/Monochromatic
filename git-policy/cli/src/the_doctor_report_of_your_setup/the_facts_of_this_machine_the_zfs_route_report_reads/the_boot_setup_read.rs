//! What:
//!  Every fact the boot setup's check reads of this machine,
//!  gathered from places and seams a control can hand its own:
//!  the five files this build's plan writes,
//!  each read at its install path,
//!  the key-loading unit the checkout dataset's own reply names,
//!  and every dataset whose mountpoint lies inside the checkout,
//!  with its `canmount` value.
//! Why:
//!  Plan step 19 installs the boot and shutdown units of the route.
//!  The owner's answer V7 asks `doctor` to print the whole setup,
//!  so the check compares this build's own text with the bytes that stand
//!  there and with the property the kernel answers
//!  (`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`,
//!  V1 to V9).
//!  `package/git-policy/cli/SPEC.md` names the boot setup among its checks:
//!  the one plan step 19 installs.
//!  A gate an older release or a hand edit wrote reads exactly like the one
//!  this build writes until the two are compared.
//!  That comparison is the answer the page's last steps promise a person.
//!  Compare the installed gate with what `write-boot-units` actually writes.
//!  Recognize the generator's exact variant for a loader the system manager knows.
//!  A missing dependency and a change to the file are separate findings.
//!  A path nobody could read stays unknown rather than passing:
//!  the check answers that itself.
//!  A list or a reply this file could not read answers the check's unknown.
//!  Nothing here writes anything,
//!  and nothing here opens `/dev/zfs` outside the pool seam:
//!  a control hands in a scripted pool and a fixture's places.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theBootSetupRead({ places, settings, checkout, datasets, unread });
//! ```

/// What one look at one install path answered.
use super::one_look_at_a_path::the_path_state;
/// The key-loading unit this machine's boot starts.
use super::the_machines_pool_answers::the_key_loading_unit;
/// The places every install path is read under.
use super::the_route_places::{KeyUnitFiles, TheRoutePlaces};
/// The unknown a read that failed answers.
use super::the_unknown_a_failed_read_answers::the_unknown_of;
/// The values every unit text of the plan is built from,
/// and one file of it.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_facts::{
    CheckoutBootFacts,
    InstalledUnitFile,
};
/// The gate variant that names the checkout's installed key service.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_gate_unit_text::boot_gate_unit;
/// The plan a setup run writes,
/// which is the text this check compares with the machine.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_install_plan::install_plan;
/// The gate's install path,
/// and the folder every unit of the plan hangs under.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::{
    BOOT_GATE_UNIT_PATH,
    SYSTEM_UNIT_DIRECTORY,
};
/// How much of a unit file this route reads,
/// and the read that refuses a path which is not a plain file.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// Every fact this file answers,
/// and the states one file's path may be in.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::boot_setup_facts::{
    BootSetupFacts,
    FileAtInstallPath,
    NestedDatasetSetting,
    PlannedFileReading,
};
/// The check these facts answer,
/// and the report line a failed read leaves in its place.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckReport,
};
/// One path's state.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::PathState;
/// The path the root-owned file is installed at,
/// which the plan's texts name.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::ROOT_MODE_EXECUTABLE_PATH;
/// Every dataset the gather read,
/// whose checkout entry answers the key-loading unit.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::DatasetFacts;
/// A borrowed path,
/// and the owned ones this file keeps.
use std::path::{
    Path,
    PathBuf,
};

/// Why this build's plan wrote no gate,
/// which is a defect of the plan rather than a state of the machine.
const THE_PLAN_WROTE_NO_GATE: &str =
    "this build's plan wrote no gate unit, so no file of the boot setup could be compared";

/// What:
///  Everything one read of the boot setup takes:
///  the places each install path is read under,
///  the nested settings from the pool walk and the checkout path,
///  the dataset facts the gather already read,
///  and the unknown reports a failed read leaves.
/// Why:
///  A control hands a fixture's places and a scripted pool,
///  so no control reads `/etc/systemd/system` or opens `/dev/zfs`,
///  and the dataset facts travel in:
///  the checkout's own reply is one read the gather already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheBootSetupRead = { places, settings, checkout, datasets, unread };
/// ```
pub(crate) struct TheBootSetupRead<'a> {
    /// The places each install path and the unit folder are read under.
    pub places: &'a TheRoutePlaces,
    /// The settings under the checkout from the walk shared with Sanoid.
    pub settings: Result<Vec<NestedDatasetSetting>, String>,
    /// The checkout's path,
    /// which the plan's texts name and the datasets under it are found by.
    pub checkout: &'a Path,
    /// Every dataset the gather read,
    /// whose checkout entry answers the key-loading unit.
    pub datasets: &'a [DatasetFacts],
    /// The unknown reports a read of this file leaves,
    /// which stand in the check's line's place.
    pub unread: &'a mut Vec<CheckReport>,
}

/// What:
///  The boot setup's facts,
///  read from the places and the pool this call is given.
/// Why:
///  One body reads every fact in the plan's own order,
///  so no reader compares one file's bytes with another file's text,
///  and a check that reads one fact cannot see a second version of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theBootSetupRead({ places, settings, checkout, datasets, unread });
/// ```
pub(crate) fn the_boot_setup_read(reads: TheBootSetupRead<'_>) -> BootSetupFacts {
    // What:     this file's four parts, taken apart so each borrow of the unread list stands on its own.
    // Why:      The report line a failed read leaves is one list, and every part of the read may add to it.
    let TheBootSetupRead {
        places,
        settings,
        checkout,
        datasets,
        unread,
    } = reads;
    let key_unit: Option<String> = the_unit_or_unknown(&places.key_units, datasets, unread);
    let (gate, others): (PlannedFileReading, Vec<PlannedFileReading>) =
        the_planned_files(places, checkout, key_unit.as_deref(), unread);
    let nested: Vec<NestedDatasetSetting> = the_datasets_or_unknown(settings, unread);
    return BootSetupFacts {
        gate,
        others,
        key_unit,
        nested,
    };
}

/// What:
///  Keep the per-dataset loader only if systemd can use its unit file.
/// Why:
///  A machine that loads the key before starting the gate may have no key-loading service.
///  The encryption root alone establishes the possible unit name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return await manager.hasUnitFile(name) ? name : undefined;
/// ```
fn the_available_loader(
    source: &KeyUnitFiles,
    candidate: Option<String>,
) -> Result<Option<String>, String> {
    use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::{
        systemd_dbus::Bus,
        systemd_dbus_manager_calls_and_error_names::EXCHANGE_WAIT,
    };

    let Some(name) = candidate else {
        return Ok(None);
    };
    let available = match source {
        KeyUnitFiles::System => {
            let socket = Path::new("/run/dbus/system_bus_socket");
            let manager = match Bus::connect(socket, EXCHANGE_WAIT) {
                Ok(manager) => manager,
                Err(error) => {
                    return Err(format!(
                        "the key-loading service `{name}` could not be checked on {} ({error:?}). Check the system bus and run doctor again",
                        socket.display()
                    ));
                }
            };
            match manager.unit_file_is_available(&name) {
                Ok(available) => available,
                Err(error) => {
                    return Err(format!(
                        "systemd could not establish whether the key-loading service `{name}` is installed ({error:?}). Check the unit file and run doctor again"
                    ));
                }
            }
        }
        #[cfg(test)]
        KeyUnitFiles::Fixture(answer) => answer.clone()?.as_ref() == Some(&name),
    };
    return Ok(available.then_some(name));
}

/// What:
///  The key-loading unit this machine's boot starts for the checkout,
///  or nothing when there is no encryption root or no available loader.
/// Why:
///  The name comes from the pool,
///  so it is asked where those replies live
///  (`super::the_machines_pool_answers::the_key_loading_unit`).
///  A reply nobody could read leaves the name unproved,
///  and the check answers its own unknown rather than a gate planned without the key lines a boot would need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unit = theUnitOrUnknown(datasets, unread); // 'zfs-load-key@…service' | undefined
/// ```
fn the_unit_or_unknown(
    source: &KeyUnitFiles,
    datasets: &[DatasetFacts],
    unread: &mut Vec<CheckReport>,
) -> Option<String> {
    let available = match the_key_loading_unit(datasets) {
        Ok(candidate) => the_available_loader(source, candidate),
        Err(why) => Err(why),
    };
    return match available {
        Ok(named) => named,
        Err(why) => {
            unread.push(the_unknown_of(Check::ServiceUnit, why.as_str()));
            None
        }
    };
}

/// What:
///  Every dataset whose mountpoint lies inside the checkout,
///  each with the `canmount` value its own reply answered,
///  or no dataset where a read of the pool proved nothing.
/// Why:
///  A listing or reply nobody could read answers the check's own unknown,
///  because a shorter list is a list that passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const under = theDatasetsOrUnknown(settings, unread);
/// ```
fn the_datasets_or_unknown(
    settings: Result<Vec<NestedDatasetSetting>, String>,
    unread: &mut Vec<CheckReport>,
) -> Vec<NestedDatasetSetting> {
    return match settings {
        Ok(nested) => nested,
        Err(why) => {
            unread.push(the_unknown_of(Check::ServiceUnit, why.as_str()));
            Vec::new()
        }
    };
}

/// What:
///  The gate and every other file this build's plan writes,
///  each with what stands at its install path.
/// Why:
///  The installer knows only the checkout and the root executable.
///  A service found by the doctor cannot change what the installer wrote.
///  A plan this build refuses leaves the check unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [gate, others] = thePlannedFiles(places, checkout, keyUnit, unread);
/// ```
fn the_planned_files(
    places: &TheRoutePlaces,
    checkout: &Path,
    key_unit: Option<&str>,
    unread: &mut Vec<CheckReport>,
) -> (PlannedFileReading, Vec<PlannedFileReading>) {
    // What:     the inputs to the installer's plan.
    // Why:      The installer does not open the pool to name a key unit.
    let facts: CheckoutBootFacts = CheckoutBootFacts {
        checkout: checkout.to_path_buf(),
        root_file: PathBuf::from(ROOT_MODE_EXECUTABLE_PATH),
        key_unit: None,
    };
    // What:     the plan's files, or the refusal that stopped it.
    // Why:      A value a systemd line cannot carry is a defect of the inputs, and no file can be compared then.
    let plan: Vec<InstalledUnitFile> = match install_plan(&facts, &[]) {
        Ok(files) => files,
        Err(refusal) => {
            unread.push(the_unknown_of(
                Check::ServiceUnit,
                format!(
                    "this build's plan refused the facts of this machine, so no file of the boot setup could be compared: {}",
                    refusal.message()
                )
                .as_str(),
            ));
            return (
                the_gate_that_was_not_planned(THE_PLAN_WROTE_NO_GATE),
                Vec::new(),
            );
        }
    };
    // What:     the gate's own install path, which the plan's first file carries.
    // Why:      The check reads the provider and the bounds from the gate rather than from any other file.
    let gate_path: &Path = Path::new(BOOT_GATE_UNIT_PATH);
    let mut gate_file: Option<PlannedFileReading> = None;
    let mut others: Vec<PlannedFileReading> = Vec::new();
    for file in plan {
        // What:         one file of the plan with the text it writes and what stands at its path.
        // Why:          The two sides of one comparison travel together, so no reader mixes a file with another text.
        let reading: PlannedFileReading = PlannedFileReading {
            at_the_path: the_file_at(places, file.path.as_path()),
            path: file.path,
            planned_text: file.text,
        };
        if reading.path == gate_path {
            gate_file = Some(reading);
            continue;
        }
        others.push(reading);
    }
    // What:     also recognize the complete gate with both lines for this exact loader.
    // Why:      The installer leaves those lines out. A service can appear after setup.
    //           Only a byte-for-byte match to the generated variant may change the comparison.
    let mut gate = match gate_file {
        Some(gate) => gate,
        None => the_gate_that_was_not_planned(THE_PLAN_WROTE_NO_GATE),
    };
    if let Some(unit) = key_unit
        && let FileAtInstallPath::Content(text) = &gate.at_the_path
        && *text != gate.planned_text
        && let Ok(with_loader) = boot_gate_unit(&CheckoutBootFacts {
            key_unit: Some(String::from(unit)),
            ..facts
        })
        && with_loader == *text
    {
        gate.planned_text = with_loader;
    }
    return (gate, others);
}

/// What:
///  A gate the plan did not write,
///  which the check's unknown stands in place of.
/// Why:
///  The check reads its lines from the gate's own text,
///  and a plan without one proves nothing about the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gate = theGateThatWasNotPlanned('…'); // { path: BOOT_GATE_UNIT_PATH, plannedText: '', atThePath: { kind: 'unreadable', why } }
/// ```
fn the_gate_that_was_not_planned(why: &str) -> PlannedFileReading {
    return PlannedFileReading {
        path: PathBuf::from(BOOT_GATE_UNIT_PATH),
        planned_text: String::new(),
        at_the_path: FileAtInstallPath::Unreadable {
            why: String::from(why),
        },
    };
}

/// What:
///  What stands at one file's install path,
///  read under the places this call is given.
/// Why:
///  The plan names the path systemd reads,
///  and a fixture stands its own folder in for that root,
///  so the read and the report name the same file on a live machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = theFileAt(places, '/etc/systemd/system/x.service'); // { kind: 'content', text } | { kind: 'absent' } | …
/// ```
fn the_file_at(
    places: &TheRoutePlaces,
    planned: &Path,
) -> FileAtInstallPath {
    // What:     the file's own components after the unit folder, which is the one part a fixture root does not replace.
    // Why:      Joining the whole plan path would replace the fixture's root with `/etc`, and the read would land on this machine.
    let relative: &Path = match planned.strip_prefix(SYSTEM_UNIT_DIRECTORY) {
        Ok(rest) => rest,
        Err(_) => {
            return FileAtInstallPath::Unreadable {
                why: format!(
                    "{} is not under {SYSTEM_UNIT_DIRECTORY}, so this build's plan named a path systemd does not read",
                    planned.display()
                ),
            };
        }
    };
    let path: PathBuf = places.system_unit_directory.join(relative);
    return match the_path_state(path.as_path()) {
        PathState::Absent => FileAtInstallPath::Absent,
        PathState::Unreadable {
            why,
        } => FileAtInstallPath::Unreadable {
            why,
        },
        PathState::Directory {
            ..
        } => FileAtInstallPath::WrongKind {
            found: String::from("a folder"),
        },
        PathState::WrongKind {
            found,
        } => FileAtInstallPath::WrongKind {
            found,
        },
        PathState::File {
            ..
        } => the_text_at(path.as_path()),
    };
}

/// What:
///  The bytes standing at one planned file's path,
///  or the reason they could not be read.
/// Why:
///  The check names the first line two texts differ at,
///  so the machine's side is the whole text,
///  and a read that refused is unknown.
///  A file whose bytes are not text reads with each such byte replaced,
///  which is still a text that differs from the plan's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const content = theTextAt('/etc/systemd/system/x.service'); // { kind: 'content', text } | { kind: 'unreadable', why }
/// ```
fn the_text_at(path: &Path) -> FileAtInstallPath {
    // What:     the file's bytes, read only when the handle is a plain file and never past this route's bound.
    // Why:      A unit path swapped for a pipe would otherwise wait for a writer that may never come.
    let bytes: Vec<u8> = match read_plain_file(path, SMALL_FILE_LIMIT) {
        Ok(read) => read,
        Err(error) => {
            return FileAtInstallPath::Unreadable {
                why: error.to_string(),
            };
        }
    };
    return FileAtInstallPath::Content(String::from_utf8_lossy(bytes.as_slice()).into_owned());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_boot_setup_read_tests.rs"]
mod tests;
