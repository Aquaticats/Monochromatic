//! What:
//!  The pool reads a removal's lineage proof makes,
//!  as one seam with one live implementation over the route's binding.
//! Why:
//!  The proof reads one dataset's identity and properties,
//!  its snapshot list and its bookmark list,
//!  and nothing else,
//!  so a control can answer all three without a pool and the live answer is the binding's own typed requests.
//!  Every read is the binding's,
//!  behind the start-time compatibility gate,
//!  so no `zfs` program starts between the proof and the kernel
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Binding crate and compatibility").
//!  The add route reads the same lists,
//!  and this module writes its own two readers because the add's are private to it and the removal
//!  needs the owning dataset of every object,
//! which the add's inventory of a single dataset does not carry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reads = LiveRemovalReads.open();
//! const identity = reads.identity(clone);
//! const inventory = reads.inventory(clone, guid);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::{
    BeforeRequests,
    LiveGate,
    Verdict,
    verdict_line,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use super::removal_inventory::{LiveInventory, LiveObject};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    NvData,
    NvList,
    ZfsDevice,
};

/// What:
///  The three reads one removal's proof makes of the pool.
/// Why:
///  The proof judges values and never a live system,
///  so a control answers these three and the release answers them with the binding's requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RemovalPoolReads { poolGuid(pool); identity(name); snapshotsOf(dataset, guid); bookmarksOf(dataset, guid); }
/// ```
pub trait RemovalPoolReads {
    /// The persistent identity of the storage pool.
    ///
    /// # Throws
    ///
    /// Why the pool properties did not yield an identity.
    fn pool_guid(
        &self,
        pool: &str,
    ) -> Result<DatasetGuid, String>;

    /// One dataset's or snapshot's identity and property reply.
    ///
    /// # Throws
    ///
    /// What the name that does not answer says.
    fn identity(
        &self,
        name: &str,
    ) -> Result<DatasetIdentity, String>;

    /// Every snapshot of `dataset`,
    /// each with the dataset it is listed under.
    ///
    /// # Throws
    ///
    /// The listing step that failed,
    /// which makes the inventory incomplete and therefore a refusal.
    fn snapshots_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String>;

    /// Every bookmark of `dataset`,
    /// each with its owning dataset.
    ///
    /// # Throws
    ///
    /// The bookmark read that failed,
    /// or one bookmark whose reply carries no GUID or creation group.
    fn bookmarks_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String>;
}

/// What:
///  The release answer:
///  the binding's open `/dev/zfs` handle.
/// Why:
///  The removal runs as the account and reads through the same typed requests the add does,
///  after the gate that refuses a module this build does not know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = new LiveRemovalReads(ZfsDevice.open());
/// ```
pub struct LiveRemovalReads {
    device: ZfsDevice,
}

fn a_live_zfs_device<T, E: std::fmt::Display>(result: Result<T, E>) -> Result<T, String> {
    return match result {
        Ok(device) => Ok(device),
        Err(error) => Err(format!(
            "the kernel's ZFS device cannot be opened ({error}), so the removal cannot prove its lineage"
        )),
    };
}

fn a_pool_guid_answer<T, E: std::fmt::Display>(
    result: Result<T, E>,
    pool: &str,
) -> Result<T, String> {
    return match result {
        Ok(value) => Ok(value),
        Err(error) => Err(format!(
            "the storage pool {pool} did not answer with its GUID ({error})"
        )),
    };
}

fn a_pool_answer<T, E: std::fmt::Display>(
    result: Result<T, E>,
    name: &str,
) -> Result<T, String> {
    return match result {
        Ok(value) => Ok(value),
        Err(error) => Err(format!("{name} does not answer the pool ({error})")),
    };
}

fn a_snapshot_listing<T, E: std::fmt::Display>(
    result: Result<T, E>,
    dataset: &str,
) -> Result<T, String> {
    return match result {
        Ok(listed) => Ok(listed),
        Err(error) => Err(format!(
            "the snapshots of {dataset} could not be listed ({error})"
        )),
    };
}

fn a_bookmark_listing<T, E: std::fmt::Display>(
    result: Result<T, E>,
    dataset: &str,
) -> Result<T, String> {
    return match result {
        Ok(listed) => Ok(listed),
        Err(error) => Err(format!(
            "the bookmarks of {dataset} could not be listed ({error})"
        )),
    };
}

fn a_list_value(value: &NvList) -> Option<u64> {
    return value.get_u64("value");
}

impl LiveRemovalReads {
    /// What:
    ///  The same open device the removal's identity reads use.
    /// Why:
    ///  A cleanup must issue its single snapshot request through the gate that checked those reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const device = reads.checkedDevice();
    /// ```
    pub(crate) fn checked_device(&self) -> &ZfsDevice {
        return &self.device;
    }

    /// Run the start-time gate,
    /// then open the device.
    ///
    /// # Errors
    /// The gate refused,
    /// or the device cannot be opened.
    pub fn open() -> Result<LiveRemovalReads, String> {
        let verdict: Verdict = LiveGate.verdict();
        if let Verdict::Refused(_refusal) = &verdict {
            return Err(format!(
                "the ZFS compatibility gate refused before any pool request: {}. Ways forward: read what the gate refused above, fix it on the machine that holds the pool, and run the command again",
                verdict_line(&verdict)
            ));
        }
        let device: ZfsDevice = a_live_zfs_device(ZfsDevice::open())?;
        return Ok(LiveRemovalReads {
            device,
        });
    }
}

impl RemovalPoolReads for LiveRemovalReads {
    fn pool_guid(
        &self,
        pool: &str,
    ) -> Result<DatasetGuid, String> {
        let value: u64 = a_pool_guid_answer(self.device.pool_guid(pool), pool)?;
        return guid_of(value, pool);
    }

    fn identity(
        &self,
        name: &str,
    ) -> Result<DatasetIdentity, String> {
        return a_pool_answer(self.device.objset_stats(name), name);
    }

    fn snapshots_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        let mut objects: Vec<LiveObject> = Vec::new();
        let mut cursor: u64 = 0;
        while let Some(listed) =
            a_snapshot_listing(self.device.snapshot_list_next(dataset, cursor), dataset)?
        {
            cursor = listed.cursor;
            objects.push(LiveObject {
                kind: EntryKind::Snapshot,
                name: name_below(listed.name.as_str(), dataset, '@')?,
                guid: guid_of(listed.stats.dds_guid, listed.name.as_str())?,
                createtxg: listed.stats.dds_creation_txg,
                owning_dataset: String::from(dataset),
                owning_dataset_guid: dataset_guid,
            });
        }
        return Ok(objects);
    }

    fn bookmarks_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        let reply: NvList = a_bookmark_listing(self.device.get_bookmarks(dataset, &[]), dataset)?;
        let mut objects: Vec<LiveObject> = Vec::new();
        for pair in reply.iter() {
            let NvData::List {
                value,
            } = &pair.data
            else {
                continue;
            };
            let Some(guid) = nested_u64(value, "guid") else {
                return Err(format!("the bookmark {} carries no GUID", pair.name));
            };
            let Some(createtxg) = nested_u64(value, "createtxg") else {
                return Err(format!(
                    "the bookmark {} carries no creation transaction group",
                    pair.name
                ));
            };
            objects.push(LiveObject {
                kind: EntryKind::Bookmark,
                name: the_bookmarks_own_name(pair.name.as_str(), dataset)?,
                guid: guid_of(guid, pair.name.as_str())?,
                createtxg,
                owning_dataset: String::from(dataset),
                owning_dataset_guid: dataset_guid,
            });
        }
        return Ok(objects);
    }
}

/// What:
///  One dataset's whole live inventory:
///  its snapshots and its bookmarks in one list.
/// Why:
///  The proof reads one list and judges it whole,
///  and a bookmark the clone carries travels with its snapshots.
///
/// # Throws
///
/// The read that failed,
/// which makes the inventory incomplete and therefore a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inventory = wholeInventory(reads, clone, guid);
/// ```
pub fn whole_inventory(
    reads: &dyn RemovalPoolReads,
    dataset: &str,
    dataset_guid: DatasetGuid,
) -> Result<LiveInventory, String> {
    let mut objects: Vec<LiveObject> = reads.snapshots_of(dataset, dataset_guid)?;
    objects.extend(reads.bookmarks_of(dataset, dataset_guid)?);
    return Ok(LiveInventory {
        dataset: String::from(dataset),
        dataset_guid,
        objects,
    });
}

/// The name one listing reports below its dataset,
/// refused when it is not that dataset's object.
fn name_below(
    full: &str,
    dataset: &str,
    separator: char,
) -> Result<String, String> {
    let Some((owner, name)) = full.split_once(separator) else {
        return Err(format!(
            "the pool listed `{full}`, which is not a {separator} object"
        ));
    };
    if owner != dataset {
        return Err(format!(
            "the pool listed `{full}` under {dataset}, and its owner is {owner}"
        ));
    }
    return Ok(String::from(name));
}

/// What:
///  One bookmark reply's own name,
///  which the kernel reports without the dataset the bookmark belongs to.
/// Why:
///  A snapshot's listing answers `dataset@name` and a bookmark's answers the bookmark's name alone,
///  so a reader that asked for `#` would refuse every live bookmark as a name of another dataset.
///  A name that does carry a `#` is accepted only when its owner is this dataset,
///  which is what a future kernel's fuller answer would look like.
///
/// # Throws
/// A name of another dataset,
/// or a name that is no bookmark's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = bookmarksOwnName(pair.name, dataset);
/// ```
fn the_bookmarks_own_name(
    reported: &str,
    dataset: &str,
) -> Result<String, String> {
    let Some((owner, name)) = reported.split_once('#') else {
        if reported.is_empty() {
            return Err(String::from("the pool listed a bookmark with no name"));
        }
        return Ok(String::from(reported));
    };
    if owner != dataset {
        return Err(format!(
            "the pool listed the bookmark `{reported}` for {dataset}, and its owner is {owner}"
        ));
    }
    return Ok(String::from(name));
}

/// What:
///  One property of a bookmark's reply as its number.
/// Why:
///  The kernel answers each bookmark with a property list whose entries are themselves lists,
///  so the number sits under `value` and a reader that looked for it one level up would find nothing and
///  read a live bookmark as a damaged reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const number = (entry, key) => entry.getList(key)?.getU64('value');
/// ```
fn nested_u64(
    entry: &NvList,
    key: &str,
) -> Option<u64> {
    return entry.get_list(key).and_then(a_list_value);
}

/// A GUID the kernel reported,
/// refused when it is zero,
/// which no live object answers.
fn guid_of(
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
        Err(_) => Err(format!("the pool's GUID for {name} is not canonical")),
    };
}

/// What:
///  One pool reply,
///  or the stop that names the object whose read did not answer.
pub(super) fn a_stop_for_a_reply<T, E: std::fmt::Display>(
    result: Result<T, E>,
    object: &str,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(reason) => Err(RemovalStop::DoesNotAnswer {
            object: String::from(object),
            reason: reason.to_string(),
        }),
    };
}

/// What:
///  One inventory read,
///  or the stop that names the clone whose inventory did not answer.
pub(super) fn an_inventory_or_its_refusal<T>(
    result: Result<T, String>,
    clone: &str,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(reason) => Err(RemovalStop::InventoryUnreadable {
            clone: String::from(clone),
            reason,
        }),
    };
}

/// What:
///  The named origin,
///  or nothing when the pool names no origin.
pub(super) fn a_named_origin(origin: String) -> Option<String> {
    if origin.is_empty() {
        return None;
    }
    return Some(origin);
}

/// What:
///  One snapshot set that may be sent,
///  or the stop that names how many requests had already gone.
pub(super) fn a_sendable_snapshot_set<T, E: std::fmt::Display>(
    result: Result<T, E>,
    sent: usize,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(refusal) => Err(RemovalStop::TheSnapshotSetIsNotSendable {
            said: refusal.to_string(),
            sent,
        }),
    };
}

/// What:
///  The dataset half of a snapshot's names.
pub(super) fn the_first_of_a_pair<'a>(pair: (&'a str, &'a str)) -> &'a str {
    return pair.0;
}

/// What:
///  The own name of one snapshot pair.
pub(super) fn the_second_of_a_pair<'a>(pair: (&'a str, &'a str)) -> &'a str {
    return pair.1;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_reads_tests.rs"]
mod tests;
