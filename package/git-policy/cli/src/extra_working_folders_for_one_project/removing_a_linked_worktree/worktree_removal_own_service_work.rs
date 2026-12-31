//! What:
//!  The removal's look at the programs working in the worktree when every one of them is the
//!  wrapper's own commit service or a process in that service's unit,
//!  the bounded wait for that work to leave,
//!  and the words a refusal after the wait adds.
//! Why:
//!  An add hands the relink of the new worktree's package state to the commit service and returns,
//!  so a removal typed right after it meets the service's own child working in the worktree.
//!  The service's own work is not a foreign program the person must stop:
//!  the removal waits a moment for the relink to end and goes on,
//!  while another program still refuses at once and is named alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const look = processesInTheWorktreeForARemoval(commonDir, target, admin, '/proc');
//! if (look.kind === 'own-service-still-there') refuse(withOwnServiceSentence(report, look.work));
//! ```

use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_identity::{
    OwnService,
    OwnServiceWork,
    WhoseProcess,
    own_service_of,
    own_service_work_in_a_worktree,
    whose_process_it_is,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::processes_working_inside_a_folder::worktree_process_inside::process_working_inside;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::processes_working_inside_a_folder::worktree_process_inside_answers::{
    WorkingProcess,
    WorkingProcesses,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    OWN_SERVICE_RELINK_WAIT,
    waiting_notice_after,
};
use std::path::Path;
use std::time::Duration;

/// The pause between two looks for the own service's work to leave.
pub(crate) const OWN_SERVICE_LOOK_PAUSE: Duration = Duration::from_millis(50);

/// What one look of the process table and the wait for the own service came to.
pub(crate) enum WorktreeProcessLook {
    /// Nothing worked in the worktree.
    None,
    /// At least one foreign program worked in the worktree;
    /// the processes this holds are those foreign ones alone.
    Foreign(WorkingProcesses),
    /// The wrapper's own service or a process of its unit still works there after the wait.
    OwnServiceStillThere {
        /// The own-service processes still working there.
        working: WorkingProcesses,
        /// Which of the service's jobs the queue names for this worktree.
        work: OwnServiceWork,
    },
}

/// Look for programs working in the worktree and wait a bounded moment when only the own service's are there.
pub(crate) fn processes_in_the_worktree_for_a_removal(
    common_dir: &Path,
    target: &Path,
    admin: &Path,
    proc_root: &Path,
) -> Result<WorktreeProcessLook, String> {
    let wait: TheWaitForAHolderToLeave = TheWaitForAHolderToLeave::for_the_own_service(
        OWN_SERVICE_RELINK_WAIT,
        OWN_SERVICE_LOOK_PAUSE,
        waiting_notice_after(),
    );
    return processes_in_the_worktree_with_wait(common_dir, target, admin, proc_root, wait);
}

/// The same look and wait with the caller's wait,
/// so a control can use a short one.
pub(crate) fn processes_in_the_worktree_with_wait(
    common_dir: &Path,
    target: &Path,
    admin: &Path,
    proc_root: &Path,
    wait: TheWaitForAHolderToLeave,
) -> Result<WorktreeProcessLook, String> {
    let service: OwnService = own_service_of(common_dir, admin);
    loop {
        let working: WorkingProcesses = match process_working_inside(target, admin, proc_root)? {
            Some(found) => found,
            None => return Ok(WorktreeProcessLook::None),
        };
        let found: ProcessesByOwner = sorted_by_their_owner(working, proc_root, &service);
        if found.foreign.count() > 0 {
            return Ok(WorktreeProcessLook::Foreign(found.foreign));
        }
        if found.own.count() == 0 && found.ended.count() == 0 {
            return Ok(WorktreeProcessLook::None);
        }
        let work: OwnServiceWork = own_service_work_in_a_worktree(common_dir, target);
        let slot: String = target.to_string_lossy().into_owned();
        if !wait.another_try(slot.as_str(), work.words()) {
            // Every look of the whole wait met processes nobody could be asked about, so the folder is not shown to be free.
            if found.own.count() == 0 {
                return Ok(WorktreeProcessLook::Foreign(found.ended));
            }
            return Ok(WorktreeProcessLook::OwnServiceStillThere {
                working: found.own,
                work,
            });
        }
    }
}

/// The sentence a refusal adds after the wait when only the wrapper's own service is still working.
pub(crate) fn own_service_refusal_sentence(work: OwnServiceWork) -> String {
    let which: &str = match work {
        OwnServiceWork::Unknown => "",
        known => known.words(),
    };
    if which.is_empty() {
        return String::from(
            " The program is the wrapper's own commit service. The same command can be typed again when it is done.",
        );
    }
    return format!(
        " The program is the wrapper's own commit service, which is {which}. The same command can be typed again when it is done."
    );
}

/// The processes one look found in the worktree,
/// apart by whose they are.
struct ProcessesByOwner {
    /// Programs that are not the own service's,
    /// which keep the worktree at once.
    foreign: WorkingProcesses,
    /// The own service's processes,
    /// which are waited for.
    own: WorkingProcesses,
    /// Processes that ended after the look,
    /// which ask for another look and for nothing else.
    ended: WorkingProcesses,
}

/// Sort the processes of one look by whose they are.
fn sorted_by_their_owner(
    working: WorkingProcesses,
    proc_root: &Path,
    service: &OwnService,
) -> ProcessesByOwner {
    let mut foreign: Vec<WorkingProcess> = Vec::new();
    let mut own: Vec<WorkingProcess> = Vec::new();
    let mut ended: Vec<WorkingProcess> = Vec::new();
    for process in working.processes {
        match whose_process_it_is(process.pid, proc_root, service) {
            WhoseProcess::TheOwnService => own.push(process),
            WhoseProcess::AForeignProgram => foreign.push(process),
            WhoseProcess::EndedMeanwhile => ended.push(process),
        }
    }
    return ProcessesByOwner {
        foreign: WorkingProcesses {
            processes: foreign,
        },
        own: WorkingProcesses {
            processes: own,
        },
        ended: WorkingProcesses {
            processes: ended,
        },
    };
}

/// Controls of the own service's work stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_own_service_work_tests.rs"]
mod tests;
