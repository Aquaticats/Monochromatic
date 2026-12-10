//! What:
//!  One fresh holder scan in the shape the forced arm is asked about it:
//!  the rows it weighs.
//! Why:
//!  The removal asks the arm twice for two forces,
//!  once before the clone leaves its slot and once after the plan,
//!  and the question is the same one both times.
//!  One function builds it,
//!  so the two call sites cannot describe two different reads of one scan.
//!  It lives in a file of its own because both of those call sites use it:
//!  neither may use the other,
//!  which the crate's file-order rule holds.
//!  The reads a scan could not finish are not part of it:
//!  by the owner's answer of 2026-12-01,
//!  no unfinished read of the scan stops a two-force removal,
//!  so the arm is asked about the holders the scan named alone,
//!  and the report prints how many reads were unfinished,
//!  which is where the answer puts the count
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "One answer of 2026-12-01:
//!  no unfinished read of the holder scan stops a two-force removal").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const rows = theHoldersTheScanNamed(scan);   // AHolderTheScanNamed[]
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderTheScanNamed,
};

/// What:
///  The mounts of one scan,
///  in the shape the forced arm is asked about them.
/// Why:
///  A scan's mounts are the kernel's own rows,
///  and the arm reads the processes of the command's own namespace that reach those paths,
///  so the removal's own mounts and a holder namespace's mounts travel in one shape.
///  One function builds both,
///  so a control and a release cannot disagree about a mount's number or its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mounts = theMountsTheScanNamed(scan.ownMounts);   // AHeldMount[]
/// ```
pub(crate) fn the_mounts_the_scan_named(mounts: &[HeldMount]) -> Vec<AHeldMount> {
    let mut rows: Vec<AHeldMount> = Vec::with_capacity(mounts.len());
    for mount in mounts {
        rows.push(AHeldMount {
            mount_id: mount.mount_id,
            mount_point: mount.mount_point.clone(),
        });
    }
    return rows;
}

/// What:
///  One scan as the forced arm is asked about it:
///  every holder namespace it named.
/// Why:
///  The order asks the arm both before the unmount,
///  where a refusal leaves the
///  clone at its slot,
///  and after the plan,
///  and the arm's question is the same one,
///  so one function builds it once and the two call sites cannot drift.
///  A read the scan could not finish is no part of the answer:
///  the act ends the holders it saw and goes on,
///  and the report prints how many reads were unfinished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = theHoldersTheScanNamed(scan);   // AHolderTheScanNamed[]
/// ```
pub(crate) fn the_holders_the_scan_named(scan: &HolderScan) -> Vec<AHolderTheScanNamed> {
    let mut rows: Vec<AHolderTheScanNamed> = Vec::with_capacity(scan.holders.len());
    for holder in &scan.holders {
        // What: every mount of the clone this namespace holds, as the namespace spells it.
        // Why:  the act names where a holder keeps the copy, and the reads it makes of the namespace's tasks are
        //  compared with those paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mounts = theMountsTheScanNamed(holder.mounts);
        // ```
        let mounts: Vec<AHeldMount> = the_mounts_the_scan_named(holder.mounts.as_slice());
        rows.push(AHolderTheScanNamed {
            at: the_scan_line(holder),
            namespace: String::from(holder.namespace()),
            mounts,
            task: holder.task.clone(),
        });
    }
    return rows;
}

/// What:
///  One holder namespace as the scan wrote it,
///  in the one line a sentence lists it by.
/// Why:
///  A holder is a namespace and the mounts of this clone it keeps,
///  and a person reads where the copy is rather than a namespace's number alone,
///  so the line names both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `namespace ${holder.namespace} holds it at ${holder.mounts.map((m) => m.mountPoint).join(', ')}`;
/// ```
fn the_scan_line(holder: &NamespaceHolder) -> String {
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        points.push(mount.mount_point.display().to_string());
    }
    return format!(
        "namespace {} holds it at {}",
        holder.namespace,
        points.join(", ")
    );
}
