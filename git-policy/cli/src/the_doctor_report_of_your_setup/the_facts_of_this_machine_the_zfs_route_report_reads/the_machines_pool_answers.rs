//! What:
//!  Every question this machine's route facts ask the kernel and the pool,
//!  behind one seam:
//!  the state of `/dev/zfs`,
//!  the start-time layout gate's verdict,
//!  one dataset's properties with its own GUID,
//!  one dataset's immediate children,
//!  and the delegation the kernel answers for a dataset.
//! Why:
//!  These reads are the only ones that open `/dev/zfs`,
//!  which no control on a person's machine may do:
//!  this machine's home is on a ZFS pool,
//!  and a read that reaches the pool acts on it
//!  (`AGENTS.md`'s rule about a test that opens the device;
//!  `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
//!  "No test on the host opens `/dev/zfs`").
//!  So the gatherer takes a value answering these five questions,
//!  the release hands in the live one,
//!  and a control hands in answers it scripted,
//!  which is the same seam the sweep's own reader is
//!  (`crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader`).
//!  Every read keeps the kernel's error number,
//!  so a dataset that is gone and one this account may not read stay two answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pool: TheMachinesPool = TheLivePool.at(places);
//! const facts = pool.oneDatasetsFacts('zpcachyos/home/monochromatic-git-checkout'); // { kind: 'read', value } | { kind: 'missing', why } | { kind: 'unreadable', why }
//! ```

/// The places the device is named by.
use super::the_route_places::TheRoutePlaces;
/// The name the generator gives a key-loading unit.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::key_load_unit_name;
/// The delegation reply the route's grant model is built from.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::delegation_reply::{
    Grant,
    grants_of,
};
/// What one dataset's read answered,
/// and the rule that reads a failed read.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::{
    DatasetFacts,
    DatasetRole,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_limits::ENCRYPTION_OFF;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_machine_prerequisites::{
    AbiFacts,
    DeviceState,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::{
    Reading,
    reading_of,
};
/// The gate the wrapper and its root modes run before their first request.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::{
    BeforeRequests,
    LiveGate,
    Verdict,
};
/// The facts one kernel read of a dataset answered.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::{
    CloneObjectFacts,
    ENCRYPTION_ROOT_PROPERTY,
    facts_of,
};
/// The kernel's error number and the message of a failed read.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ReadFailure;
/// The reader of the pool's children and the refusal it answers.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    ChildrenRefusal,
    DatasetReader,
    ListedChild,
    MAXIMUM_CHILDREN,
    ZfsDatasetReader,
};
/// The binding's device handle,
/// the reply a dataset's statistics carry,
/// the error a request answered,
/// and the step a refusal names.
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    CompatibilityStep,
    DatasetIdentity,
    DeviceError,
    ZfsDevice,
};
/// A borrowed path,
/// and the owned one the device's place keeps.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One dataset's immediate children,
///  as the reader lists them,
///  or the refusal that stopped the walk.
/// Why:
///  The doctor reads the names of a clone container's children without a callback,
///  and the loop stops at the same bound the sweep's writer keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function childrenNames(reader: DatasetReader, parent: string): string[];
/// ```
fn children_names(
    reader: &dyn DatasetReader,
    parent: &str,
) -> Result<Vec<String>, String> {
    let mut cursor: u64 = 0;
    let mut seen: usize = 0;
    let mut names: Vec<String> = Vec::new();
    loop {
        let step: Option<ListedChild> = match reader.next_child(parent, cursor) {
            Ok(step) => step,
            Err(reason) => {
                return Err(ChildrenRefusal::Read {
                    parent: String::from(parent),
                    cursor,
                    reason,
                }
                .message());
            }
        };
        let Some(child) = step else {
            return Ok(names);
        };
        if seen == MAXIMUM_CHILDREN {
            return Err(ChildrenRefusal::TooMany {
                parent: String::from(parent),
                bound: MAXIMUM_CHILDREN,
            }
            .message());
        }
        seen += 1;
        names.push(child.name);
        cursor = child.cursor;
    }
}

/// What:
///  The questions the machine's route facts ask of the kernel,
///  asked of one value so a control answers them without a device.
/// Why:
///  A control must prove each answer the gatherer turns into a fact,
///  and none of these can be shown on a host whose home is on the pool,
///  so the answers are a seam and the release's is one implementation of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheMachinesPool { devicesState(); layoutsVerdict(); poolGuid(pool); oneDatasetsFacts(name); containersChildren(container); grantsAt(name); }
/// ```
pub(crate) trait TheMachinesPool {
    /// What the look at the device and this account's open of it answered.
    fn the_devices_state(&self) -> DeviceState;
    /// What the start-time layout gate answered.
    fn the_layouts_verdict(&self) -> AbiFacts;
    /// The pool's persistent GUID from the pool properties.
    fn pool_guid(
        &self,
        pool: &str,
    ) -> Reading<u64>;
    /// One dataset's properties,
    /// its own GUID,
    /// or why the pool answered none.
    fn one_datasets_facts(
        &self,
        dataset: &str,
    ) -> Reading<CloneObjectFacts>;
    /// The immediate children of one dataset,
    /// in the order the kernel lists them.
    ///
    /// Why:
    ///  The clone container's children are the clones.
    ///  The boot setup's inventory walks a pool from its root:
    ///  the same question serves every dataset above one under the checkout.
    fn the_containers_children(
        &self,
        container: &str,
    ) -> Result<Vec<String>, String>;
    /// Every grant the kernel answers for one dataset,
    /// its ancestors' included.
    fn the_grants_at(
        &self,
        dataset: &str,
    ) -> Result<Vec<Grant>, String>;
}

/// What:
///  The release's answers:
///  this machine's `/dev/zfs`,
///  the process's own layout gate,
///  and the pool that answers beneath them.
/// Why:
///  `doctor` is read-only,
///  so every question here is a read of the kernel's own reply,
///  and the gate is the one the wrapper runs before its first request
///  (`doc/decision/cli-git-zfs-runtime-layout-checker.md`).
///  The device's path travels with the value so a report names the same file the look judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live: TheMachinesPool = TheLivePool.at(TheRoutePlaces.live());
/// ```
#[derive(Clone, Debug)]
pub(crate) struct TheLivePool {
    /// The device path the look reads,
    /// which the release's places name.
    device: PathBuf,
}

impl TheLivePool {
    /// What:
    ///  The live answers for the places this machine runs the route from.
    /// Why:
    ///  The device's path comes from the places rather than a second copy of the binding's constant,
    ///  so the look judges the file the gatherer names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pool = TheLivePool.at(places);
    /// ```
    pub(crate) fn at(places: &TheRoutePlaces) -> Self {
        return TheLivePool {
            device: places.device.clone(),
        };
    }
}

impl TheMachinesPool for TheLivePool {
    fn the_devices_state(&self) -> DeviceState {
        let path: &Path = self.device.as_path();
        match std::fs::metadata(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return DeviceState::Absent;
            }
            Err(error) => {
                return DeviceState::Unreadable {
                    why: error.to_string(),
                };
            }
            Ok(_) => {}
        }
        return match ZfsDevice::open_at(path) {
            Ok(_opened) => DeviceState::Opens,
            Err(error) => DeviceState::Denied {
                why: error.to_string(),
            },
        };
    }

    fn the_layouts_verdict(&self) -> AbiFacts {
        return abi_facts_of(LiveGate.verdict());
    }

    fn pool_guid(
        &self,
        pool: &str,
    ) -> Reading<u64> {
        let result = match ZfsDevice::open_at(self.device.as_path()) {
            Ok(device) => device.pool_guid(pool),
            Err(error) => Err(error),
        };
        return reading_of(match result {
            Ok(guid) => Ok(guid),
            Err(error) => Err(failed_read(&error)),
        });
    }

    fn one_datasets_facts(
        &self,
        dataset: &str,
    ) -> Reading<CloneObjectFacts> {
        let identity: Result<DatasetIdentity, ReadFailure> = match ZfsDevice::open() {
            Ok(device) => match device.objset_stats(dataset) {
                Ok(identity) => Ok(identity),
                Err(error) => Err(failed_read(&error)),
            },
            Err(error) => Err(failed_read(&error)),
        };
        return reading_of(match identity {
            Ok(held) => Ok(facts_of(dataset, &held)),
            Err(failure) => Err(failure),
        });
    }

    fn the_containers_children(
        &self,
        container: &str,
    ) -> Result<Vec<String>, String> {
        let reader: ZfsDatasetReader = match ZfsDatasetReader::open() {
            Ok(reader) => reader,
            Err(error) => {
                return Err(format!(
                    "the ZFS device could not be opened to list {container}'s children ({error})"
                ));
            }
        };
        let listed: Vec<String> = children_names(&reader, container)?;
        let mut clones: Vec<String> = Vec::new();
        for name in listed {
            if !name.contains('@') {
                clones.push(name);
            }
        }
        return Ok(clones);
    }

    fn the_grants_at(
        &self,
        dataset: &str,
    ) -> Result<Vec<Grant>, String> {
        let device: ZfsDevice = match ZfsDevice::open() {
            Ok(device) => device,
            Err(error) => {
                return Err(format!(
                    "the ZFS device could not be opened to read {dataset}'s delegation ({error})"
                ));
            }
        };
        let reply = match device.get_fsacl(dataset) {
            Ok(reply) => reply,
            Err(error) => {
                return Err(format!(
                    "{dataset}'s delegation could not be read ({error})"
                ));
            }
        };
        return grants_of(&reply);
    }
}

/// What:
///  The layout gate's verdict in the three states a report keeps apart.
/// Why:
///  A refusal at the device step proves nothing about the layout,
///  so it is unknown rather than a second finding about a device the device check already names,
///  and the release text is reported beside a verdict that was reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = abiFactsOf(verdict); // { kind: 'compatible', module, details } | { kind: 'refused', words } | { kind: 'unreadable', why }
/// ```
fn abi_facts_of(verdict: Verdict) -> AbiFacts {
    return match verdict {
        Verdict::Compatible(facts) => AbiFacts::Compatible {
            module: facts.version.clone(),
            details: vec![
                format!("base type information {} bytes", facts.base_btf_bytes),
                format!("module type information {} bytes", facts.module_btf_bytes),
            ],
        },
        Verdict::Refused(refusal) => {
            if refusal.step == CompatibilityStep::Device {
                AbiFacts::Unreadable {
                    why: refusal.to_string(),
                }
            } else {
                AbiFacts::Refused {
                    words: refusal.to_string(),
                }
            }
        }
    };
}

/// What:
///  One failed pool read in the shape the reading rule takes:
///  what the kernel said,
///  and its own error number where it kept one.
/// Why:
///  A dataset the kernel says is gone is a finding and one this account may not read is unknown,
///  and only the error number tells them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failure = failedRead(error); // { said: String(error), errno: error.errno }
/// ```
fn failed_read(error: &DeviceError) -> ReadFailure {
    return ReadFailure {
        said: error.to_string(),
        errno: error.errno(),
    };
}

/// What:
///  The key-loading unit a boot of this machine starts for the checkout,
///  named the way the generator names it,
///  or nothing when the checkout dataset names no encryption root.
/// Why:
///  the unit's name is the escaped encryption root a dataset's own reply gives,
///  and an invented name would pass a gate this machine's boot could not use.
///  An unencrypted dataset's reply names neither `encryption` nor `encryptionroot`,
///  which this crate's guest showed when its `key` line counted two datasets
///  as encrypted,
///  so a reply that names neither is the unencrypted shape.
///  A reply that names a cipher and no root is unproved,
///  and stays unknown rather than passing a gate that might never run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unit = theKeyLoadingUnit(datasets); // { ok: 'zfs-load-key@…service' } | { ok: null } | { err: string }
/// ```
pub(crate) fn the_key_loading_unit(datasets: &[DatasetFacts]) -> Result<Option<String>, String> {
    // What:     the checkout dataset's entry, which is the one role the route fixes.
    // Why:      The key belongs to the dataset the checkout sits on, and no other dataset's reply answers it.
    let mut checkout_found: Option<&DatasetFacts> = None;
    for one in datasets {
        if matches!(one.role, DatasetRole::Checkout { .. }) {
            checkout_found = Some(one);
            break;
        }
    }
    let checkout: &DatasetFacts = match checkout_found {
        Some(held) => held,
        None => {
            return Err(String::from(
                "the gather's dataset list holds no checkout dataset, so the key-loading unit a boot would start for it cannot be named",
            ));
        }
    };
    // What:     the checkout dataset's facts, or the sentence saying why there are none.
    // Why:      The unit's name is built from a reply, so a reply nobody got leaves the name unproved.
    let facts: &CloneObjectFacts = match &checkout.reading {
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

/// What OpenZFS answers for a dataset's encryption root when it has none.
const NO_ENCRYPTION_ROOT: &str = "-";

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_machines_pool_answers_tests.rs"]
mod tests;
