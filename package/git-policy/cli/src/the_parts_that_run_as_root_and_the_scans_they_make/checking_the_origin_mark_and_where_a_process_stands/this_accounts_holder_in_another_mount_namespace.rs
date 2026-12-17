//! What:
//!  Whether a process of this account holds a mount of one exact ZFS source
//!  in a mount namespace other than this command's,
//!  read from each task's own `/proc/<pid>/task/<tid>/mountinfo`.
//! Why:
//!  The root handler's holder scan reads every account,
//!  but its answer arrives only after the handler runs that scan and files a receipt,
//!  which an add settling a refused clone can wait half a minute or more for.
//!  A holder of this account stands in its own mount table,
//!  the file the removal's process walk already reads for this account,
//!  so the add reads it before it asks the handler for an unmount.
//!  What it cannot see is a process of another account:
//!  the ownership check skips that process's entry,
//!  and such a holder remains for the handler's own root scan to find.
//!  A mount table this account cannot read,
//!  a task that ended while it was read,
//!  and a source spelled only as a prefix of this one are not holders here.
//!  A namespace whose clone mounts all follow the host's unmount
//!  (`shared:` or `master:`) is no holder either:
//!  an unmount at the slot under a shared parent takes those copies with it,
//!  and the add goes on to ask for that unmount.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = aHolderInThisAccountsOtherMountNamespace('/proc', 'pool/clones/one');
//! ```
use super::worktree_process_mount_namespace::{
    shares_a_mount,
    the_table_the_kernel_wrote,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::zfs_source_mounts::{
    a_copy_follows_the_host_unmount,
    mounts_of_source,
};
use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

/// What:
///  Whether another mount namespace of this account holds the exact ZFS source.
/// Why:
///  A mount is held in another namespace only when a task of this account
///  stands in a table that shares no mount number with this command's table
///  and that table holds a mount of this exact ZFS source
///  that does not follow the host's unmount.
///  A table that cannot be read proves nothing and is skipped,
///  so only a holder the kernel shows stops the question early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const task of tasksOfThisAccount(procRoot)) {
///   const theirs = table(task + '/mountinfo');
///   const held = theirs ? mountsOfSource(theirs, source) : [];
///   if (theirs && !sharesMount(theirs, ours) && held.some((facts) => !copyFollowsHostUnmount(facts))) return true;
/// }
/// return false;
/// ```
#[cfg(unix)]
pub(crate) fn a_holder_in_this_accounts_other_mount_namespace(
    proc_root: &Path,
    source: &str,
) -> bool {
    let Some(our_table) =
        the_table_the_kernel_wrote(proc_root.join("self").join("mountinfo").as_path())
    else {
        return false;
    };
    let Ok(our_entry) = std::fs::metadata(proc_root.join("self").as_path()) else {
        return false;
    };
    let our_uid: u32 = our_entry.uid();
    let Ok(processes) = std::fs::read_dir(proc_root) else {
        return false;
    };
    for process in processes.flatten() {
        if !is_numbered(process.file_name().as_os_str()) {
            continue;
        }
        let Ok(their_owner) = std::fs::metadata(process.path().as_path()) else {
            continue;
        };
        if their_owner.uid() != our_uid {
            continue;
        }
        let Ok(threads) = std::fs::read_dir(process.path().join("task").as_path()) else {
            continue;
        };
        for thread in threads.flatten() {
            if !is_numbered(thread.file_name().as_os_str()) {
                continue;
            }
            let Some(their_table) =
                the_table_the_kernel_wrote(thread.path().join("mountinfo").as_path())
            else {
                continue;
            };
            if shares_a_mount(&their_table, &our_table) {
                continue;
            }
            let held = mounts_of_source(their_table.mounts.as_slice(), source);
            if held
                .iter()
                .any(|facts| return !a_copy_follows_the_host_unmount(facts))
            {
                return true;
            }
        }
    }
    return false;
}

/// On a platform without Unix users no mount table of an account is read here.
#[cfg(not(unix))]
pub(crate) fn a_holder_in_this_accounts_other_mount_namespace(
    _proc_root: &Path,
    _source: &str,
) -> bool {
    return false;
}

/// Whether text is a process or thread number.
#[cfg(unix)]
fn is_a_number(text: &str) -> bool {
    return text.parse::<u32>().is_ok();
}

/// Whether an entry's name is a process or thread number.
#[cfg(unix)]
fn is_numbered(name: &OsStr) -> bool {
    return name.to_str().is_some_and(is_a_number);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "this_accounts_holder_in_another_mount_namespace_tests.rs"]
mod tests;
