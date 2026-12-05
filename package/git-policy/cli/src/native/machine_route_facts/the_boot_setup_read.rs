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
//!  The plan is built here from the machine's own facts,
//!  so a gate for a machine with a key-loading unit is compared with the gate
//!  that machine's own boot could use.
//!  A path nobody could read stays unknown rather than passing:
//!  the check answers that itself.
//!  A list or a reply this file could not read answers the check's unknown.
//!  Nothing here writes anything,
//!  and nothing here opens `/dev/zfs` outside the pool seam:
//!  a control hands in a scripted pool and a fixture's places.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theBootSetupRead({ places, pool, layout, datasets, unread }); // { gate, others, keyUnit, nested }
//! ```

/// What one look at one install path answered.
use super::one_look_at_a_path::the_path_state;
/// The kernel's answers,
/// which a control scripts.
use super::the_machines_pool_answers::TheMachinesPool;
/// The places every install path is read under.
use super::the_route_places::TheRoutePlaces;
/// The unknown a read that failed answers.
use super::the_unknown_a_failed_read_answers::the_unknown_of;
/// The values every unit text of the plan is built from,
/// and one file of it.
use crate::checkout_boot_units::boot_unit_facts::{
    CheckoutBootFacts,
    InstalledUnitFile,
};
/// The plan a setup run writes,
/// which is the text this check compares with the machine.
use crate::checkout_boot_units::boot_unit_install_plan::install_plan;
/// The gate's install path,
/// the folder every unit hangs under,
/// and the generator's key-loading unit name.
use crate::checkout_boot_units::boot_unit_names::{
    BOOT_GATE_UNIT_PATH,
    SYSTEM_UNIT_DIRECTORY,
    key_load_unit_name,
};
/// Every fact this file answers,
/// and the three states one file's path may be in.
use crate::doctor_zfs_route::boot_setup_facts::{
    BootSetupFacts,
    FileAtInstallPath,
    NestedDatasetSetting,
    PlannedFileReading,
};
/// The check these facts answer,
/// and the report line a failed read leaves in its place.
use crate::doctor_zfs_route::check_outcome::{
    Check,
    CheckReport,
};
/// One path's state,
/// and the root-owned file every unit line starts.
use crate::doctor_zfs_route::handler_checks::PathState;
/// The path the root-owned file is installed at,
/// which the plan's texts name.
use crate::doctor_zfs_route::handler_checks_paths_and_modes::ROOT_MODE_EXECUTABLE_PATH;
/// One dataset of the route and its role,
/// which names the checkout the key unit is read from.
use crate::doctor_zfs_route::zfs_checks_dataset_roles::{
    DatasetFacts,
    DatasetRole,
};
/// The two values `encryption` and `canmount` are judged against.
use crate::doctor_zfs_route::zfs_checks_limits::{
    CANMOUNT_PROPERTY,
    ENCRYPTION_OFF,
};
/// What one dataset's read answered.
use crate::doctor_zfs_route::zfs_checks_reading::Reading;
/// How much of a unit file this route reads,
/// and the read that refuses a path which is not a plain file.
use crate::foundation::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The three names the route's layout holds.
use crate::worktree_clone_mount_handler::sweep_configuration::SweepConfiguration;
/// One dataset's facts,
/// the property its mountpoint is read from,
/// and the property a dataset names its encryption root in.
use crate::worktree_clone_mount_handler::sweep_dataset_facts::{
    CloneObjectFacts,
    ENCRYPTION_ROOT_PROPERTY,
    MOUNTPOINT_PROPERTY,
    value_of,
};
/// The bound one listing takes,
/// which is also how many datasets this walk visits.
use crate::worktree_clone_mount_handler::sweep_dataset_reader::MAXIMUM_CHILDREN;
/// A queue of dataset names to visit,
/// which keeps the walk's own order.
use std::collections::VecDeque;
/// A borrowed path,
/// and the owned ones this file keeps.
use std::path::{
    Path,
    PathBuf,
};

/// Why the checkout dataset's own facts are not in the gather,
/// which leaves the key unit unproved.
const THE_CHECKOUT_IS_NOT_IN_THE_GATHER: &str = "the gather's dataset list holds no checkout dataset, so the key-loading unit a boot would start for it cannot be named";

/// What OpenZFS answers for a dataset's encryption root when it has none.
const NO_ENCRYPTION_ROOT: &str = "-";

/// Why this build's plan wrote no gate,
/// which is a defect of the plan rather than a state of the machine.
const THE_PLAN_WROTE_NO_GATE: &str =
    "this build's plan wrote no gate unit, so no file of the boot setup could be compared";

/// What:
///  Everything one read of the boot setup takes:
///  the places each install path is read under,
///  the kernel's answers,
///  the route's layout,
///  the dataset facts the gather already read,
///  and the unknown reports a failed read leaves.
/// Why:
///  A control hands a fixture's places and a scripted pool,
///  so no control reads `/etc/systemd/system` or opens `/dev/zfs`,
///  and the dataset facts travel in because the checkout's own reply is one
///  read the gather makes once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheBootSetupRead = { places, pool, layout, datasets, unread };
/// ```
pub(crate) struct TheBootSetupRead<'a> {
    /// The places each install path and the unit folder are read under.
    pub places: &'a TheRoutePlaces,
    /// The kernel's answers,
    /// which a control scripts.
    pub pool: &'a dyn TheMachinesPool,
    /// The checkout's path and dataset,
    /// which the plan's texts are built from.
    pub layout: &'a SweepConfiguration,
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
/// const facts = theBootSetupRead({ places, pool, layout, datasets, unread });
/// ```
pub(crate) fn the_boot_setup_read(reads: TheBootSetupRead<'_>) -> BootSetupFacts {
    // What:     this file's four parts, taken apart so each borrow of the unread list stands on its own.
    // Why:      The report line a failed read leaves is one list, and every part of the read may add to it.
    let TheBootSetupRead {
        places,
        pool,
        layout,
        datasets,
        unread,
    } = reads;
    let key_unit: Option<String> = the_key_loading_unit(datasets, unread);
    let (gate, others): (PlannedFileReading, Vec<PlannedFileReading>) =
        the_planned_files(places, layout, key_unit.as_deref(), unread);
    let nested: Vec<NestedDatasetSetting> = the_nested_datasets(pool, layout, unread);
    return BootSetupFacts {
        gate,
        others,
        key_unit,
        nested,
    };
}

/// What:
///  The key-loading unit a boot of this machine starts for the checkout,
///  named the way the generator names it,
///  or nothing when the checkout dataset has no encryption root.
/// Why:
///  The unit's name is the escaped encryption root the dataset's own reply
///  gives.
///  A reply nobody could read leaves the name unproved,
///  and an invented name would pass a gate this machine's boot could not use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unit = theKeyLoadingUnit(datasets, unread); // 'zfs-load-key@…service' | undefined
/// ```
fn the_key_loading_unit(
    datasets: &[DatasetFacts],
    unread: &mut Vec<CheckReport>,
) -> Option<String> {
    // What:     the checkout dataset's entry, which is the one role the route fixes.
    // Why:      The key belongs to the dataset the checkout sits on, and no other dataset's reply answers it.
    let checkout: Option<&DatasetFacts> = datasets
        .iter()
        .find(|one| return matches!(one.role, DatasetRole::Checkout { .. }));
    let Some(checkout) = checkout else {
        unread.push(the_unknown_of(
            Check::ServiceUnit,
            THE_CHECKOUT_IS_NOT_IN_THE_GATHER,
        ));
        return None;
    };
    return match the_unit_named_by(&checkout.reading) {
        Ok(named) => named,
        Err(why) => {
            unread.push(the_unknown_of(Check::ServiceUnit, why.as_str()));
            None
        }
    };
}

/// What:
///  The key-loading unit one dataset's reply names,
///  or the reason its answer is unproved.
/// Why:
///  a dataset nothing encrypts needs no unit,
///  and an encrypted one names the root whose key a boot must load.
///  OpenZFS omits both `encryption` and `encryptionroot` from an unencrypted
///  dataset's reply,
///  which this crate's guest showed when its `key` line counted two datasets
///  as encrypted,
///  so a reply that names neither is the unencrypted shape and no unit is
///  named.
///  A reply that names a cipher and no root proves the dataset is encrypted
///  and leaves the unit unnameable,
///  which stays unknown rather than passing a gate that might never run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unit = theUnitNamedBy(reading); // { ok: 'zfs-load-key@…service' } | { ok: null } | { err: string }
/// ```
fn the_unit_named_by(reading: &Reading<CloneObjectFacts>) -> Result<Option<String>, String> {
    // What:     the checkout dataset's facts, or the sentence saying why there are none.
    // Why:      The unit's name is built from a reply, so a reply nobody got leaves the name unproved.
    let facts: &CloneObjectFacts = match reading {
        Reading::Read(held) => held,
        Reading::Missing {
            why,
        } => {
            return Err(format!(
                "the checkout dataset is not in the pool ({why}), so no key-loading unit can be named for it"
            ));
        }
        Reading::Unreadable {
            why,
        } => {
            return Err(format!(
                "the checkout dataset could not be read ({why}), so no key-loading unit can be named for it"
            ));
        }
    };
    // What:     the dataset whose key this one's data is encrypted under, which is the one the unit loads.
    // Why:      A dataset below an encrypted root does not load its own key, and the generator names the root.
    let root: Option<&str> = match facts.encryption_root.text() {
        Some(text) if text != NO_ENCRYPTION_ROOT => Some(text),
        _ => None,
    };
    if let Some(named) = root {
        return Ok(Some(key_load_unit_name(named)));
    }
    // What:     the cipher the reply names, where it names one at all.
    // Why:      A cipher that is not `off` with no root beside it is a dataset this read cannot answer for.
    if let Some(cipher) = facts.encryption.text()
        && cipher != ENCRYPTION_OFF
    {
        return Err(format!(
            "the checkout dataset at {} is encrypted with {cipher} and answered no encryption root ({}), so the key-loading unit a boot would start is unproved",
            facts.name,
            facts.encryption_root.describe(ENCRYPTION_ROOT_PROPERTY)
        ));
    }
    return Ok(None);
}

/// What:
///  The gate and every other file this build's plan writes,
///  each with what stands at its install path.
/// Why:
///  The plan is built from this machine's own checkout and key unit,
///  so the bytes compared are the ones that machine's setup run writes,
///  and a plan this build refuses leaves the check's unknown instead of a
///  finding about a file nobody planned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [gate, others] = thePlannedFiles(places, layout, keyUnit, unread);
/// ```
fn the_planned_files(
    places: &TheRoutePlaces,
    layout: &SweepConfiguration,
    key_unit: Option<&str>,
    unread: &mut Vec<CheckReport>,
) -> (PlannedFileReading, Vec<PlannedFileReading>) {
    // What:     the facts every text of the plan is built from, which are this machine's checkout and its key unit.
    // Why:      A plan built from another machine's facts would compare a gate this machine's boot never gets.
    let facts: CheckoutBootFacts = CheckoutBootFacts {
        checkout: layout.checkout.clone(),
        root_file: PathBuf::from(ROOT_MODE_EXECUTABLE_PATH),
        key_unit: key_unit.map(|name| return String::from(name)),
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
    let mut gate: Option<PlannedFileReading> = None;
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
            gate = Some(reading);
            continue;
        }
        others.push(reading);
    }
    return (
        gate.unwrap_or_else(|| return the_gate_that_was_not_planned(THE_PLAN_WROTE_NO_GATE)),
        others,
    );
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
///  so the machine's side is the whole text and a read that refused is
///  unknown.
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

/// What:
///  Every dataset whose mountpoint lies inside the checkout,
///  each with the `canmount` value its own reply answered.
/// Why:
///  Such a dataset is mounted by `zfs mount -a` before the gate proved the
///  checkout unless it is `noauto`,
///  and its parent in the pool need not be the checkout's own dataset:
///  the route's own nested dataset sat under another parent,
///  so the walk starts at the pool and keeps every dataset it finds.
///  A listing or a reply nobody could read leaves the check's unknown rather
///  than a shorter list that would pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const under = theNestedDatasets(pool, layout, unread); // [{ dataset, canmount }]
/// ```
fn the_nested_datasets(
    pool: &dyn TheMachinesPool,
    layout: &SweepConfiguration,
    unread: &mut Vec<CheckReport>,
) -> Vec<NestedDatasetSetting> {
    // What:     the pool the checkout dataset sits in, which is the first of its name's components.
    // Why:      A dataset whose mountpoint lies inside the checkout may hang under any parent in that pool.
    let pool_name: &str = layout
        .checkout_dataset
        .split('/')
        .next()
        .unwrap_or(layout.checkout_dataset.as_str());
    if pool_name.is_empty() {
        unread.push(the_unknown_of(
            Check::ServiceUnit,
            format!(
                "the checkout dataset's name `{}` names no pool, so the datasets under the checkout were not read",
                layout.checkout_dataset
            )
            .as_str(),
        ));
        return Vec::new();
    }
    // What:     the datasets still to visit, in the order their parents listed them.
    // Why:      A queue visits one level before the next, so the findings read in the pool's own order.
    let mut to_visit: VecDeque<String> = VecDeque::new();
    to_visit.push_back(String::from(pool_name));
    let mut visited: usize = 0;
    let mut settings: Vec<NestedDatasetSetting> = Vec::new();
    while let Some(dataset) = to_visit.pop_front() {
        visited += 1;
        if visited > MAXIMUM_CHILDREN {
            unread.push(the_unknown_of(
                Check::ServiceUnit,
                format!(
                    "the pool {pool_name} holds more than {MAXIMUM_CHILDREN} dataset(s), so the datasets under the checkout were not all read"
                )
                .as_str(),
            ));
            break;
        }
        match the_setting_of(pool, dataset.as_str(), layout.checkout.as_path()) {
            Ok(Some(setting)) => settings.push(setting),
            Ok(None) => {}
            Err(why) => {
                unread.push(the_unknown_of(Check::ServiceUnit, why.as_str()));
                break;
            }
        }
        match pool.the_containers_children(dataset.as_str()) {
            Ok(children) => {
                for child in children {
                    to_visit.push_back(child);
                }
            }
            Err(why) => {
                unread.push(the_unknown_of(Check::ServiceUnit, why.as_str()));
                break;
            }
        }
    }
    return settings;
}

/// What:
///  One dataset as a dataset under the checkout,
///  or nothing when its mountpoint lies elsewhere,
///  or the reason its placement is unproved.
/// Why:
///  The `canmount` value alone decides the finding,
///  and the placement is what puts a dataset in this inventory at all,
///  so a reply that answers neither is unknown rather than absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setting = theSettingOf(pool, dataset, checkout); // { ok: { dataset, canmount } } | { ok: null } | { err: string }
/// ```
fn the_setting_of(
    pool: &dyn TheMachinesPool,
    dataset: &str,
    checkout: &Path,
) -> Result<Option<NestedDatasetSetting>, String> {
    // What:     what the dataset's own read answered.
    // Why:      The mountpoint and the canmount value come from one reply, so the two cannot describe two states.
    let reading: Reading<CloneObjectFacts> = pool.one_datasets_facts(dataset);
    let facts: CloneObjectFacts = match reading {
        Reading::Read(held) => held,
        Reading::Missing {
            why,
        } => {
            return Err(format!(
                "`{dataset}` was listed in the pool and its own reply is missing ({why}), so whether it lies inside the checkout is unproved"
            ));
        }
        Reading::Unreadable {
            why,
        } => {
            return Err(format!(
                "`{dataset}` could not be read ({why}), so whether its mountpoint lies inside the checkout is unproved"
            ));
        }
    };
    // What:     the path the dataset mounts at, which the reply gives as text.
    // Why:      A dataset's `mountpoint` is `legacy` or `none` as often as it is a path, and only a path can lie inside the checkout.
    let Some(mountpoint) = facts.mountpoint.text() else {
        return Err(format!(
            "`{dataset}` answered no mountpoint ({}), so whether it lies inside the checkout is unproved",
            facts.mountpoint.describe(MOUNTPOINT_PROPERTY)
        ));
    };
    let mounted_at: &Path = Path::new(mountpoint);
    if !mounted_at.starts_with(checkout) || mounted_at == checkout {
        return Ok(None);
    }
    return Ok(Some(NestedDatasetSetting {
        dataset: String::from(dataset),
        canmount: value_of(&facts.properties, CANMOUNT_PROPERTY),
    }));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_boot_setup_read_tests.rs"]
mod tests;
