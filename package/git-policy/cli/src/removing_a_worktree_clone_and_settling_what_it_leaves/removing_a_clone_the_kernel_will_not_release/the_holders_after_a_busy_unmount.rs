//! What:
//!  The scan the handler files after its unmount answers `EBUSY`:
//!  every holder the fresh all-namespace scan names,
//!  every process of another holder namespace that a path under its copy names,
//!  and every process of the handler's own mount namespace whose working directory,
//!  root,
//!  program,
//!  open file,
//!  mapping or thread working directory lies under the clone.
//! Why:
//!  The preflight before the first mount call looks only at other mount namespaces,
//!  because the handler's own namespace has no copy of the clone to look for:
//!  its processes hold the clone through a path,
//!  and the kernel refuses the unmount with `EBUSY` while one of them stands inside it.
//!  A busy unmount answers `cancelled` with the handler's rollback step,
//!  and the wrapper's rollback report reads this scan to name the process that held the clone.
//!  The wrapper runs under the `git` profile and cannot read a confined process's links,
//!  while root's `zed` profile was widened to read them,
//!  so the handler reads the process paths and writes their task paths into this scan.
//!  Only reads the `zed` profile allows are made here:
//!  the account record and the process record are left to the wrapper,
//!  which reads the program from the stat record it may open and the start time from the boot time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! preflight.afterBusyUnmount(slot);   // publishes a scan naming every own-namespace holder
//! ```
use super::the_holders_before_the_first_mount_call::ThePreflightTheUnmountTurnMakes;
use super::the_path_holders_the_commands_namespace_has::{
    WhatOneTaskShows,
    what_one_task_shows,
};
use super::the_reads_of_one_process_of_the_commands_namespace::{
    any_thread_stands_in,
    the_number_of_this_record,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::UnmountOutcome;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::{
    ThePreflightBeforeTheBind,
    TheSlotTheBindIsAbout,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFileRefusal;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::{
    HolderScan,
    MAXIMUM_DETAIL_LINES,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use super::the_processes_standing_in_other_copies::{
    the_mount_at,
    the_processes_standing_in_other_copies,
};
use std::path::{
    Path,
    PathBuf,
};

/// Module tag for diagnostics.
const TAG: &str = "theHoldersAfterABusyUnmount";

impl ThePreflightBeforeTheBind for ThePreflightTheUnmountTurnMakes<'_> {
    fn before_the_first_mount_call(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Option<UnmountOutcome> {
        return self.the_holders_before_the_first_mount_call(at);
    }

    fn after_a_busy_unmount(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) {
        let scan: HolderScan = match self.file_the_scan_for_the_request(at) {
            Ok(scan) => scan,
            Err(said) => {
                warn(
                    TAG,
                    format!("the holder scan after a busy unmount could not be filed: {said}")
                        .as_str(),
                );
                return;
            }
        };
        let named: HolderScan = scan_with_the_handlers_own_holders(&scan, self.proc_root.as_path());
        if named == scan {
            return;
        }
        if let Err(error) = self.scan_file.publish_the_scan_file(&named) {
            warn(
                TAG,
                format!(
                    "the holder scan naming the handler's own namespace could not be filed: {}",
                    the_scan_file_refusal_words(&error)
                )
                .as_str(),
            );
        }
    }
}

/// The words of a scan-file refusal that a warning line prints.
fn the_scan_file_refusal_words(refusal: &ScanFileRefusal) -> String {
    return format!("{refusal:?}");
}

/// What:
///  One fresh scan with every path holder of the handler's own mount namespace added,
///  and every process of another holder namespace that a path under that namespace's copy names.
///  A second entry of a namespace is such a process.
/// Why:
///  A path holder of the handler's namespace has no copy of the clone's mount table,
///  so the all-namespace scan leaves it out;
///  its task path and the mount it stands under are what the wrapper's report names,
///  together with the program and start time it reads for that task.
///  A process of another account in a namespace whose copy follows the host
///  keeps the unmount busy through an open folder that only root can read,
///  so the handler files it too (issue 7256).
///  The added entry has the shape the file already holds,
///  so an older reader lists it as one more holder line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = withPathHolders(scan, '/proc');
/// ```
fn scan_with_the_handlers_own_holders(
    scan: &HolderScan,
    records_root: &Path,
) -> HolderScan {
    let mut added: Vec<NamespaceHolder> =
        the_processes_standing_in_other_copies(scan, records_root);
    // What: the handler's own namespace and clone mount points, read from its own process records when the scan
    //  lacked either.
    // Why:  a scan whose `/proc/self/ns/mnt` read was refused named no own-namespace holder,
    //  so a process holding only an open folder below the clone stayed unnamed.
    let own_namespace: Option<String> = match scan.own_namespace.clone() {
        Some(namespace) if !namespace.is_empty() => Some(namespace),
        _ => std::fs::read_link(records_root.join("self").join("ns").join("mnt"))
            .ok()
            .map(the_text_of_a_link_target),
    };
    if let Some(namespace) = own_namespace.as_deref() {
        let mut mount_points: Vec<PathBuf> = Vec::with_capacity(scan.own_mounts.len());
        for mount in &scan.own_mounts {
            mount_points.push(mount.mount_point.clone());
        }
        if mount_points.is_empty() {
            mount_points = the_own_mount_points_of(records_root, scan.source.as_str());
        }
        if !mount_points.is_empty() {
            // What: the mounts the own-namespace pass names, from the scan or built from this process's table.
            // Why:  the pass takes each holder's mount from the list, and a scan with no own mounts has none.
            let mounts: Vec<crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount> =
                if scan.own_mounts.is_empty() {
                    mount_points
                        .iter()
                        .map(PathBuf::as_path)
                        .map(the_own_mount_of)
                        .collect()
                } else {
                    scan.own_mounts.clone()
                };
            added.extend(the_handlers_own_path_holders(
                namespace,
                records_root,
                mount_points.as_slice(),
                mounts.as_slice(),
            ));
        }
    }
    if added.is_empty() {
        return scan.clone();
    }
    let mut holders: Vec<NamespaceHolder> = scan.holders.clone();
    holders.extend(added);
    return HolderScan {
        holders,
        ..scan.clone()
    };
}

/// What:
///  Every process of the handler's own mount namespace that a path under the clone names.
/// Why:
///  The pass reads only what the `zed` profile allows for every process:
///  its thread namespace links,
///  its working directory and root links,
///  its program link,
///  its descriptors,
///  its mappings and its threads' working directories.
///  It reads no account,
///  process record or socket table,
///  because those paths are refused for another account's process under that profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = ownPathHolders(mntNamespace, '/proc', mountPoints, scan);
/// ```
fn the_handlers_own_path_holders(
    namespace: &str,
    records_root: &Path,
    mount_points: &[PathBuf],
    own_mounts: &[crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount],
) -> Vec<NamespaceHolder> {
    let Ok(listing) = std::fs::read_dir(records_root) else {
        return Vec::new();
    };
    let mut holders: Vec<NamespaceHolder> = Vec::new();
    for listed in listing {
        if holders.len() >= MAXIMUM_DETAIL_LINES {
            break;
        }
        let Ok(entry) = listed else {
            continue;
        };
        let process: PathBuf = entry.path();
        let Some(pid) = the_number_of_this_record(process.as_path()) else {
            continue;
        };
        match any_thread_stands_in(process.as_path(), namespace) {
            Ok(true) => {}
            Ok(false) | Err(_) => continue,
        }
        let WhatOneTaskShows::Holds {
            mount_point,
            ..
        } = what_one_task_shows(process.as_path(), mount_points, &[])
        else {
            continue;
        };
        let Some(mount) = the_mount_at(own_mounts, &mount_point) else {
            continue;
        };
        holders.push(NamespaceHolder {
            namespace: String::from(namespace),
            task: process.join("task").join(pid.to_string()),
            mounts: vec![mount.clone()],
        });
    }
    return holders;
}

/// What:
///  Text of a link's target path.
/// Why:
///  This process's own namespace is compared as text with the scan's names.
pub(crate) fn the_text_of_a_link_target(target: PathBuf) -> String {
    return target.to_string_lossy().into_owned();
}

/// What:
///  Whether one mount table field separates the optional fields from the filesystem fields.
/// Why:
///  `mountinfo` writes one `-` between the two groups.
pub(crate) fn the_separator_field(one: &&str) -> bool {
    return *one == "-";
}

/// What:
///  The mount points this process's own namespace lists for a dataset's exact source.
/// Why:
///  The path-holder pass compares every path a process holds with the clone's mount points,
///  and a scan file whose own mounts are empty still leaves the clone mounted in this namespace.
pub(crate) fn the_own_mount_points_of(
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

/// What:
///  A synthetic own mount for one clone mount point read from this process's table.
/// Why:
///  The holder pass takes each mount from a list,
///  and a scan with no own mounts has none.
fn the_own_mount_of(point: &Path) -> HeldMount {
    return HeldMount {
        mount_id: 0,
        root: PathBuf::from("/"),
        mount_point: point.to_path_buf(),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_holders_after_a_busy_unmount_tests.rs"]
mod tests;
