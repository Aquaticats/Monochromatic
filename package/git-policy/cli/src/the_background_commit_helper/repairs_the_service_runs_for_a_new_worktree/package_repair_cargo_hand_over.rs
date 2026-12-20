//! What:
//!  The hand-over of the filling of a new worktree's build directories to the commit service,
//! and the one line the add answers for it.
//! Why:
//!  The line and the record it names are what only the program can write,
//!  because the record waits under the repository's common Git directory and the service's waking is the program's own,
//!  so this file stands in the program
//! and the library's repair asks for it through the value its caller hands it
//!  (`package_repair_the_programs_own_part.rs`),
//!  whose implementation delegates here.
//! The entries it reads are the ones the library's Cargo repair decided,
//! and it lives in a file of its own so neither file passes the file-size limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const handedOver = async (request, entries) => { const told = await handOverWithinTheBudget(request.gitProgram, await commonDirectory(request.destination), request.destination, entries); return receiptOrLocalResult(told); };
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::{hand_over_in_a_job,PrewarmProblem};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairRequest;
/// Import the steps one repair measures,
/// which its caller records in the add's timing record.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Instant;

/// What:
///  The directory tree in which a person watches what became of work the add handed over:
/// the queue's own states,
/// with the service's journal beside them.
/// Why:
///   The line the add prints for that work names a place,
/// and a line whose place cannot be named would be worse than one that says less.
fn queues_states(common: &Path) -> String {
    return work_directory(common).display().to_string();
}

/// What:
///  One handed-over workspace's contribution to the count of ones whose own copied build state the add moved aside.
/// Why:
///   That count is what separates the line about a clean of state the worktree no longer holds from
/// the line about a clone of the source's build directory.
fn moved_aside(entry: &PrewarmEntry) -> usize {
    return usize::from(entry.staged_in.is_some());
}

/// What:
///  Hand the filling of the worktree's build directories to the commit service,
/// and answer the line the person reads.
/// Why:
///   The record is written before the service is reached,
/// so a wake that cannot reach it leaves the work named rather than lost,
/// and the add never fails for it:
/// the worktree is correct without the filling and only its first build is slower.
/// The writing of a record and the wake that may wait for a service to start are storage and socket work,
/// so they run as a job of the blocking pool and never on the task that polls the three repairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handedOver = async (request, entries) => { const told = await handOverWithinTheBudget(request.gitProgram, await commonDirectory(request.destination), request.destination, entries); return receiptOrLocalResult(told); };
/// ```
pub(crate) async fn hand_the_filling_over(
    request: &RepairRequest<'_>,
    entries: &[PrewarmEntry],
    common_dir: Option<&Path>,
    steps: &StepTimesMeasured,
) -> Finding {
    let began: Instant = Instant::now();
    // Where a person watches what became of the work this add leaves behind: the queue's own states, and the service's journal.
    let the_queues_states: Option<String> = common_dir.map(queues_states);
    let told: Result<Result<(), PrewarmProblem>, BlockingJobError> = match common_dir {
        Some(common) => {
            let state: (PathBuf, PathBuf, PathBuf, Vec<PrewarmEntry>) = (
                request.git_program.to_path_buf(),
                common.to_path_buf(),
                request.destination.to_path_buf(),
                entries.to_vec(),
            );
            run_a_job_or_in_turn(state, hand_over_in_a_job).await
        }
        None => Ok(Err(PrewarmProblem::NoReceipt(String::from(
            "git could not name the repository's common directory",
        )))),
    };
    steps.note("cargoPrewarmHandOver", began.elapsed());
    let staged: usize = entries.iter().map(moved_aside).sum();
    let workspace_noun: &str = if entries.len() == 1 {
        "build directory"
    } else {
        "build directories"
    };
    let them: &str = if entries.len() == 1 { "it" } else { "them" };
    let queue: String = match the_queues_states {
        Some(directory) => {
            format!("`{directory}/{{pending,claimed,done,failed}}` and the service's journal")
        }
        // No queue directory could be named, so the line says only what happens; a command naming a path that is not there would
        //  be worse than none.
        None => String::from("the commit service's journal"),
    };
    // A workspace whose own copied state the add moved aside is named apart: what waits for the service there is a clean of
    //  state the worktree no longer holds, and a build started at once compiles it itself.
    let moved: String = if staged == 0 {
        String::new()
    } else {
        format!(
            ", and the cleaning of the {staged} {} the copy carried, moved aside before this command answered so that no build trusts {}",
            if staged == 1 {
                "build state"
            } else {
                "build states"
            },
            if staged == 1 { "it" } else { "them" }
        )
    };
    let queued: bool = matches!(told, Ok(Ok(()) | Err(PrewarmProblem::Wake(_))));
    let detail: String = match told {
        Ok(Ok(())) => format!(
            "Cargo kept dependency builds and handed the filling of {} {workspace_noun} to the commit service{moved}, whose progress shows in {queue}, and which fills or cleans {them} after this command returns",
            entries.len()
        ),
        // The record stays and the service fills it when it next runs for this repository, so this is a line of the report and
        //  never the add's failure: the worktree is whole either way and its first build only compiles more.
        Ok(Err(PrewarmProblem::Wake(reason))) => format!(
            "Cargo kept dependency builds and wrote the record that fills {} {workspace_noun}{moved}, which it could not hand to the commit service ({reason}); the worktree's first build compiles what it needs itself, and the record waits in {queue} until a service runs for this repository",
            entries.len()
        ),
        Ok(Err(PrewarmProblem::NoReceipt(refusal))) => format!(
            "Cargo kept dependency builds and could not write the record that fills {} {workspace_noun}{moved} ({refusal}); the worktree's first build compiles what it needs itself, and nothing was left for a service to pick up",
            entries.len()
        ),
        Err(refusal) => format!(
            "Cargo kept dependency builds but could not confirm the request to fill {} {workspace_noun}{moved} ({refusal}). Check {queue} for a record. The first build compiles what it needs itself",
            entries.len()
        ),
    };
    let millis: u128 = began.elapsed().as_millis();
    let outcome: Outcome = if queued {
        Outcome::Queued {
            detail,
            millis,
        }
    } else {
        Outcome::Repaired {
            detail,
            millis,
        }
    };
    return Finding {
        tool: Tool::Cargo,
        outcome,
        note: None,
    };
}
