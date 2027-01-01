//! What:
//!  The pool the two commands read,
//!  opened when a read first needs it and never before.
//! Why:
//!  Both commands refuse a caller's mistake before they read the pool:
//!  the cancellation proves the slot's records first,
//!  and the settling command reads the claim,
//!  the binding and the two confirming values first,
//!  so a mistyped slot must not need `/dev/zfs` at all.
//!  The compatibility gate runs before the device is opened for the whole removal
//!  (`removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads`,
//!  which holds that order),
//!  so the absence reader here opens after the pool's own open answered,
//!  and one asked-for read runs the gate and then opens.
//!  A command that answered a typo with "the device is absent" would send a
//!  person to the kernel for a mistake they made,
//!  and a control on this machine must never open this machine's pool
//!  (`AGENTS.md`,
//!  "no test or probe on the host that opens `/dev/zfs`"),
//!  which is why no control of this file reads the pool on this machine:
//!  the guest arm of the grammar is where a read is opened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pool = new ThePoolACommandReadsWhenAsked();
//! pool.snapshotsOf(clone, guid); // the gate runs, then the device opens, once
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
    ZfsDatasetReader,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use std::cell::OnceCell;

/// What:
///  The pool one command reads:
///  the removal's reads and the absence proof's reader over one device,
///  opened at the first read that needs it.
/// Why:
///  The cancellation takes both seams and the settling command takes the reader,
///  so one value with both answers is what the grammar can build before it knows
///  whether the command will read the pool at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePool = { pool: OnceCell<Result<LiveRemovalReads, string>>; children: OnceCell<Result<ZfsDatasetReader, ReadFailure>> };
/// ```
pub(crate) struct ThePoolACommandReadsWhenAsked {
    /// The removal's reads,
    /// opened by the first pool request,
    /// which runs the compatibility gate first.
    pool: OnceCell<Result<LiveRemovalReads, String>>,
    /// The absence proof's reader,
    /// opened after the pool's own open answered,
    /// so the gate speaks before the device does.
    children: OnceCell<Result<ZfsDatasetReader, ReadFailure>>,
}

impl ThePoolACommandReadsWhenAsked {
    /// The pool nothing has opened yet.
    pub(crate) fn not_opened() -> ThePoolACommandReadsWhenAsked {
        return ThePoolACommandReadsWhenAsked {
            pool: OnceCell::new(),
            children: OnceCell::new(),
        };
    }

    /// The removal's reads,
    /// opened once,
    /// with the gate's own refusal kept as it answered.
    fn the_removal_s_reads(&self) -> Result<&LiveRemovalReads, String> {
        return match self.pool.get_or_init(LiveRemovalReads::open).as_ref() {
            Ok(reads) => Ok(reads),
            Err(said) => Err(said.clone()),
        };
    }

    /// The absence proof's reader,
    /// whose open waits for the pool's own open so the gate speaks first.
    fn the_absence_reader(&self) -> Result<&ZfsDatasetReader, ReadFailure> {
        if self.children.get().is_none() {
            let opened: Result<ZfsDatasetReader, ReadFailure> = self.open_the_absence_reader();
            let _ = self.children.set(opened);
        }
        return match self.children.get() {
            Some(Ok(reader)) => Ok(reader),
            Some(Err(failure)) => Err(failure.clone()),
            None => unreachable!("the absence reader was set just above"),
        };
    }

    /// Open the absence reader after the removal's own pool open answered.
    fn open_the_absence_reader(&self) -> Result<ZfsDatasetReader, ReadFailure> {
        match self.the_removal_s_reads() {
            Ok(_) => {}
            Err(said) => return Err(ReadFailure::at(said)),
        }
        return match ZfsDatasetReader::open() {
            Ok(reader) => Ok(reader),
            Err(error) => Err(ReadFailure::at(error.to_string())),
        };
    }
}

impl RemovalPoolReads for ThePoolACommandReadsWhenAsked {
    fn pool_guid(
        &self,
        pool: &str,
    ) -> Result<DatasetGuid, String> {
        return self.the_removal_s_reads()?.pool_guid(pool);
    }

    fn identity(
        &self,
        name: &str,
    ) -> Result<DatasetIdentity, String> {
        return self.the_removal_s_reads()?.identity(name);
    }

    fn snapshots_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return self
            .the_removal_s_reads()?
            .snapshots_of(dataset, dataset_guid);
    }

    fn bookmarks_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return self
            .the_removal_s_reads()?
            .bookmarks_of(dataset, dataset_guid);
    }
}

impl DatasetReader for ThePoolACommandReadsWhenAsked {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return self.the_absence_reader()?.identity(dataset);
    }

    fn next_child(
        &self,
        parent: &str,
        cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        let reader: &ZfsDatasetReader = match self.the_absence_reader() {
            Ok(reader) => reader,
            Err(failure) => return Err(failure.said),
        };
        return reader.next_child(parent, cursor);
    }
}
