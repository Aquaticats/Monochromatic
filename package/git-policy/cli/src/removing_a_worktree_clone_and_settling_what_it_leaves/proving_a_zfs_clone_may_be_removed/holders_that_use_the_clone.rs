//! What:
//!  Which holders a fresh scan saw only holding the mount,
//!  and which are shown to use the clone.
//! Why:
//!  A program that holds only a copy of the mount (Steam's container) and one
//!  that uses a file in the clone are told apart by the same per-task reads the
//!  forced act uses.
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
    TaskHolds,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;

/// What:
///  Classify each holder namespace:
///  one whose task is shown to use the clone
///  (working directory,
///  root,
///  open file,
///  running program or mapping under a mount)
///  names the holder namespace;
///  one whose tasks show none is mount-only.
/// Why:
///  A program that holds only a copy of the mount (Steam's container) and one
///  that uses a file in the clone are told apart by the same per-task reads the
///  forced act uses.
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
        let points: Vec<std::path::PathBuf> = holder
            .mounts
            .iter()
            .map(|mount| return mount.mount_point.clone())
            .collect();
        let Ok(tasks) = namespaces.the_processes_of(holder.namespace.as_str()) else {
            continue;
        };
        for task in tasks {
            if let TaskHolds::Holds(how) =
                namespaces.why_this_task_holds(task.as_path(), points.as_slice())
            {
                let pid: String = task
                    .file_name()
                    .and_then(|name| return name.to_str())
                    .map_or_else(|| return String::from("?"), String::from);
                using.push(format!(
                    "namespace {} at {} is used by process {pid} in {}",
                    holder.namespace,
                    points
                        .iter()
                        .map(|point| return point.display().to_string())
                        .collect::<Vec<String>>()
                        .join(", "),
                    how.said()
                ));
                break;
            }
        }
    }
    return using;
}
