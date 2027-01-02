//! What:
//!  Which holders of one root scan a refusal names,
//!  and how many it only counts.
//! Why:
//!  A holder whose copy of the mount goes when the host unmounts holds nothing,
//!  so naming it sends a person after the wrong process:
//!  a removal listed over eighty of them,
//!  and the same removal went through while all of them stood (issue 7256).
//!  Only evidence that a process uses the clone,
//!  or a copy not proved to follow,
//!  puts a namespace in the list;
//!  no program's name or kind decides it
//!  (`doc/decision/owner-answers-of-2026-12-23-on-the-full-home-drive.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { named, followersNotNamed } = theHoldersARefusalNames(scan, '/proc');
//! ```
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    parse_mount_table,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_live_process_table::TheLiveProcessTable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    MOUNT_NAMESPACE_LINK,
    NAMESPACES_FOLDER,
    TaskHolds,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_reads_of_one_process_of_the_commands_namespace::the_number_of_this_record;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::namespace_table_reads::{
    MOUNT_TABLE_FILE,
    MOUNT_TABLE_LIMIT,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::zfs_source_mounts::{
    a_copy_follows_the_host_unmount,
    is_of_source,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
use std::collections::{
    HashMap,
    HashSet,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One scan with only the holders a refusal lists,
///  beside the number of namespaces it left out.
/// Why:
///  The list is printed by the code that already prints a scan,
///  so the answer stays a scan,
///  and the number is all that is said of the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersARefusalNames = { named: HolderScan; followersNotNamed: number };
/// ```
pub(crate) struct TheHoldersARefusalNames {
    /// The scan with the holders to list.
    pub(crate) named: HolderScan,
    /// Namespaces whose copy follows the host's unmount and that nothing read shows using the clone.
    pub(crate) followers_not_named: usize,
    /// How many of those have a process this command could not read.
    pub(crate) followers_unread: usize,
}

/// What:
///  Split one scan's holders into those a refusal names and those it counts.
///  A namespace is counted when it is not the scan's own,
///  every copy it holds is read to follow the host's unmount,
///  and no task read in it uses the clone.
///  The scan's own namespace is named always,
///  because its mount is the one being unmounted and a holder filed under it holds through a path.
/// Why:
///  A table this account may not read proves nothing about the copy,
///  so that namespace stays named.
///  A follower one of whose tasks stands in the clone makes the unmount answer busy,
///  so it stays named too.
///  `records_root` is the process folder the other tasks of each namespace are listed from,
///  once for every namespace of the scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHoldersARefusalNames(scan: HolderScan, procRoot: string): TheHoldersARefusalNames
/// ```
pub(crate) fn the_holders_a_refusal_names(
    scan: &HolderScan,
    records_root: &Path,
) -> TheHoldersARefusalNames {
    if scan.holders.is_empty() {
        return TheHoldersARefusalNames {
            named: scan.clone(),
            followers_not_named: 0,
            followers_unread: 0,
        };
    }
    let namespaces: TheLiveProcessTable<'_> = TheLiveProcessTable {
        records_root,
    };
    let mut named: Vec<NamespaceHolder> = Vec::new();
    let mut followers_not_named: usize = 0;
    let listed: HashMap<String, Vec<PathBuf>> = the_processes_by_namespace(records_root);
    let filed: HashSet<&str> = the_namespaces_filed_twice(scan);
    let mut met: HashSet<&str> = HashSet::new();
    let mut followers_unread: usize = 0;
    for holder in &scan.holders {
        // What: `as_deref` reads the optional owned text as optional borrowed text, so both sides of `==` match.
        // Why:  the reader's own namespace is never counted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const own = scan.ownNamespace === holder.namespace;
        // ```
        let own: bool = scan.own_namespace.as_deref() == Some(holder.namespace());
        if own {
            named.push(holder.clone());
            continue;
        }
        // The first entry of such a namespace is the scan's row and is left out:
        // the handler's entries after it name the processes that use the clone.
        if filed.contains(holder.namespace()) {
            if !met.insert(holder.namespace()) {
                named.push(holder.clone());
            }
            continue;
        }
        // The task the scan read through comes first, then every process listed in the namespace now.
        // A listing that fails leaves the scan's own task.
        let mut tasks: Vec<PathBuf> = vec![holder.task.clone()];
        if let Some(processes) = listed.get(holder.namespace()) {
            tasks.extend_from_slice(processes.as_slice());
        }
        if !every_copy_of_the_holder_follows(holder, scan.source.as_str(), tasks.as_slice()) {
            named.push(holder.clone());
            continue;
        }
        match what_the_tasks_show(holder, tasks.as_slice(), &namespaces) {
            WhatTheTasksShow::AUse => named.push(holder.clone()),
            WhatTheTasksShow::NoUse => followers_not_named += 1,
            WhatTheTasksShow::NoUseAmongThoseRead => {
                followers_not_named += 1;
                followers_unread += 1;
            }
        }
    }
    return TheHoldersARefusalNames {
        named: HolderScan {
            holders: named,
            // What: `..scan.clone()` fills every other field from a copy of the scan.
            // Why:  only the holder list differs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { ...scan, holders: named };
            // ```
            ..scan.clone()
        },
        followers_not_named,
        followers_unread,
    };
}

/// What:
///  The namespaces the scan holds more than one entry for.
///  The scan itself files one entry for each namespace,
///  so a second one is a process root's handler saw standing in the clone.
/// Why:
///  That is evidence this command may not be able to read for itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filed = namespacesFiledTwice(scan);
/// ```
fn the_namespaces_filed_twice(scan: &HolderScan) -> HashSet<&str> {
    let mut once: HashSet<&str> = HashSet::new();
    let mut twice: HashSet<&str> = HashSet::new();
    for holder in &scan.holders {
        if !once.insert(holder.namespace()) {
            twice.insert(holder.namespace());
        }
    }
    return twice;
}

/// What the reads of one namespace's tasks show about the clone.
enum WhatTheTasksShow {
    /// A task uses the clone.
    AUse,
    /// Every task was read and none uses it.
    NoUse,
    /// No task read uses it,
    /// and at least one could not be read.
    NoUseAmongThoseRead,
}

/// What:
///  Every listed process under the name of its mount namespace,
///  read in one pass over the process folder.
///  `HashMap` is Rust's `Map`.
/// Why:
///  A scan can name scores of namespaces,
///  and one listing for each would read the whole process folder that many times.
///  A process whose link cannot be read is left out,
///  and its namespace keeps the task the scan read through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProcessesByNamespace(procRoot: string): Map<string, string[]>
/// ```
pub(super) fn the_processes_by_namespace(records_root: &Path) -> HashMap<String, Vec<PathBuf>> {
    let mut listed: HashMap<String, Vec<PathBuf>> = HashMap::new();
    let Ok(entries) = std::fs::read_dir(records_root) else {
        return listed;
    };
    for entry in entries {
        let Ok(found) = entry else {
            continue;
        };
        let process: PathBuf = found.path();
        if the_number_of_this_record(process.as_path()).is_none() {
            continue;
        }
        let link: PathBuf = process.join(NAMESPACES_FOLDER).join(MOUNT_NAMESPACE_LINK);
        let Ok(namespace) = std::fs::read_link(link.as_path()) else {
            continue;
        };
        listed
            .entry(namespace.to_string_lossy().into_owned())
            .or_default()
            .push(process);
    }
    return listed;
}

/// What:
///  Whether the first mount table one of the namespace's tasks still shows says that every copy follows.
/// Why:
///  The tasks of one namespace share its table,
///  and the task the scan read through can have ended since.
///  No readable table,
///  a copy the table no longer lists,
///  or a mount number that now belongs to another filesystem,
///  is no proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const follows = holder.mounts.every((mount) => rowOf(table, mount.mountId, source)?.follows);
/// ```
fn every_copy_of_the_holder_follows(
    holder: &NamespaceHolder,
    source: &str,
    tasks: &[PathBuf],
) -> bool {
    for task in tasks {
        let Ok(text) = read_plain_file(task.join(MOUNT_TABLE_FILE).as_path(), MOUNT_TABLE_LIMIT)
        else {
            continue;
        };
        let table: Vec<MountFacts> = parse_mount_table(text.as_slice());
        for mount in &holder.mounts {
            let mut follows: bool = false;
            for row in &table {
                if row.mount_id == mount.mount_id && is_of_source(row, source) {
                    follows = a_copy_follows_the_host_unmount(row);
                    break;
                }
            }
            if !follows {
                return false;
            }
        }
        return !holder.mounts.is_empty();
    }
    return false;
}

/// What:
///  What the namespace's tasks show:
///  a working folder,
///  root,
///  open file or mapped file under a mount point of the holder is a use.
/// Why:
///  Every task is asked,
///  with no bound on their number,
///  because a user left unasked would be counted among copies nothing uses.
///  A task this account may not read is said apart from one that uses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = whatTheTasksShow(holder, tasks, procTable);
/// ```
fn what_the_tasks_show(
    holder: &NamespaceHolder,
    tasks: &[PathBuf],
    namespaces: &TheLiveProcessTable<'_>,
) -> WhatTheTasksShow {
    let mut points: Vec<PathBuf> = Vec::new();
    for mount in &holder.mounts {
        points.push(mount.mount_point.clone());
    }
    let mut shown: WhatTheTasksShow = WhatTheTasksShow::NoUse;
    for task in tasks {
        match namespaces.why_this_task_holds(task.as_path(), points.as_slice()) {
            TaskHolds::Holds(_) => return WhatTheTasksShow::AUse,
            TaskHolds::Unreadable(_) => shown = WhatTheTasksShow::NoUseAmongThoseRead,
            TaskHolds::DoesNotHold | TaskHolds::Gone => {}
        }
    }
    return shown;
}
