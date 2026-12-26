//! What:
//!  What the pool answered,
//!  read back and refused:
//!  one dataset's identity,
//!  one clone's identity with the properties its reply carried,
//!  the sentence for a clone whose mountpoint moved,
//!  and the shapes a reply must not hold.
//! Why:
//!  A write's outcome is unknown the moment the kernel refuses it,
//!  so no request is sent twice and each answer is read back before its identity is recorded
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  A8 and A9).
//!  `add_zfs.rs` sends the requests and would go over the file-size limit carrying the reading of their answers,
//!  and `add_zfs_inventories.rs` lists what an origin and a clone hold,
//!  so this file is every answer read back and every refusal of its shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const identity = readIdentity(device, name); // GUID and transaction group
//! const made = readTheClone(device, name); // identity and properties at once
//! const failure = theClonesMountpointFailure(facts, container); // string | undefined
//! ```

use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_limits::LEGACY_MOUNTPOINT;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::{
    CloneObjectFacts,
    MOUNTPOINT_PROPERTY,
    PropertyValue,
    facts_of as facts_from_the_reply,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::local_user_property::{
    PropertyReading,
    read_local_property,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    NvList,
    ZfsDevice,
    requests,
};

/// What:
///  One dataset or snapshot's identity,
///  the two numbers the record writes.
/// Why:
///  A name alone proves nothing about which object the pool holds,
///  so every read-back gives the GUID and the transaction group together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ObjectIdentity = { guid: DatasetGuid; createtxg: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectIdentity {
    /// The object's GUID.
    pub guid: DatasetGuid,
    /// The transaction group that created it.
    pub createtxg: u64,
}

/// What:
///  What one clone request answered:
///  the identity the record keeps,
///  and the properties the add reads to report a clone it cannot use.
/// Why:
///  The kernel's own reply for the clone carries every property with its value
///  and its source,
///  so the add judges the clone without asking the pool a second question
///  (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CloneMade = { identity: ObjectIdentity; facts: CloneObjectFacts };
/// ```
pub struct CloneMade {
    /// The clone's own identity,
    /// which the record writes.
    pub identity: ObjectIdentity,
    /// The clone's properties,
    /// read from the same reply.
    pub facts: CloneObjectFacts,
}

/// What:
///  The pool's answer to one object's identity read:
///  the identity,
///  an absence told by the kernel's `ENOENT` number,
///  or any other refusal's words.
/// Why:
///  A refusal's message holds the dataset's name,
///  so a name holding `ENOENT` or `No such file or directory` would make a word match answer absent;
///  the error number is the pool's own fact.
///
pub(crate) enum ObjectIdentityReading {
    /// The object answers with this identity.
    Present(ObjectIdentity),
    /// The kernel answered `ENOENT`,
    /// with the refusal words kept for a caller past its phase.
    Absent(String),
    /// The pool refused the read for another reason,
    /// or its identity was malformed.
    Refused(String),
}

/// What:
///  Read one object's identity from the pool,
///  keeping the kernel's `ENOENT` number as absence.
/// Why:
///  Every caller that treats a missing object as not made yet must not decide from words in a message.
///
pub(crate) fn read_identity_reading(
    device: &ZfsDevice,
    name: &str,
) -> ObjectIdentityReading {
    let identity: DatasetIdentity = match device.objset_stats(name) {
        Ok(identity) => identity,
        Err(error) if error.errno() == Some(libc::ENOENT) => {
            return ObjectIdentityReading::Absent(format!(
                "{name} does not answer the pool ({error})"
            ));
        }
        Err(error) => {
            return ObjectIdentityReading::Refused(format!(
                "{name} does not answer the pool ({error})"
            ));
        }
    };
    return match guid_of(identity.stats.dds_guid, name) {
        Ok(guid) => ObjectIdentityReading::Present(ObjectIdentity {
            guid,
            createtxg: identity.stats.dds_creation_txg,
        }),
        Err(reason) => ObjectIdentityReading::Refused(reason),
    };
}

/// One dataset's identity from the pool's statistics.
pub(crate) fn read_identity(
    device: &ZfsDevice,
    name: &str,
) -> Result<ObjectIdentity, String> {
    return match read_identity_reading(device, name) {
        ObjectIdentityReading::Present(identity) => Ok(identity),
        ObjectIdentityReading::Absent(reason) | ObjectIdentityReading::Refused(reason) => {
            Err(reason)
        }
    };
}

/// What:
///  A clone's identity and its properties from the one reply that follows the clone request.
/// Why:
///  The record needs the identity and the add's report needs the properties,
///  and the kernel gave both in this reply,
///  so the clone costs one read rather than two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made: CloneMade = { identity: identityOf(reply), facts: factsOf(name, reply) };
/// ```
pub(super) fn read_the_clone(
    device: &ZfsDevice,
    name: &str,
) -> Result<CloneMade, String> {
    let identity: DatasetIdentity = match device.objset_stats(name) {
        Ok(identity) => identity,
        Err(error) => {
            return Err(format!("{name} does not answer the pool ({error})"));
        }
    };
    let object: ObjectIdentity = ObjectIdentity {
        guid: guid_of(identity.stats.dds_guid, name)?,
        createtxg: identity.stats.dds_creation_txg,
    };
    return Ok(CloneMade {
        identity: object,
        facts: facts_from_the_reply(name, &identity),
    });
}

/// What:
///  The sentence for a clone whose `mountpoint` is not `legacy` inherited from the container,
///  or nothing when it is.
/// Why:
///  The design has the add report such a clone and destroy nothing
///  (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`),
///  and a clone whose property moved is not one this route may mount.
///  The value and the source are read from the reply the pool already gave,
///  so a person learns which dataset set the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failure = theClonesMountpointFailure(facts, container); // string | undefined
/// ```
pub fn the_clones_mountpoint_failure(
    facts: &CloneObjectFacts,
    container: &str,
) -> Option<String> {
    let value: PropertyValue = facts.mountpoint.clone();
    let source: PropertyReading<'_> = read_local_property(
        Some(&facts.properties),
        facts.name.as_str(),
        MOUNTPOINT_PROPERTY,
    );
    let required: String = format!(
        "a clone must read `{MOUNTPOINT_PROPERTY}` `{LEGACY_MOUNTPOINT}` inherited from its container `{container}`"
    );
    return match &source {
        PropertyReading::Inherited {
            from,
        } if from == container && value.text() == Some(LEGACY_MOUNTPOINT) => None,
        PropertyReading::Inherited {
            from,
        } => Some(format!(
            "the clone `{}`: {}, inherited from `{from}`, and {required}",
            facts.name,
            value.describe(MOUNTPOINT_PROPERTY)
        )),
        PropertyReading::Local {
            ..
        } => Some(format!(
            "the clone `{}`: {}, set on the clone itself, and {required}",
            facts.name,
            value.describe(MOUNTPOINT_PROPERTY)
        )),
        PropertyReading::Absent => Some(format!(
            "the clone `{}` answers no `{MOUNTPOINT_PROPERTY}` property, and {required}",
            facts.name
        )),
        PropertyReading::Malformed(refusal) => Some(refusal.message(MOUNTPOINT_PROPERTY)),
    };
}

/// A GUID the kernel reported,
/// refused when it is zero,
/// which no live object answers.
pub(crate) fn guid_of(
    value: u64,
    name: &str,
) -> Result<DatasetGuid, String> {
    if value == 0 {
        return Err(format!(
            "the pool reported GUID 0 for {name}, and no live object has that identity"
        ));
    }
    return match DatasetGuid::parse(value.to_string().as_str()) {
        Ok(guid) => Ok(guid),
        Err(refusal) => Err(format!(
            "the pool's GUID for {name} is not canonical ({refusal:?})"
        )),
    };
}

/// The name one listing reports without its dataset prefix.
pub(crate) fn short_name(
    full: &str,
    dataset: &str,
) -> String {
    if let Some((prefix, rest)) = full.split_once('@')
        && prefix == dataset
    {
        return String::from(rest);
    }
    if let Some((prefix, rest)) = full.split_once('#')
        && prefix == dataset
    {
        return String::from(rest);
    }
    return String::from(full);
}

/// A property nested as `{value}` in a bookmark's reply.
pub(super) fn nested_u64(
    entry: &NvList,
    key: &str,
) -> Option<u64> {
    let value = entry.get_list(key)?;
    return value.get_u64("value");
}

/// What:
///  Whether the snapshot the kernel says is already there is the one an earlier run of this same add took.
/// Why:
///  The snapshot's name carries the add's own nonce,
///  so no other add asks for it.
///  A run that ends between the snapshot and the record that names its GUID leaves exactly this,
///  and the next run then met `EEXIST` for ever:
///  the add it was told to run again could not continue (issue 6969).
/// Gotcha:
///  The capture has to have stood before this run.
///  A clone is compared with that capture,
///  which proves something only when it was taken before the snapshot;
///  a capture this run just wrote is younger than a snapshot that already stands.
///  The flag says before this run and not before the snapshot:
///  a person who deletes the capture and runs the add twice gets a younger one accepted by the second run.
///  The clone must still equal the source as that capture recorded it,
///  so what is lost is the proof for the moment between the first capture and the snapshot.
pub(super) fn an_earlier_run_of_this_add_took_it(
    errno: Option<i32>,
    the_capture_stood: bool,
) -> bool {
    return errno == Some(libc::EEXIST) && the_capture_stood;
}

/// What:
///  Refuse when the reply of a write the kernel answered with success carries a per-name failure,
///  naming each failed name and the kernel's error.
///  An entry that reads `EAGAIN` is passed over.
/// Why:
///  OpenZFS takes one snapshot of a dataset in a transaction group.
///  A second one in the same group is answered `EAGAIN` inside the kernel,
///  which then waits for later groups and runs the request again by itself
///  (OpenZFS 2.4.5,
///  `dsl_sync_task_common` in `module/zfs/dsl_synctask.c`).
///  The list of per-name errors is not emptied between the two runs
///  (`dsl_dataset_snapshot_check` in `module/zfs/dsl_dataset.c`),
///  so a request that succeeded can answer with the `EAGAIN` of its first run beside it.
///  Read as a refusal,
///  it left a snapshot nobody recorded whenever two adds met in one group (issue 6969).
/// Gotcha:
///  Only a reply beside a success comes here:
///  a failed call answers through its own error.
///  The caller reads the object's identity back next,
///  and that read is what proves the write.
pub(super) fn refuse_any_element(
    reply: Option<&NvList>,
    what: &str,
) -> Result<(), String> {
    let Some(found_reply) = reply else {
        return Ok(());
    };
    let mut failures: Vec<requests::ElementError> = Vec::new();
    for failure in requests::element_errors(found_reply).into_iter() {
        if failure.errno != libc::EAGAIN {
            failures.push(failure);
        }
    }
    if failures.is_empty() {
        return Ok(());
    }
    let mut shown: Vec<String> = Vec::new();
    for failure in failures.iter() {
        shown.push(failure.to_string());
    }
    return Err(format!(
        "{what} was refused for {}; nothing was retried. Ways forward: free space in the pool or inspect the objects, then run the add again",
        shown.join(", ")
    ));
}
