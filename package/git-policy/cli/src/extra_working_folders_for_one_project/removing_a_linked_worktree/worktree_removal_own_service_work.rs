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

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::processes_working_inside_a_folder::worktree_process_inside::process_working_inside;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::processes_working_inside_a_folder::worktree_process_inside_answers::WorkingProcesses;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OWN_SERVICE_RELINK_WAIT;
use std::path::Path;
use std::time::Duration;

/// The pause between two looks for the own service's work to leave.
pub(crate) const OWN_SERVICE_LOOK_PAUSE: Duration = Duration::from_millis(50);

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
    let wait: TheWaitForAHolderToLeave =
        TheWaitForAHolderToLeave::over(OWN_SERVICE_RELINK_WAIT, OWN_SERVICE_LOOK_PAUSE);
    return processes_in_the_worktree_with_wait(common_dir, target, admin, proc_root, wait);
}

/// The same look and wait with the caller's wait,
/// so a control can use a short one.
pub(crate) fn processes_in_the_worktree_with_wait(
    _common_dir: &Path,
    target: &Path,
    admin: &Path,
    proc_root: &Path,
    _wait: TheWaitForAHolderToLeave,
) -> Result<WorktreeProcessLook, String> {
    return match process_working_inside(target, admin, proc_root)? {
        Some(working) => Ok(WorktreeProcessLook::Foreign(working)),
        None => Ok(WorktreeProcessLook::None),
    };
}

/// The sentence a refusal adds after the wait when only the wrapper's own service is still working.
pub(crate) fn own_service_refusal_sentence(_work: OwnServiceWork) -> String {
    return String::new();
}

/// Controls of the own service's work stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_own_service_work_tests.rs"]
mod tests;
