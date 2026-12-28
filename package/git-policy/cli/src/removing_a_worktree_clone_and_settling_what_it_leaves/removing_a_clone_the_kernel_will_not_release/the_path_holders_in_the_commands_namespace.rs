//! What:
//!  The pass that finds every path holder of the command's own mount namespace:
//!  this account's processes,
//!  the reads that show which of them holds the clone,
//!  and the rows the act weighs.
//! Why:
//!  A shell standing in a clone keeps that clone's unmount refused with `EBUSY`,
//!  and no read of this release names it:
//!  the removal's own scan looks for other mount namespaces,
//!  and a holder of the command's own namespace holds the clone through a path
//!  and never through a copy of a mount table
//!  (`removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_stop_sentences.rs` carries
//!  the sentence a person reads at that refusal,
//!  and the owner's answer of 2026-12-01 puts a read of those holders before the first unmount,
//!  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "When a two-force removal looks for the processes that stop the clone's own unmount:
//!  the owner's answer").
//!  The pass is this account's and nobody else's.
//!  Another account's process is one this command may not end.
//!  A process of this account in another mount namespace holds another copy of the folder at the same path,
//!  which this clone's own unmount is not refused by.
//!  Nothing here signals,
//!  stops or ends anything,
//!  and nothing here writes a file:
//!  every read is one the kernel answers,
//!  the tree it is answered from travels with the request so a control reads a
//!  fixture and never this machine's processes,
//!  and no process's `environ` is ever read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const seen = thePathHoldersTheCommandsNamespaceHas({ recordsRoot: '/proc', namespace: 'mnt:[…]', mountPoints: ['/srv/slot'] });
//! seen.holders[0].how; // 'working-directory'
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::{
    APathHolderTheCommandsNamespaceHas,
    TheCommandsOwnNamespace,
    ThePathHoldersTheCommandSees,
    WhatOneTaskShows,
    what_one_task_shows,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_reads_of_one_process_of_the_commands_namespace::{
    ASocketTheTableLists,
    STATUS_FILE,
    any_thread_stands_in,
    the_account_of,
    the_number_of_this_record,
    the_sockets_the_table_lists,
    this_accounts_user,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::{
    ROOT_MODE_INSTALL_PATH,
    ZEDLET_INSTALL_PATH,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::root_mode_names::ZEDLET_START_NAME;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Every path holder of this command's own mount namespace,
///  or the reads of them this account could not make.
/// Why:
///  The answer is one pass over this account's processes and nothing else:
///  a removal asks it before it unmounts anything,
///  so the answer must not depend on a plan,
///  a nonce or the command's own record,
///  which are what the weighing that needs the plan reads.
///  No bound is put on the number of processes or holders here:
///  the read of a holder namespace's processes carries the act's own bound
///  (`blocker_end.rs`,
///  `MOST_BLOCKERS_ONE_ACT_HOLDS`),
///  and a path holder is one process of a namespace this command already lives
///  in rather than the contents of a namespace another session left behind,
///  so the size of this pass is a measurement this round does not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = thePathHoldersTheCommandsNamespaceHas({ recordsRoot: '/proc', namespace: 'mnt:[…]', mountPoints: ['/srv/slot'] });
/// ```
pub fn the_path_holders_the_commands_namespace_has(
    request: &TheCommandsOwnNamespace<'_>
) -> ThePathHoldersTheCommandSees {
    let mut holders: Vec<APathHolderTheCommandsNamespaceHas> = Vec::new();
    let mut blind: Vec<String> = Vec::new();
    // What: the table of unix sockets, read once for the whole pass.
    // Why:  every socket's address is in one table and a pass may name thousands of descriptors,
    //       so the table is read once and each descriptor's inode is looked up in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sockets = theSocketsTheTableLists(root);
    // ```
    let sockets: Vec<ASocketTheTableLists> = match the_sockets_the_table_lists(request.records_root)
    {
        Ok(listed) => listed,
        Err(refusal) => {
            blind.push(refusal);
            Vec::new()
        }
    };
    let listing = match std::fs::read_dir(request.records_root) {
        Ok(listed) => listed,
        Err(refusal) => {
            blind.push(format!(
                "the process table {} could not be listed: {refusal}",
                request.records_root.display()
            ));
            return ThePathHoldersTheCommandSees {
                holders,
                blind,
            };
        }
    };
    let ours: u32 = this_accounts_user();
    for listed in listing {
        let Ok(entry) = listed else {
            continue;
        };
        let process: PathBuf = entry.path();
        let Some(pid) = the_number_of_this_record(process.as_path()) else {
            continue;
        };
        // What: the account this process runs as, or nothing when the kernel refuses that read.
        // Why:  another account's process is never this pass's to end, and its status file is the one read that
        //       answers its account even where every other read is refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const account = theAccountOf(process); if (account === undefined) { blind.push(...); continue; } if (account !== ours) continue;
        // ```
        let account: Option<u32> = the_account_of(process.as_path());
        let Some(their_account) = account else {
            blind.push(format!(
                "the account of {} could not be read: {STATUS_FILE}",
                process.display()
            ));
            continue;
        };
        if their_account != ours {
            continue;
        }
        // What: whether any thread of this process stands in the command's own mount namespace.
        // Why:  the folder at the clone's path in another mount namespace is another copy of it, and this
        //       command's unmount is not refused by a process standing in that copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!anyThreadStandsIn(process, namespace)) continue;
        // ```
        match any_thread_stands_in(process.as_path(), request.namespace) {
            Ok(true) => {}
            Ok(false) => continue,
            Err(refusal) => {
                blind.push(format!(
                    "the mount namespace of {} could not be read: {refusal}",
                    process.display()
                ));
                continue;
            }
        }
        if is_our_root_half(process.as_path()) {
            continue;
        }
        let record: ProcessRecord = match read_process_record(request.records_root, pid) {
            ReadOutcome::Found(record) if !record.has_exited() => record,
            ReadOutcome::Found(_exited) => continue,
            ReadOutcome::Gone => continue,
            ReadOutcome::Blind {
                errno,
                word,
            } => {
                blind.push(format!(
                    "the record of {} could not be read ({}: errno {errno})",
                    process.display(),
                    word.word()
                ));
                continue;
            }
        };
        // What: what this process's own reads say about the clone.
        // Why:  a process that holds it is a row, a process that ended is churn, and a read that could not
        //       be made is a blind spot that travels beside the rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shows = whatOneTaskShows(process, mountPoints, sockets);
        // ```
        match what_one_task_shows(process.as_path(), request.mount_points, sockets.as_slice()) {
            WhatOneTaskShows::Gone => continue,
            WhatOneTaskShows::HoldsNothing {
                blind: refused,
            } => {
                for one in refused {
                    if !blind.contains(&one) {
                        blind.push(one);
                    }
                }
            }
            WhatOneTaskShows::Holds {
                how,
                mount_point,
            } => {
                holders.push(APathHolderTheCommandsNamespaceHas {
                    proved: AHolderProvedEndable {
                        kind: HolderKind::SessionTask,
                        pid: record.pid,
                        started: record.started,
                    },
                    command: String::from(record.command.text()),
                    session: record.session,
                    mount_point,
                    how,
                });
            }
        }
    }
    return ThePathHoldersTheCommandSees {
        holders,
        blind,
    };
}

/// Whether one process is our own root half started by the pool's event:
/// its command word is the zedlet's
/// whole name and its executable is our own or the root half installed from the same release.
///
/// @param process - the process's folder in the records tree
///
/// @returns whether this process is our own root half
/// Whether one byte ends a command-line word.
fn a_zero_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// Whether one byte separates folders of a path.
fn a_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// Whether one process is our own root half started by the pool's event:
/// its command word is the zedlet's
/// whole name and its executable is our own or the root half installed from the same release.
fn is_our_root_half(process: &Path) -> bool {
    let Ok(bytes) = read_plain_file(process.join("cmdline").as_path(), SMALL_FILE_LIMIT) else {
        return false;
    };
    let first: &[u8] = bytes.split(a_zero_byte).next().unwrap_or(&[]);
    let name: &[u8] = first.rsplit(a_slash).next().unwrap_or(first);
    if name != ZEDLET_START_NAME.as_bytes() {
        return false;
    }
    let Ok(exe) = std::fs::read_link(process.join("exe").as_path()) else {
        return false;
    };
    let Ok(exe_real) = std::fs::canonicalize(exe) else {
        return false;
    };
    if let Ok(word) = std::str::from_utf8(first)
        && word.contains('/')
        && let Ok(word_real) = std::fs::canonicalize(word)
        && word_real == exe_real
    {
        return true;
    }
    for installed in [ROOT_MODE_INSTALL_PATH, ZEDLET_INSTALL_PATH] {
        if let Ok(installed_real) = std::fs::canonicalize(installed)
            && installed_real == exe_real
        {
            return true;
        }
    }
    return false;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_path_holders_in_the_commands_namespace_tests.rs"]
mod tests;
