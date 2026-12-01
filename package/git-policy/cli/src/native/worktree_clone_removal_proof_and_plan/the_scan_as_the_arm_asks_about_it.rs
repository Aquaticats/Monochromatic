//! What:
//!  One fresh holder scan in the two shapes the forced arm is asked about it:
//!  the rows it weighs,
//!  and the reads that could not be made.
//! Why:
//!  The removal asks the arm twice for two forces,
//!  once before the clone leaves its slot and once after the plan,
//!  and the question is the same one both times.
//!  One function builds it,
//!  so the two call sites cannot describe two different reads of one scan.
//!  It lives in a file of its own because both of those call sites use it:
//!  neither may use the other,
//!  which the crate's file-order rule holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const asked = theHoldersTheScanNamed(scan);   // { rows, blind }
//! ```

use crate::clone_holder_scan::holder_scan::HolderScan;
use crate::clone_holder_scan::incomplete_reads::IncompleteRead;
use crate::clone_holder_scan::namespace_holder::NamespaceHolder;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderTheScanNamed,
};

/// What:
///  One scan in the two shapes the arm's question is made of.
/// Why:
///  The rows are the holders the arm weighs,
///  and the blind lines are the namespaces it refuses on,
///  so a caller that holds both can ask the same question at either point of
///  the order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheScanAsTheArmAsksFor = { rows; blind };
/// ```
pub(crate) struct TheScanAsTheArmAsksFor {
    /// One entry per holder namespace the scan found.
    pub(crate) rows: Vec<AHolderTheScanNamed>,
    /// One sentence per read that left a namespace's mounts unknown.
    pub(crate) blind: Vec<String>,
}

/// What:
///  One scan as the forced arm is asked about it:
///  every holder namespace it named,
///  and the reads it could not make that leave a namespace's mounts unknown.
/// Why:
///  The order asks the arm both before the unmount,
///  where a refusal leaves the
///  clone at its slot,
///  and after the plan,
///  and the arm's question is the same one,
///  so one function builds it once and the two call sites cannot drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = theHoldersTheScanNamed(scan);   // { rows, blind }
/// ```
pub(crate) fn the_holders_the_scan_named(scan: &HolderScan) -> TheScanAsTheArmAsksFor {
    let mut rows: Vec<AHolderTheScanNamed> = Vec::with_capacity(scan.holders.len());
    for holder in &scan.holders {
        // What: every mount of the clone this namespace holds, as the namespace spells it.
        // Why:  the act names where a holder keeps the copy, and the reads it makes of the namespace's tasks are
        //  compared with those paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mounts = holder.mounts.map((m) => ({ mountId: m.mountId, mountPoint: m.mountPoint }));
        // ```
        let mut mounts: Vec<AHeldMount> = Vec::with_capacity(holder.mounts.len());
        for mount in &holder.mounts {
            mounts.push(AHeldMount {
                mount_id: mount.mount_id,
                mount_point: mount.mount_point.clone(),
            });
        }
        rows.push(AHolderTheScanNamed {
            at: the_scan_line(holder),
            namespace: String::from(holder.namespace()),
            mounts,
            task: holder.task.clone(),
        });
    }
    // What: the reads the scan could not make that say it did not read every namespace it meant to.
    // Why:  a namespace whose mounts are unknown is a state force has nothing to pass, so the act refuses it before any
    //  signal; a namespace link this account may not read at all is the destroy-anyway residual the project accepted,
    //  and a task that ended between the listing and the read is churn, so neither is one of these.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blind = scan.incomplete.filter(meansTheScanFellShort).map(describe);
    // ```
    let mut blind: Vec<String> = Vec::new();
    for read in &scan.incomplete {
        if !the_scan_fell_short(read) {
            continue;
        }
        blind.push(the_blind_line(read));
    }
    return TheScanAsTheArmAsksFor {
        rows,
        blind,
    };
}

/// What:
///  Whether one incomplete read says the scan did not read a namespace it
///  meant to read.
/// Why:
///  The act refuses on such a read,
///  and two kinds must not be among them:
///  a thread whose mount-namespace link this account may not read,
///  which on this machine is most of the process table (719 of 1045 entries
///  read on 2026-11-30),
///  so refusing there would refuse every ordinary removal,
///  and a task that ended between the listing and its read,
///  which is churn the namespace's other tasks answer.
///  A namespace whose table could not be opened,
///  one no live task was left to read through,
///  and the scan's own listing and namespace bounds are the reads that leave
///  the act not knowing what stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fellShort = ['listing','table-unreadable','no-live-member','namespaces-past-the-bound'].includes(read.kind());
/// ```
fn the_scan_fell_short(read: &IncompleteRead) -> bool {
    return matches!(
        read,
        IncompleteRead::Listing { .. }
            | IncompleteRead::TableUnreadable { .. }
            | IncompleteRead::NoLiveMember { .. }
            | IncompleteRead::NamespacesPastTheBound { .. }
    );
}

/// What:
///  One incomplete read in the words the act's refusal quotes.
/// Why:
///  The refusal names what the scan could not read,
///  and each cause names its own namespace or folder,
///  so a person can look at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `${read.kind()} ${read.namespace() ?? read.procRoot}`;
/// ```
fn the_blind_line(read: &IncompleteRead) -> String {
    let word: &str = read.kind();
    return match read {
        IncompleteRead::Listing {
            proc_root,
            reason,
        } => format!("{word} of {}: {reason}", proc_root.display()),
        IncompleteRead::TableUnreadable {
            namespace,
            task,
            reason,
        } => format!("{word} in {namespace} through {}: {reason}", task.display()),
        IncompleteRead::NoLiveMember {
            namespace,
            tasks_tried,
            reason,
        } => format!("{word} in {namespace} after {tasks_tried} tasks: {reason}"),
        IncompleteRead::NamespacesPastTheBound {
            bound,
        } => format!("{word} at {bound} namespaces"),
        other => format!("{word} in {}", other.namespace().unwrap_or("this machine")),
    };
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
