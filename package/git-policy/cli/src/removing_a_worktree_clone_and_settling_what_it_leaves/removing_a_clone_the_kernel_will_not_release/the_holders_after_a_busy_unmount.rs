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
use super::the_holders_a_refusal_names::the_processes_by_namespace;
use std::collections::HashMap;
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
    let mut added: Vec<NamespaceHolder> = the_processes_standing_in_other_copies(scan, records_root);
    if let Some(namespace) = scan.own_namespace.as_deref()
        && !scan.own_mounts.is_empty()
    {
        let mut mount_points: Vec<PathBuf> = Vec::with_capacity(scan.own_mounts.len());
        for mount in &scan.own_mounts {
            mount_points.push(mount.mount_point.clone());
        }
        added.extend(the_handlers_own_path_holders(
            namespace,
            records_root,
            mount_points.as_slice(),
            scan,
        ));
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
///  The scan a refusal before the first mount call files:
///  the holders the removal stops for,
///  each process that stands in another namespace's copy of the clone as a further entry of that namespace,
///  and the scan's own entry of a namespace such a process is in,
///  though the removal does not stop for it.
///  Nothing is added where the removal stops for nobody.
/// Why:
///  The task a namespace's table was read through is often not the process that uses the clone,
///  and root reads what the removal's own command may not,
///  so the refusal can name that process (issue 7256).
///  A scan that stops nobody must stay empty:
///  the wrapper refuses a delete on any holder filed under its request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filed = theScanWithUsersBesideTheirNamespaces(scan, stopped, '/proc');
/// ```
pub(super) fn the_scan_with_users_beside_their_namespaces(
    scan: &HolderScan,
    stopped: &HolderScan,
    records_root: &Path,
) -> HolderScan {
    if stopped.holders.is_empty() {
        return stopped.clone();
    }
    let users: Vec<NamespaceHolder> = the_processes_standing_in_other_copies(scan, records_root);
    let mut holders: Vec<NamespaceHolder> = Vec::new();
    for holder in &scan.holders {
        // What: whether this namespace is one the removal stops for or one a user was seen in.
        // Why:  a user's entry names it only beside the scan's own entry of the namespace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = [...stopped.holders, ...users].some((other) => other.namespace === holder.namespace);
        // ```
        let mut listed: bool = false;
        for other in stopped.holders.iter().chain(users.iter()) {
            if other.namespace() == holder.namespace() {
                listed = true;
                break;
            }
        }
        if listed {
            holders.push(holder.clone());
        }
    }
    holders.extend(users);
    return HolderScan {
        holders,
        ..stopped.clone()
    };
}

/// What:
///  Every process of another holder namespace whose working folder,
///  root,
///  program,
///  open file or mapping lies under that namespace's copy of the clone.
/// Why:
///  The handler runs as root and reads what a removal's own command may not.
///  No program's name or kind decides it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = scan.holders.flatMap((holder) => usersAmong(processesOf(holder.namespace), holder.mounts));
/// ```
fn the_processes_standing_in_other_copies(
    scan: &HolderScan,
    records_root: &Path,
) -> Vec<NamespaceHolder> {
    let listed: HashMap<String, Vec<PathBuf>> = the_processes_by_namespace(records_root);
    let mut users: Vec<NamespaceHolder> = Vec::new();
    for holder in &scan.holders {
        if scan.own_namespace.as_deref() == Some(holder.namespace()) {
            continue;
        }
        let mut mount_points: Vec<PathBuf> = Vec::with_capacity(holder.mounts.len());
        for mount in &holder.mounts {
            mount_points.push(mount.mount_point.clone());
        }
        let Some(processes) = listed.get(holder.namespace()) else {
            continue;
        };
        for process in processes {
            if users.len() >= MAXIMUM_DETAIL_LINES {
                return users;
            }
            let Some(pid) = the_number_of_this_record(process.as_path()) else {
                continue;
            };
            let WhatOneTaskShows::Holds {
                mount_point,
                ..
            } = what_one_task_shows(process.as_path(), mount_points.as_slice(), &[])
            else {
                continue;
            };
            let Some(mount) = the_mount_at(holder.mounts.as_slice(), &mount_point) else {
                continue;
            };
            users.push(NamespaceHolder {
                namespace: String::from(holder.namespace()),
                task: process.join("task").join(pid.to_string()),
                mounts: vec![mount],
            });
        }
    }
    return users;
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
    scan: &HolderScan,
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
        let Some(mount) = the_mount_at(scan.own_mounts.as_slice(), &mount_point) else {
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

/// One mount of the clone in the handler's own namespace at the path a holder stands under.
fn the_mount_at(
    mounts: &[HeldMount],
    point: &Path,
) -> Option<HeldMount> {
    for mount in mounts {
        if mount.mount_point == point {
            return Some(mount.clone());
        }
    }
    return None;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_holders_after_a_busy_unmount_tests.rs"]
mod tests;
