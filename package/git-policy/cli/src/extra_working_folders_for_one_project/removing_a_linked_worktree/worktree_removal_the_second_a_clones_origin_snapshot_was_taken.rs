//! What:
//!  The second the add of a ZFS clone took its snapshot of the checkout,
//!  asked of the pool,
//!  or why it cannot be said.
//! Why:
//!  A file of the clone whose change time is before that second stands as the add put it there
//!  (`an_ignored_file_unchanged_since_a_second.rs`).
//!  The answer is used to remove files,
//!  so it is given only for the clone and the snapshot the add recorded,
//!  and only while the clocks agree with the order things happened in.
//!  A clock that was set back and then set right again between the add and a change leaves no trace here:
//!  a change made in that span can carry an earlier time than the snapshot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const second = secondTheAddTookItsSnapshot(binding, admin); // throws why it cannot be said
//! ```

/// Import the add's binding record.
/// What:
///  `BindingRecord` is what the add wrote down about its clone and the snapshot it cloned.
/// Why:
///  It names both objects and their GUIDs
///  (a GUID is the number the pool gives one object and never gives another).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingRecord } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the name of the file that records who made the worktree.
/// What:
///  `ADDED_RECORD_NAME` is the file's name inside the worktree's Git registration.
/// Why:
///  The add writes it when it has finished,
///  so it dates the registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ADDED_RECORD_NAME } from './worktree_added_by_the_wrapper';
/// ```
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::ADDED_RECORD_NAME;
/// Import the questions a removal puts to the pool.
/// What:
///  `RemovalPoolReads` is an interface (a `trait`) whose `identity` answers one object's numbers and properties,
///  and `LiveRemovalReads` is the implementation that asks the running kernel.
/// Why:
///  The decision takes the interface,
///  so a test answers it without a pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type RemovalPoolReads, LiveRemovalReads } from './removal_reads';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
};
/// Import the pool's answer about one object.
/// What:
///  `DatasetIdentity` holds fixed numbers (`stats`) and a list of named properties.
/// Why:
///  The GUID,
///  a clone's origin and a snapshot's creation time are read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DatasetIdentity } from 'zfs-request-to-openzfs-kernel-device';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
/// Import the pool's list of named values.
/// What:
///  `NvList` maps names to values,
///  as a JSON object does.
/// Why:
///  A property arrives as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NvList } from 'zfs-request-to-openzfs-kernel-device';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
/// Import the pool's GUID type.
/// What:
///  `DatasetGuid` is the number of one object of the pool,
///  and `file_name` writes it in decimal.
/// Why:
///  The record's GUIDs are compared with the pool's numbers as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatasetGuid } from './dataset_guid';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// Import the reading of a file's numbers.
/// What:
///  `MetadataExt` adds `mtime()`,
///  the modification time in whole seconds since 1970.
/// Why:
///  The record's own time is compared with the snapshot's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat } from 'node:fs/promises'; // Stats has mtime built in
/// ```
use std::os::unix::fs::MetadataExt as _;
/// Import the borrowed path type.
/// What:
///  `Path` is a view of a filesystem path somebody else owns.
/// Why:
///  The registration folder is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;
/// Import the wall clock.
/// What:
///  `SystemTime` is a reading of the computer's clock,
///  and `UNIX_EPOCH` the start of 1970.
/// Why:
///  A creation time later than now shows a clock that was set back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now()
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  The number one property of the pool's answer holds under `value`,
///  or nothing when it holds none;
///  `u64` is an unsigned 64-bit whole number,
///  the pool's own type.
/// Why:
///  Each property is a list of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const valueOf = (property: NvList): bigint | undefined => property.value;
/// ```
fn value_of(property: &NvList) -> Option<u64> {
    // `get_u64` answers the named number, or nothing.
    return property.get_u64("value");
}

/// What:
///  The second the pool says the add's origin snapshot was created,
///  provided the clone is the one the add made,
///  its origin is that snapshot,
///  and the second lies neither after `registered` (when the add finished) nor after `now`.
///  All three times are `i64` whole seconds since 1970 (not `u64`),
///  the type a file's times are read in.
/// Why:
///  An answer about another object,
///  or from clocks that disagree with the order of events,
///  would prove files unchanged that were not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function secondTheOriginSnapshotWasTaken(reads, binding, registered: number, now: number): number // throws
/// ```
///
/// # Errors
/// The sentence saying what could not be asked or did not agree.
pub(crate) fn second_the_origin_snapshot_was_taken(
    reads: &dyn RemovalPoolReads,
    binding: &BindingRecord,
    registered: i64,
    now: i64,
) -> Result<i64, String> {
    // What: `&..` lends the name; `?` hands a failure to the caller at once and otherwise takes the value out.
    // Why:  a clone the pool does not answer for proves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clone = reads.identity(binding.cloneDataset); // throws
    // ```
    let clone: DatasetIdentity = reads.identity(&binding.clone_dataset)?;
    // What: `map` turns a present GUID into its decimal text with the named function, and `Some(..)` is "present".
    // Why:  a record with no GUID, or another object under the name, is not the add's clone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (binding.cloneGuid?.toString() !== String(clone.guid)) throw
    // ```
    if binding.clone_guid.map(DatasetGuid::file_name) != Some(clone.stats.dds_guid.to_string()) {
        return Err(format!(
            "the dataset {} is not the clone the add made",
            binding.clone_dataset
        ));
    }
    // What: `origin()` is the name of the snapshot a clone was made from.
    // Why:  the change times count from that snapshot and no other.
    if clone.stats.origin() != binding.origin_snapshot {
        return Err(format!(
            "the clone {} does not name the add's snapshot as its origin",
            binding.clone_dataset
        ));
    }
    // The same question for the snapshot.
    let origin: DatasetIdentity = reads.identity(&binding.origin_snapshot)?;
    // The same comparison of the GUID.
    if binding.origin_snapshot_guid.map(DatasetGuid::file_name)
        != Some(origin.stats.dds_guid.to_string())
    {
        return Err(format!(
            "the snapshot {} is not the one the add took",
            binding.origin_snapshot
        ));
    }
    // What: each property is a list of its own holding `value`; `and_then` asks the second question only when the first
    //       answered, and `let Some(..) = .. else` leaves when either did not.
    // Why:  the creation time is what the whole proof rests on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const creation = origin.properties.creation?.value; if (creation === undefined) throw
    // ```
    let Some(creation) = origin.properties.get_list("creation").and_then(value_of) else {
        return Err(format!(
            "the pool does not say when {} was taken",
            binding.origin_snapshot
        ));
    };
    // What: `i64::try_from` converts the unsigned number and refuses one too large.
    // Why:  it is compared with file times, which are signed.
    let Ok(second) = i64::try_from(creation) else {
        return Err(format!(
            "the creation time of {} is out of range",
            binding.origin_snapshot
        ));
    };
    if second > now {
        return Err(format!(
            "{} says it was taken later than now, so the computer's clock was set back",
            binding.origin_snapshot
        ));
    }
    if second > registered {
        return Err(format!(
            "{} says it was taken after the add had finished, so the computer's clock was set back",
            binding.origin_snapshot
        ));
    }
    // `Ok(..)` is the success answer.
    return Ok(second);
}

/// What:
///  [`second_the_origin_snapshot_was_taken`] asked of the running kernel,
///  with the registration's own record and the clock of now.
/// Why:
///  This is what the look before a removal calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function secondTheAddTookItsSnapshot(binding, admin): number // throws
/// ```
///
/// # Errors
/// The record's time,
/// the clock or the pool cannot be read,
/// or what [`second_the_origin_snapshot_was_taken`] refuses.
pub(crate) fn second_the_add_took_its_snapshot(
    binding: &BindingRecord,
    admin: &Path,
) -> Result<i64, String> {
    // What: `match` takes the two cases apart: the record's numbers, or the failure.
    // Why:  without the time the add finished, a clock set back cannot be noticed.
    let registered: i64 = match std::fs::symlink_metadata(admin.join(ADDED_RECORD_NAME)) {
        Ok(metadata) => metadata.mtime(),
        Err(error) => {
            return Err(format!(
                "the record of the add in {} cannot be read ({error})",
                admin.display()
            ));
        }
    };
    // What: `duration_since` fails only for a clock before 1970.
    // Why:  such a clock dates nothing.
    let Ok(since) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return Err(String::from("the computer's clock cannot be read"));
    };
    let Ok(now) = i64::try_from(since.as_secs()) else {
        return Err(String::from("the computer's clock is out of range"));
    };
    // What: `LiveRemovalReads::open()` checks that the loaded ZFS module is one this program knows, then opens it.
    // Why:  the same gate stands before every other question a removal asks the pool.
    let reads: LiveRemovalReads = LiveRemovalReads::open()?;
    // `&reads` lends the live pool as the interface.
    return second_the_origin_snapshot_was_taken(&reads, binding, registered, now);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_the_second_a_clones_origin_snapshot_was_taken_tests.rs"]
mod tests;
