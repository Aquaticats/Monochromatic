//! What:
//!  Which holders a fresh scan saw only holding the mount,
//!  and which are shown to use the clone.
//! Why:
//!  A program that holds only a copy of the mount (Steam's container) and one
//!  that uses a file in the clone are told apart by the same per-task reads the forced act uses.
//!   A task whose read is refused is not shown to use it,
//!  so an incomplete read alone stops no removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const using = holdersUsingTheClone(scan, namespaces);
//! const holders = theRootScanHoldersBeforeADelete(files, dataset, nonce, source);
//! ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;

/// What:
///  Classify each holder namespace:
///  one whose task is shown to use the clone
///  (working directory,
///  root,
///  open file,
///  running program or mapping under a mount) names the holder namespace;
///  one whose tasks show none is mount-only.
/// Why:
///  A program that holds only a copy of the mount (Steam's container) and one
///  that uses a file in the clone are told apart by the same per-task reads the forced act uses.
///   A task whose read is refused is not shown to use it,
///  so an incomplete read alone stops no removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const using = holdersUsingTheClone(scan, namespaces);
/// ```
pub(crate) fn holders_using_the_clone(
    scan: &HolderScan,
    namespaces: &dyn AHolderNamespacesTasks,
) -> Vec<String> {
    let mut using: Vec<String> = Vec::new();
    for holder in &scan.holders {
        let mut points: Vec<std::path::PathBuf> = Vec::new();
        for mount in &holder.mounts {
            points.push(mount.mount_point.clone());
        }
        let Some((pid, how)) = the_task_using_the_clone(holder, points.as_slice(), namespaces)
        else {
            continue;
        };
        let mut shown: Vec<String> = Vec::new();
        for point in &points {
            shown.push(point.display().to_string());
        }
        using.push(format!(
            "namespace {} at {} is used by process {pid} in {}",
            holder.namespace,
            shown.join(", "),
            how.said()
        ));
    }
    return using;
}

/// What:
///  Whether a task of one holder namespace is shown to use the clone.
/// Why:
///  The preflight before the unmount tells the same two apart,
///  so a holder that only has the mount does not stop an ordinary removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const using = holderUsesTheClone(holder, namespaces);
/// ```
pub(crate) fn holder_uses_the_clone(
    holder: &NamespaceHolder,
    namespaces: &dyn AHolderNamespacesTasks,
) -> bool {
    let mut points: Vec<std::path::PathBuf> = Vec::new();
    for mount in &holder.mounts {
        points.push(mount.mount_point.clone());
    }
    return the_task_using_the_clone(holder, points.as_slice(), namespaces).is_some();
}

/// What:
///  The first task of one holder namespace that uses the clone,
///  with its process number and how it holds the clone.
/// Why:
///  The report and the preflight ask the same per-task reads,
///  and a read that could not finish shows no use and stops no removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const task = theTaskUsingTheClone(holder, points, namespaces);
/// ```
fn the_task_using_the_clone(
    holder: &NamespaceHolder,
    points: &[std::path::PathBuf],
    namespaces: &dyn AHolderNamespacesTasks,
) -> Option<(String, HowItHolds)> {
    let Ok(tasks) = namespaces.the_processes_of(holder.namespace.as_str()) else {
        return None;
    };
    for task in tasks {
        if let TaskHolds::Holds(how) = namespaces.why_this_task_holds(task.as_path(), points) {
            let pid: String = match task.file_name() {
                Some(name) => match name.to_str() {
                    Some(text) => String::from(text),
                    None => String::from("?"),
                },
                None => String::from("?"),
            };
            return Some((pid, how));
        }
    }
    return None;
}
