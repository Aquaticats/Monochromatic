//! What:
//!  The holders the removal still stops for,
//!  and whether a copy follows the host's unmount.
//! Why:
//!  A namespace whose clone mounts all follow the host's unmount is no holder the removal must stop for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = holdersThatStopTheUnmount(scan, at, inside);
//! ```

/// Mount rows and namespace tables.
use super::receiver_closure::MountRow;
/// The holders that use the clone,
/// and the namespace task reads.
use super::holders_that_use_the_clone::holder_uses_the_clone;
use super::the_live_process_table::TheLiveProcessTable;
use super::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use std::path::Path;
/// The mount table readers.
use super::the_mount_table_the_act_reads::rows_of;
/// The reads inside a holder namespace.
use super::the_reads_inside_a_holder_namespace::TheReadsInsideAHolderNamespace;
/// The holder scan a scan produces.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
/// The slot the bind is about.
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout;

/// Whether every mount one holder namespace holds of the clone follows the host's unmount.
/// Why:
///  A mount under a shared parent carries `shared:` or `master:`,
///  and the trial showed the host's unmount at the slot takes such a copy away,
///  so the namespace is not a holder the removal must stop for.
pub(super) fn every_copy_follows(
    rows: &[MountRow],
    holder: &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder,
) -> bool {
    let mut mounted: usize = 0;
    for mount in &holder.mounts {
        let mut found_row: Option<&MountRow> = None;
        for row in rows.iter() {
            if u64::from(row.mount_id) == mount.mount_id {
                found_row = Some(row);
                break;
            }
        }
        let Some(row) = found_row else {
            return false;
        };
        mounted += 1;
        if row.shared.is_empty() && row.master.is_none() {
            return false;
        }
    }
    return mounted > 0;
}

/// The holders the removal still stops for:
/// every namespace whose clone mounts do not all follow the host's unmount,
/// and every namespace whose table could not be read,
/// because a read the handler cannot make is a blind spot and refuses.
pub(super) fn holders_that_stop_the_unmount(
    scan: &HolderScan,
    at: &TheSlotTheBindIsAbout<'_>,
    inside: &dyn TheReadsInsideAHolderNamespace,
) -> HolderScan {
    let mut kept: Vec<crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder> = Vec::new();
    for holder in &scan.holders {
        match inside.the_table_in(holder, at.slot_path) {
            Ok((table, _at)) => {
                let rows: Vec<MountRow> = rows_of(table.as_str());
                if !every_copy_follows(rows.as_slice(), holder) {
                    kept.push(holder.clone());
                }
            }
            Err(_) => kept.push(holder.clone()),
        }
    }
    return HolderScan {
        holders: kept,
        ..scan.clone()
    };
}

/// What:
///  The holders that stop an ordinary removal:
///  only those whose tasks use the clone.
/// Why:
///  A holder that only keeps a copy of the mount does not cancel a removal without force;
///  the fresh scan after the unmount owes its destruction instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = holdersThatStopAnOrdinaryRemoval(remaining, procRoot, stated);
/// ```
pub(super) fn holders_that_stop_an_ordinary_removal(
    remaining: HolderScan,
    proc_root: &Path,
    stated: Option<&dyn AHolderNamespacesTasks>,
) -> HolderScan {
    let live: TheLiveProcessTable<'_> = TheLiveProcessTable {
        records_root: proc_root,
    };
    let namespaces: &dyn AHolderNamespacesTasks = stated.unwrap_or(&live);
    let mut using: Vec<NamespaceHolder> = Vec::new();
    for holder in remaining.holders.iter() {
        if holder_uses_the_clone(holder, namespaces) {
            using.push(holder.clone());
        }
    }
    return HolderScan {
        holders: using,
        ..remaining
    };
}
