//! What:
//!  The processes root sees standing in another mount namespace's copy of the clone,
//!  and the scan a refusal files with them beside their namespaces.
//! Why:
//!  The task a namespace's table was read through is often not the process that uses the clone,
//!  and the removal's own command may not be able to read that process at all (issue 7256).
//!  Both the refusal before the first mount call and the report after a busy unmount file them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fileTheScanOfARefusal(scanFile, scan, stopped, '/proc');
//! ```
use super::holder_scan_file::ScanFile;
use super::the_holders_a_refusal_names::the_processes_by_namespace;
use super::the_path_holders_the_commands_namespace_has::{
    WhatOneTaskShows,
    what_one_task_shows,
};
use super::the_reads_of_one_process_of_the_commands_namespace::the_number_of_this_record;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::{
    HolderScan,
    MAXIMUM_DETAIL_LINES,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use std::collections::HashMap;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  File the scan of a refusal before the first mount call,
///  where it differs from the scan already filed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileTheScanOfARefusal(scanFile, scan, stopped, procRoot): void // throws
/// ```
pub(super) fn file_the_scan_of_a_refusal(
    scan_file: &ScanFile,
    scan: &HolderScan,
    stopped: &HolderScan,
    records_root: &Path,
) -> Result<(), String> {
    let filed: HolderScan =
        the_scan_with_users_beside_their_namespaces(scan, stopped, records_root);
    if filed != *scan
        && let Err(error) = scan_file.publish_the_scan_file(&filed)
    {
        return Err(format!(
            "the holder scan's own text could not be published beside the receipt: {error:?}"
        ));
    }
    return Ok(());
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
fn the_scan_with_users_beside_their_namespaces(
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
pub(super) fn the_processes_standing_in_other_copies(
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

/// The mount of the clone,
/// among one namespace's,
/// at the path a holder stands under.
pub(super) fn the_mount_at(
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
