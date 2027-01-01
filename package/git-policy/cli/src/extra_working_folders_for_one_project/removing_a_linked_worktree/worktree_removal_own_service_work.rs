//! What:
//!  The removal's look at the programs working in the worktree when every one of them is the
//!  wrapper's own commit service or a process in that service's unit,
//!  the bounded waits for that work and for the worker chromapm started for the folder to leave,
//!  and the words a refusal after each wait adds.
//! Why:
//!  An add hands the relink of the new worktree's package state to the commit service and returns,
//!  and chromapm's background worker links packages from a detached process outside that service,
//!  so a removal typed right after an add meets either working in the worktree.
//!  Their work is not a foreign program the person must stop:
//!  the removal waits a moment for it to end and goes on,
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
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    OWN_SERVICE_RELINK_WAIT,
    PLUMBING_STEP_CEILING,
    waiting_notice_after,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
use std::time::Duration;

/// The line chromapm's `fetch status` prints while its worker still holds the record.
/// Why:
/// Producer's wording:
/// `package/chromapm/cli/src/toolchain/commands/the_fetch_verb.rs`,
/// which states the worker's hold apart from a failed or killed record that outlives its worker.
const CHROMAPM_RUNNING_WORKER_LINE: &str = "chromapm fetch: worker is running";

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
    /// The worker chromapm started for the folder still runs after the wait.
    ChromapmWorkerStillThere,
}

/// Look for programs working in the worktree and wait a bounded moment when only the own service's are there.
pub(crate) fn processes_in_the_worktree_for_a_removal(
    common_dir: &Path,
    target: &Path,
    admin: &Path,
    proc_root: &Path,
) -> Result<WorktreeProcessLook, String> {
    if waits_for_the_chromapm_worker(target) {
        return Ok(WorktreeProcessLook::ChromapmWorkerStillThere);
    }
    let wait: TheWaitForAHolderToLeave = TheWaitForAHolderToLeave::for_the_own_service(
        OWN_SERVICE_RELINK_WAIT,
        OWN_SERVICE_LOOK_PAUSE,
        waiting_notice_after(),
    );
    return processes_in_the_worktree_with_wait(common_dir, target, admin, proc_root, wait);
}

/// What:
///  Wait a bounded moment for the worker chromapm started for `folder` to end.
/// Why:
///  Chromapm is the only program that knows its worker,
///  so the wrapper asks it until the answer names no running worker or the bound is reached.
///  A missing old or failing chromapm leaves no worker to wait for and gives no line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsForTheChromapmWorker(folder: string): boolean
/// ```
pub(crate) fn waits_for_the_chromapm_worker(folder: &Path) -> bool {
    let wait: TheWaitForAHolderToLeave = TheWaitForAHolderToLeave::for_chromapm_worker(
        OWN_SERVICE_RELINK_WAIT,
        OWN_SERVICE_LOOK_PAUSE,
        waiting_notice_after(),
    );
    let slot: String = folder.to_string_lossy().into_owned();
    loop {
        if chromapm_worker_runs(folder) != Some(true) {
            return false;
        }
        if !wait.another_try(slot.as_str(), "running") {
            return true;
        }
    }
}

/// What:
///  Ask `chromapm fetch status --folder <folder>` whether its worker still holds the record,
///  or nothing when chromapm is missing or old or cannot answer.
/// Why:
///  The line naming a running worker is the answer the wait reads;
///  an old chromapm without that line and a missing or failing one leave the removal as today.
fn chromapm_worker_runs(folder: &Path) -> Option<bool> {
    let start_directory: Result<PathBuf, String> =
        StartDirectory::read_from_the_process().into_outcome();
    let search_path: Option<std::ffi::OsString> = std::env::var_os("PATH");
    let Some(program): Option<PathBuf> =
        find_chromapm_for_folder(folder, search_path.as_deref(), &start_directory)
    else {
        return None;
    };
    let mut command: Command = Command::new(program.as_path());
    command
        .arg("fetch")
        .arg("status")
        .arg("--folder")
        .arg(folder)
        .stdin(Stdio::null());
    if let Ok(directory) = start_directory.as_ref() {
        command.current_dir(directory.as_path());
    }
    let output: std::process::Output =
        match output_of_within_bound(&mut command, PLUMBING_STEP_CEILING) {
            Ok(output) => output,
            Err(_) => return None,
        };
    if !output.status.success() {
        return None;
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    return Some(text.lines().any(is_running_worker_line));
}

/// Whether one line of chromapm's status names its running worker.
fn is_running_worker_line(line: &str) -> bool {
    return line == CHROMAPM_RUNNING_WORKER_LINE;
}

/// The sentence a refusal after the wait adds when chromapm's worker is still running.
pub(crate) fn chromapm_worker_refusal_sentence() -> String {
    return format!(
        "The worker chromapm started for this folder is still running after waiting {} s. The same command can be typed again when it is done.",
        OWN_SERVICE_RELINK_WAIT.as_secs()
    );
}

/// The report of a typed removal refused after waiting for chromapm's worker.
pub(crate) fn chromapm_worker_refusal_report(
    target: &Path,
    forced: bool,
) -> String {
    let force_hint: &str = match forced {
        true => "",
        false => {
            " A removal that must take the folder anyway passes `--force`, which deletes the worktree whatever it holds, exactly as real Git does."
        }
    };
    return format!(
        "monochromatic-git-policy-cli: refusing to remove the worktree {}: the worker chromapm started for this folder is still running after waiting {} s. Nothing was removed. The same command can be typed again when it is done.{}",
        target.display(),
        OWN_SERVICE_RELINK_WAIT.as_secs(),
        force_hint
    );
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
