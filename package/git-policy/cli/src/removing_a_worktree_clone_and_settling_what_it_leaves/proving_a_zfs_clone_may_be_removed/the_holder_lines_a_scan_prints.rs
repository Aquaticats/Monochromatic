//! What:
//!  The names one fresh scan prints for its holders:
//!  each mount,
//!  each namespace,
//!  the task it was read through and the process words a person acts on.
//! Why:
//!  A refusal and a report print the same list,
//!  and the held-worktree record keeps the same holder shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = theHolderLines(scan);
//! const holders = holdersForTheRecord(scan);
//! ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::AHolderOfAHeldWorktree;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holder_words_a_report_prints::{
    the_holder_line_for_a_report,
    the_process_number_of_a_scan_task,
    the_process_words_for_a_process_number,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_in_the_commands_namespace::the_path_holders_the_commands_namespace_has;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::TheCommandsOwnNamespace;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_podman_idle_pause::{
    the_only_podman_idle_pause,
    the_podman_pause_holder_line,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan_text::escape_path;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::holder_scan_mode::PROC_ROOT;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The holders one scan found in the shape the held-worktree record keeps.
/// Why:
///  The record needs the process number,
///  its namespace,
///  mount point and words,
///  and the scan's task path is the one place that names the process.
///
pub(crate) fn holders_for_the_record(scan: &HolderScan) -> Vec<AHolderOfAHeldWorktree> {
    let mut holders: Vec<AHolderOfAHeldWorktree> = Vec::new();
    for holder in &scan.holders {
        let pid: u32 = the_process_number_of_a_scan_task(holder.task.as_path()).unwrap_or(0);
        let words: String = the_process_words_for_a_process_number(pid, Path::new(PROC_ROOT));
        for mount in &holder.mounts {
            holders.push(AHolderOfAHeldWorktree {
                pid,
                namespace: String::from(holder.namespace()),
                mount_point: mount.mount_point.display().to_string(),
                process_words: words.clone(),
            });
        }
    }
    return holders;
}

/// What:
///  The names one scan found,
///  so a refusal and a report print the same list.
/// Why:
///  The result's holders are namespaces with mounts,
///  and a person needs the namespace and each mount it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = theHolderLines(scan);
/// ```
pub(crate) fn the_holder_lines(scan: &HolderScan) -> Vec<String> {
    return the_holder_lines_in(scan, Path::new(PROC_ROOT));
}

/// What:
///  The names one scan found,
///  read against the process tree the caller names,
///  so a control's fixture tree decides which holder is Podman's idle pause process.
/// Why:
///  The release reads `/proc` and a control reads a fixture tree,
///  and the two answer one list the refusal and the report both print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = theHolderLinesIn(scan, '/proc');
/// ```
pub(crate) fn the_holder_lines_in(
    scan: &HolderScan,
    records_root: &Path,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // What: the words naming this process behind the mounts of this process's own namespace.
    // Why:  a person acting on a holder line needs the program, its process number and when it started,
    //  and this process is the one whose table those mounts came from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownProcess = theProcessWordsForAProcessNumber(process.pid, '/proc');
    // ```
    let own_process: String =
        the_process_words_for_a_process_number(std::process::id(), Path::new(PROC_ROOT));
    for mount in &scan.own_mounts {
        lines.push(format!(
            "this process's own namespace holds it at {} ({own_process})",
            escape_path(&mount.mount_point)
        ));
    }
    add_other_namespaces(&mut lines, scan, records_root);
    return lines;
}

/// What:
///  Name the task the scan read through and each mount its namespace held.
/// Why:
///  An unmount refusal is about the copies outside the handler's own namespace.
///  Its own slot is expected to be mounted before an unmount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const holder of scan.holders) for (const mount of holder.mounts) lines.push(describe(holder, mount));
/// ```
pub(super) fn add_other_namespaces(
    lines: &mut Vec<String>,
    scan: &HolderScan,
    records_root: &Path,
) {
    // What: one holder namespace whose only process is Podman's idle pause process, and nothing when another holder
    //  or a second process in that namespace stands.
    // Why:  the line names Podman's process and the command that frees its copy only where that process alone holds
    //  the clone; every other holder keeps the line it had before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pausePid = scan.holders.length === 1 ? theOnlyPodmanIdlePause(scan.holders[0], recordsRoot) : undefined;
    // ```
    let pause_pid: Option<i32> = match scan.holders.as_slice() {
        [holder] => {
            the_only_podman_idle_pause(holder.task.as_path(), holder.namespace(), records_root)
        }
        _ => None,
    };
    for holder in &scan.holders {
        for mount in &holder.mounts {
            // What: Podman's idle pause process alone, which no removal signals, and every other holder through the
            //  report line that names its program, process number and start time.
            // Why:  prefer the words that give a person the command for Podman's own holder, and keep main's report
            //  line for every holder that is not that one process alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (pausePid !== undefined) lines.push(thePodmanPauseHolderLine(holder.namespace(), ..., pausePid));
            // else lines.push(theHolderLineForAReport(holder.namespace(), holder.task, mount.mountId, mount.mountPoint, '/proc'));
            // ```
            if let Some(pid) = pause_pid {
                lines.push(the_podman_pause_holder_line(
                    holder.namespace(),
                    escape_path(&mount.mount_point).as_str(),
                    mount.mount_id,
                    escape_path(&holder.task).as_str(),
                    pid,
                ));
                continue;
            }
            lines.push(the_holder_line_for_a_report(
                holder.namespace(),
                holder.task.as_path(),
                mount.mount_id,
                mount.mount_point.as_path(),
                Path::new(PROC_ROOT),
            ));
        }
    }
}

/// What:
///  Add the processes of the command's own mount namespace that hold the clone through a path,
///  such as an open file under it.
/// Why:
///  A process of the same mount namespace as the removal holds no copy of the mount,
///  so the all-namespace scan names it nowhere;
///  a report that printed only the other namespaces left a person with the wrong process to stop,
///  while an open file in the clone keeps its unmount refused just as a copy of the mount does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addOwnNamespacePathHolders(lines, scan, '/proc');
/// ```
pub(super) fn add_own_namespace_path_holders(
    lines: &mut Vec<String>,
    scan: &HolderScan,
    records_root: &Path,
) {
    // What: the scan's own namespace and mounts, or this process's own read of them when the scan lacked either.
    // Why:  a handler whose `/proc/self/ns/mnt` read was refused files a scan with no own namespace,
    //  and a holder that only has an open folder below the clone was then named by no line,
    //  leaving the person with only "a holder in another session".
    let own_namespace: Option<String> = match scan.own_namespace.clone() {
        Some(namespace) if !namespace.is_empty() => Some(namespace),
        _ => std::fs::read_link(records_root.join("self").join("ns").join("mnt"))
            .ok()
            .map(the_text_of_a_link_target),
    };
    let Some(namespace) = own_namespace else {
        return;
    };
    let mut mount_points: Vec<PathBuf> = Vec::new();
    for mount in &scan.own_mounts {
        mount_points.push(mount.mount_point.clone());
    }
    if mount_points.is_empty() {
        mount_points = the_own_mount_points_of(records_root, scan.source.as_str());
    }
    if mount_points.is_empty() {
        return;
    }
    let seen = the_path_holders_the_commands_namespace_has(&TheCommandsOwnNamespace {
        records_root,
        namespace: namespace.as_str(),
        mount_points: mount_points.as_slice(),
    });
    for holder in &seen.holders {
        let Ok(pid) = u32::try_from(holder.proved.pid) else {
            continue;
        };
        let words: String = the_process_words_for_a_process_number(pid, records_root);
        lines.push(format!(
            "{words} holds it in {} under {} in this command's own mount namespace",
            holder.said(),
            escape_path(&holder.mount_point)
        ));
    }
}

/// What:
///  Text of a link's target path.
/// Why:
///  The mount namespace is compared as text against the records' namespace names.
fn the_text_of_a_link_target(target: PathBuf) -> String {
    return target.to_string_lossy().into_owned();
}

/// What:
///  Whether one mount table field separates the optional fields from the filesystem fields.
/// Why:
///  `mountinfo` writes one `-` between the two groups.
fn the_separator_field(one: &&str) -> bool {
    return *one == "-";
}

/// What:
///  The mount points this process's own namespace lists for a dataset's exact source.
/// Why:
///  The path-holder pass compares every path a process holds with the clone's mount points,
///  and a scan file whose own mounts are empty still leaves the clone mounted in this namespace.
fn the_own_mount_points_of(
    records_root: &Path,
    source: &str,
) -> Vec<PathBuf> {
    let table: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
        records_root.join("self").join("mountinfo").as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::MOUNT_TABLE_LIMIT,
    ) {
        Ok(text) => text,
        Err(_) => return Vec::new(),
    };
    let mut mount_points: Vec<PathBuf> = Vec::new();
    for line in table.lines() {
        let fields: Vec<&str> = line.split(' ').collect();
        let Some(separator) = fields.iter().position(the_separator_field) else {
            continue;
        };
        if fields.len() <= separator + 3 || fields[separator + 1] != "zfs" {
            continue;
        }
        if fields[separator + 2] != source {
            continue;
        }
        if let Some(point) = fields.get(4) {
            mount_points.push(PathBuf::from(point.replace("\\040", " ")));
        }
    }
    return mount_points;
}
