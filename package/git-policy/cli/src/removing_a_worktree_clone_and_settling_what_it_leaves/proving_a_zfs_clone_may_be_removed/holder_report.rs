//! What:
//!  One all-namespace scan's answer as a report that names holders reads it:
//!  the namespaces other than the reader's own that hold the dataset,
//!  with one live task and one mount point each,
//!  the mounts of the reader's own namespace,
//!  and every read the scan could not complete.
//! Why:
//!  A scan's own value keeps the reader's table apart from the other namespaces' and counts in the scan's words,
//!  and `doctor` names a holder by its namespace and a representative task
//!  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`;
//!  plan step 18,
//!  "the holders of a clone by namespace ID and representative PID,
//!  read from step 9's all-namespace scan result").
//!  The mapping lives here rather than at each report because the scan's own types are this crate's removal-side ones:
//!  a caller that names them would name this folder's dependence on the namespace scan,
//!  and the removal's own refusal and the report must name one holder in one way.
//!  A task that ended between the scan's listing and its table read leaves no task to name,
//!  so the scan's own incomplete list carries the namespace instead and no holder is invented for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = theHoldersOfOneClone(clone, guid);   // throws the scan's own refusal
//! answer.holders.forEach((held) => console.log(`${held.namespace} holds it at ${held.mountPoint} (task ${held.task})`));
//! ```

/// The scan's own value and the live scan a removal and a report share.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
/// One namespace the scan saw holding the dataset,
/// and one live task in it.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::incomplete_reads::IncompleteRead;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::{
    FreshHolderScan,
    TheLiveHolderScan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holder_words_a_report_prints::the_process_number_of_a_scan_task;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One namespace that holds the dataset and one task a person can look at.
/// Why:
///  A namespace a person can name is the place the mount lives,
///  and a task is what another run can look at,
///  so both travel with the mount point the scan matched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = { namespace: 'mnt:[4026532001]', task: 4242, mountPoint: '/home/user/.cache/cli-git/staged-7' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AProvenHolder {
    /// The mount namespace's own identity,
    /// as the kernel prints it.
    pub namespace: String,
    /// One live task in that namespace.
    pub task: u32,
    /// Where the mount stands in that namespace.
    pub mount_point: PathBuf,
}

/// What:
///  One scan's answer,
///  as the lines that name holders read it.
/// Why:
///  The reader's own mounts are not a namespace a removal must unmount elsewhere,
///  and they are the first thing a person acts on,
///  so they are kept apart from the other namespaces' holders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersOfOneClone = { holders; ownMounts; ownNamespace; incomplete };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheHoldersOfOneClone {
    /// Every namespace other than the reader's own that holds the dataset.
    pub holders: Vec<AProvenHolder>,
    /// The mounts of the dataset in the reader's own namespace.
    pub own_mounts: Vec<PathBuf>,
    /// The reader's own namespace identity,
    /// and nothing when it could not be read.
    pub own_namespace: Option<String>,
    /// Every read the scan could not complete,
    /// in order.
    /// Consecutive task paths can share the cause and the path pattern.
    pub incomplete: Vec<String>,
}

/// What:
///  One fresh all-namespace scan of one clone,
///  as the lines that name holders read it.
/// Why:
///  The report and a removal ask the same question of the same machine,
///  so both take the scan from `TheLiveHolderScan` and only the shape the answer is printed in differs.
///
/// # Errors
///
/// The scan's own run nonce could not be made,
/// which the reader's sentence says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theHoldersOfOneClone(clone, guid);
/// ```
pub fn the_holders_of_one_clone(
    clone: &str,
    clone_guid: DatasetGuid,
) -> Result<TheHoldersOfOneClone, String> {
    let scan: HolderScan = match TheLiveHolderScan.holders_of(clone, clone_guid) {
        Ok(scan) => scan,
        Err(stop) => return Err(stop.message()),
    };
    return Ok(holders_of(&scan));
}

/// What:
///  One scan's answer in the shape a report prints it.
/// Why:
///  A control drives this function from a value it wrote,
///  so the mapping a live scan takes is the one a control proves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = holdersOf(scan);
/// ```
pub fn holders_of(scan: &HolderScan) -> TheHoldersOfOneClone {
    let mut holders: Vec<AProvenHolder> = Vec::new();
    for holder in &scan.holders {
        for mount in &holder.mounts {
            holders.push(AProvenHolder {
                namespace: String::from(holder.namespace()),
                task: a_task_number(holder.task.as_path()),
                mount_point: mount.mount_point.clone(),
            });
        }
    }
    // A task that ended between the scan's listing and its table read leaves
    // no namespace whose mounts are proved, and the scan's own incomplete list
    // already names it, so no holder stands in for it here.
    let mut own_mounts: Vec<PathBuf> = Vec::with_capacity(scan.own_mounts.len());
    for mount in scan.own_mounts.iter() {
        own_mounts.push(mount.mount_point.clone());
    }
    return TheHoldersOfOneClone {
        holders,
        own_mounts,
        own_namespace: scan.own_namespace.clone(),
        incomplete: describe_incomplete_reads(&scan.incomplete),
    };
}

/// What:
///  The process number one scan row names,
///  and zero when the row's task path names no process.
/// Why:
///  The scan prints a task as the path it read,
///  such as `/proc/1234/task/1235`,
///  and the process a person acts on is the number before `task`,
///  not its thread's number;
///  a path naming no number is a holder no person can look at,
///  and the namespace is still named and the row is not dropped,
///  because a holder whose task nobody can read still blocks a removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = theProcessNumberOfAScanTask(task) ?? 0;
/// ```
fn a_task_number(task: &Path) -> u32 {
    return the_process_number_of_a_scan_task(task).unwrap_or(0);
}

/// What:
///  One scan root's file holds,
///  in the shape doctor reads:
///  every other namespace that holds the clone and every read that fell short,
///  without the root handler's own mounts.
/// Why:
///  Root's scan runs in the handler's own mount namespace,
///  where the clone's slot mount is expected and not a holder another namespace keeps,
///  so the file's other namespaces are the holders `doctor` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theHoldersTheRootScanFiled(scan);
/// ```
pub(crate) fn the_holders_the_root_scan_filed(scan: &HolderScan) -> TheHoldersOfOneClone {
    let mut holders: Vec<AProvenHolder> = Vec::new();
    for holder in &scan.holders {
        for mount in &holder.mounts {
            holders.push(AProvenHolder {
                namespace: String::from(holder.namespace()),
                task: a_task_number(holder.task.as_path()),
                mount_point: mount.mount_point.clone(),
            });
        }
    }
    return TheHoldersOfOneClone {
        holders,
        own_mounts: Vec::new(),
        own_namespace: None,
        incomplete: describe_incomplete_reads(&scan.incomplete),
    };
}

/// What:
///  Recognize exactly a numeric process and thread in an unreadable Linux namespace link.
/// Why:
///  A different path or a different failure must keep its own explanation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function taskNumbers(read: IncompleteRead): [string, string] | undefined
/// ```
fn task_numbers(read: &IncompleteRead) -> Option<(&str, &str)> {
    let IncompleteRead::NamespaceLinkUnreadable {
        thread,
        ..
    } = read
    else {
        return None;
    };
    let (process, task) = thread
        .to_str()?
        .strip_prefix("/proc/")?
        .split_once("/task/")?;
    for number in [process, task] {
        if number.is_empty() || !number.as_bytes().iter().all(u8::is_ascii_digit) {
            return None;
        }
    }
    return Some((process, task));
}

/// What:
///  Keep one entry per failed read.
///  Adjacent unreadable thread paths share their explanation.
/// Why:
///  The report counts the entries before joining them.
///  One real scan had 1,023 such paths,
///  and every process and thread number matters when a person checks what the scan missed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeIncompleteReads(reads: IncompleteRead[]): string[]
/// ```
fn describe_incomplete_reads(reads: &[IncompleteRead]) -> Vec<String> {
    let mut lines = Vec::with_capacity(reads.len());
    let mut group_started = false;
    let mut remaining = reads.iter().peekable();
    while let Some(read) = remaining.next() {
        let mut next_names_a_task: bool = false;
        if let Some(next) = remaining.peek() {
            next_names_a_task = task_numbers(next).is_some();
        }
        if let Some((process, task)) = task_numbers(read)
            && (group_started || next_names_a_task)
        {
            let mut entry = if group_started {
                String::new()
            } else {
                format!(
                    "{} at /proc/PID/task/TID (PID/TID, one number when the IDs match) ",
                    read.kind()
                )
            };
            entry.push_str(process);
            if task != process {
                entry.push('/');
                entry.push_str(task);
            }
            lines.push(entry);
            group_started = true;
        } else {
            lines.push(the_scans_own_words(read));
            group_started = false;
        }
    }
    return lines;
}

/// What:
///  One incomplete read in the scan's own words.
/// Why:
///  The report says which cause kept it from proving an absence,
///  and the reason a reader of the scan's own result reads is the same one,
///  so the cause's own word is printed with the namespace and the task it belongs to.
fn the_scans_own_words(read: &IncompleteRead) -> String {
    if let IncompleteRead::RefusedLinksPastTheBound {
        counted,
        bound,
    } = read
    {
        return format!(
            "{} (listed {bound} of {counted} unreadable namespace links, {} omitted)",
            read.kind(),
            counted.saturating_sub(*bound)
        );
    }
    let mut words: String = String::from(read.kind());
    if let Some(namespace) = read.namespace() {
        words.push_str(format!(" in the namespace {namespace}").as_str());
    }
    if let Some(task) = read.task() {
        words.push_str(format!(" at {}", task.display()).as_str());
    }
    return words;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "holder_report_tests.rs"]
mod tests;
