//! What:
//!  The own service a removal calls its own in a worktree,
//!  the processes of its units and recorded service processes,
//!  and which of its queued jobs is at work in the worktree.
//! Why:
//!  A removal must tell the wrapper's own commit service's work from a foreign program
//!  without ever matching a program's name,
//!  and the queue says whether that work is a relink or a copy of the Cargo build folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const own = ownServiceOf(commonDir, admin);
//! const whose = whoseProcessItIs(pid, procRoot, own);
//! const work = ownServiceWorkInAWorktree(commonDir, target);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claim_expiry_and_temporary_names::TEMPORARY_SUFFIX;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::the_unit_of_the_accounts_manager;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::MOST_ANCESTORS_ASKED_FOR;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::THE_LINE_LIMIT;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    open_plain_file,
    read_plain_text_at,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::identity_of_process;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::{
    TheBootANoteNames,
    path as pid_note_path,
    read as read_pid_note,
    the_boot_a_note_names,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory_of_this_session;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    PENDING,
    RECOVERING,
    entries_oldest_first,
    state_directory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    SOCKET_DIRECTORY,
    earlier_service_unit_instance,
    service_unit_instance,
};
use std::collections::HashSet;
use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// Which of the wrapper's own service's jobs is at work in the worktree.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OwnServiceWork {
    /// Relinking the worktree's copied package state.
    Relink,
    /// Copying the worktree's Cargo build folder.
    CargoBuildFolderCopy,
    /// Both a relink and a Cargo build folder copy are claimed for this worktree.
    RelinkAndCargoBuildFolderCopy,
    /// The service's work in the worktree is not one the queue names.
    Unknown,
}

impl OwnServiceWork {
    /// The words naming the work in a wait notice.
    pub(crate) fn words(self) -> &'static str {
        return match self {
            OwnServiceWork::Relink => "relinking the worktree's package state",
            OwnServiceWork::CargoBuildFolderCopy => "copying the worktree's Cargo build folder",
            OwnServiceWork::RelinkAndCargoBuildFolderCopy => {
                "relinking the worktree's package state and copying its Cargo build folder"
            }
            OwnServiceWork::Unknown => "still working in this worktree",
        };
    }
}

/// The service instances and units one worktree removal calls its own.
pub(crate) struct OwnService {
    /// The unit names of this account's manager for the repository's service and the worktree's own.
    units: Vec<String>,
    /// The service process numbers their notes record when they run without a unit.
    service_pids: Vec<u32>,
}

/// The units and recorded service processes of this repository and this worktree.
pub(crate) fn own_service_of(
    common_dir: &Path,
    admin: &Path,
) -> OwnService {
    let mut instances: Vec<String> = Vec::new();
    for git_dir in [common_dir, admin] {
        let instance: String = instance_of(git_dir);
        if !instances.contains(&instance) {
            instances.push(instance);
        }
    }
    let mut units: Vec<String> = Vec::new();
    for instance in &instances {
        for unit in [
            service_unit_instance(instance.as_str()),
            earlier_service_unit_instance(instance.as_str()),
        ] {
            if !units.contains(&unit) {
                units.push(unit);
            }
        }
    }
    let mut service_pids: Vec<u32> = Vec::new();
    if let Some(runtime_dir) = runtime_directory_of_this_session() {
        let socket_directory: PathBuf = runtime_dir.join(SOCKET_DIRECTORY);
        for instance in &instances {
            let note_path: PathBuf = pid_note_path(socket_directory.as_path(), instance.as_str());
            let Some(note) = read_pid_note(note_path.as_path()) else {
                continue;
            };
            if !matches!(
                the_boot_a_note_names(note.identity.as_str()),
                TheBootANoteNames::Here
            ) {
                continue;
            }
            if identity_of_process(i64::from(note.pid)) != Some(note.identity) {
                continue;
            }
            let Ok(pid) = u32::try_from(note.pid) else {
                continue;
            };
            if !service_pids.contains(&pid) {
                service_pids.push(pid);
            }
        }
    }
    return OwnService {
        units,
        service_pids,
    };
}

/// Whose process one number of the process table is.
/// Why:
///  A process that ended after the folder's processes were listed is nobody's any more.
///  Counted as a foreign program,
///  it refused a removal in the name of a program that was gone
///  (push check run 52987576533 of 2026-12-31).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhoseProcess = 'the-own-service' | 'a-foreign-program' | 'ended-meanwhile';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WhoseProcess {
    /// It runs in one of the service's units or below a service process its note records.
    TheOwnService,
    /// It runs,
    /// and nothing ties it to the own service.
    AForeignProgram,
    /// It or a process above it ended while the question was asked,
    /// so only a new look at the folder can tell.
    EndedMeanwhile,
}

/// Say whose process `pid` is,
/// by its unit and then by the processes above it.
pub(crate) fn whose_process_it_is(
    pid: u32,
    proc_root: &Path,
    service: &OwnService,
) -> WhoseProcess {
    let cgroup_path: PathBuf = proc_root.join(pid.to_string()).join("cgroup");
    if let Ok(line) = read_plain_text_at(cgroup_path.as_path(), THE_LINE_LIMIT)
        && let Ok(unit) =
            the_unit_of_the_accounts_manager(line.as_str(), rustix::process::geteuid().as_raw())
        && service.units.contains(&unit)
    {
        return WhoseProcess::TheOwnService;
    }
    let mut current: u32 = pid;
    let mut steps: usize = 0;
    while current > 1 && steps < MOST_ANCESTORS_ASKED_FOR {
        if service.service_pids.contains(&current) {
            return WhoseProcess::TheOwnService;
        }
        let Ok(number) = i32::try_from(current) else {
            return WhoseProcess::AForeignProgram;
        };
        let parent: i32 = match read_process_record(proc_root, number) {
            ReadOutcome::Found(record) => record.parent,
            ReadOutcome::Gone => return WhoseProcess::EndedMeanwhile,
            // A process this account may not read is running, and nothing shows that it is ours.
            ReadOutcome::Blind {
                ..
            } => return WhoseProcess::AForeignProgram,
        };
        let Ok(parent_number) = u32::try_from(parent) else {
            return WhoseProcess::AForeignProgram;
        };
        if parent_number == current {
            return WhoseProcess::AForeignProgram;
        }
        current = parent_number;
        steps += 1;
    }
    return WhoseProcess::AForeignProgram;
}

/// Which work of the own service the queue claims for this worktree.
pub(crate) fn own_service_work_in_a_worktree(
    common_dir: &Path,
    target: &Path,
) -> OwnServiceWork {
    let work_dir: PathBuf = work_directory(common_dir);
    let mut relink: bool = false;
    let mut copy: bool = false;
    for state in [CLAIMED, RECOVERING] {
        for (name, _modified) in entries_oldest_first(work_dir.as_path(), state) {
            let path: PathBuf = state_directory(work_dir.as_path(), state).join(name.as_str());
            let Ok(text) = read_plain_text_at(path.as_path(), SMALL_FILE_LIMIT) else {
                continue;
            };
            let Ok(item) = WorkItem::decode(text.as_str()) else {
                continue;
            };
            if !same_worktree_path(item.repository.as_path(), target) {
                continue;
            }
            match item.kind {
                WorkKind::Relink => relink = true,
                WorkKind::Prewarm => copy = true,
                _other => {}
            }
        }
    }
    return match (relink, copy) {
        (true, true) => OwnServiceWork::RelinkAndCargoBuildFolderCopy,
        (true, false) => OwnServiceWork::Relink,
        (false, true) => OwnServiceWork::CargoBuildFolderCopy,
        (false, false) => OwnServiceWork::Unknown,
    };
}

/// What:
///  The exclusive holds a removal keeps on the queue records of a worktree's Cargo build-folder copies,
///  so the filling sees the removal waiting and starts no further package folder.
/// Why:
///  The hold is a kernel `flock` on the claimed record that the filling already checks,
///  so it disappears with the removal's process and leaves no file behind,
///  and the filling can go on where it paused once the removal is refused or dies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pause = CopyPause.holdPrewarmRecords(commonDir, target); // holds the locks until dropped
/// ```
pub(crate) struct CopyPause {
    /// The records this removal holds exclusively until the removal ends.
    _held: Vec<File>,
}

impl CopyPause {
    /// What:
    ///  Hold exclusively every queued or claimed Cargo build-folder copy record of `target`.
    /// Why:
    ///  A record waiting in `pending` is held before the service claims it,
    ///  so the rename a claim makes keeps the hold on the same inode,
    ///  and the filling sees the removal waiting before it starts its first folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// CopyPause.holdPrewarmRecords(commonDir, target)
    /// ```
    pub(crate) fn hold_prewarm_records(
        common_dir: &Path,
        target: &Path,
    ) -> CopyPause {
        let work_dir: PathBuf = work_directory(common_dir);
        let mut held: Vec<File> = Vec::new();
        let mut seen: HashSet<(u64, u64)> = HashSet::new();
        for state in [PENDING, CLAIMED, RECOVERING] {
            for (name, _modified) in entries_oldest_first(work_dir.as_path(), state) {
                if name.ends_with(TEMPORARY_SUFFIX) {
                    continue;
                }
                let path: PathBuf = state_directory(work_dir.as_path(), state).join(name.as_str());
                let Ok(text) = read_plain_text_at(path.as_path(), SMALL_FILE_LIMIT) else {
                    continue;
                };
                let Ok(item) = WorkItem::decode(text.as_str()) else {
                    continue;
                };
                if item.kind != WorkKind::Prewarm
                    || !same_worktree_path(item.repository.as_path(), target)
                {
                    continue;
                }
                let Ok(file) = open_plain_file(path.as_path()) else {
                    continue;
                };
                let Ok(facts) = file.metadata() else {
                    continue;
                };
                let identity: (u64, u64) = (facts.dev(), facts.ino());
                if !seen.insert(identity) {
                    continue;
                }
                let mut locked: bool = false;
                for _attempt in 0..64 {
                    match file.try_lock() {
                        Ok(()) => {
                            locked = true;
                            break;
                        }
                        Err(std::fs::TryLockError::WouldBlock) => std::thread::yield_now(),
                        Err(std::fs::TryLockError::Error(_)) => break,
                    }
                }
                if locked {
                    held.push(file);
                } else {
                    let _forgotten: bool = seen.remove(&identity);
                }
            }
        }
        return CopyPause {
            _held: held,
        };
    }
}

/// Whether two paths name the same worktree directory.
fn same_worktree_path(
    left: &Path,
    right: &Path,
) -> bool {
    if left == right {
        return true;
    }
    return match (std::fs::canonicalize(left), std::fs::canonicalize(right)) {
        (Ok(first), Ok(second)) => first == second,
        _ => false,
    };
}
