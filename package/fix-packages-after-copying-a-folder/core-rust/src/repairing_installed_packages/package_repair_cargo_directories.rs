//! What:
//!  Repair or plan the Cargo workspaces in a given list of manifest directories on the runtime:
//!  read each workspace with `cargo metadata`,
//!  decide its build-state plan,
//!  clean or move aside what the worktree holds,
//!  and hand the fillings to the program's own part.
//! Why:
//!   The add calls this for the workspaces whose build directory lies inside the worktree,
//!  and for the others when no service took the look record;
//!  the service's look job calls it for every manifest directory its record names.
//!  Keeping it beside the public repair entry keeps each file under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings = await repairCargoDirectoriesAwaiting(request, directories, steps, theProgram);
//! ```

/// Import the runner that does a blocking job on the pool or in this thread.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
/// Import the label of an item and the runner that does one job for every item.
use crate::repairing_installed_packages::package_repair_cargo_concurrent::{
    ItemLabel,
    map_concurrent_awaiting,
};
/// Import the Cargo workspaces of a worktree,
/// which the caller's manifest directories lead to.
use crate::repairing_installed_packages::package_repair_cargo_workspaces::{
    Workspace,
    WorkspaceReadFailure,
    distinct_workspaces,
};
/// Import what a package's failed metadata read asks of the source checkout,
/// and the finding or journal line that answers it.
use crate::repairing_installed_packages::package_repair_cargo_source_failure::{
    FailedCopyRead,
    finding_of_a_failed_copy_read_awaiting,
};
/// Import what the commit service is asked to fill,
/// which the library the split gives the repair owns.
use crate::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry;
/// Import what a repair reports and the line of a tool that is not there.
use crate::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
    missing_tool,
};
/// Import what a repair reads and is asked.
use crate::repairing_installed_packages::package_repair_request::RepairRequest;
/// Import the steps one repair measures,
/// which its caller records in the add's timing record.
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the jobs of one workspace and what their runs take.
use crate::repairing_installed_packages::package_repair_cargo_jobs::{
    ReadWorkspaceJob,
    RepairWorkspaceJob,
    look_for_the_program,
    split_workspaces_by_build_directory_outside,
};
/// Import the program the person's environment resolves.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::clean_arguments::PROGRAM;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::clean_arguments::manual_command;
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::CargoTool;
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::Done;
/// Import the hand-over of the filling to the commit service through the value the program's own part is.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
/// Import the owned,
/// platform-native string a search path is.
use std::ffi::OsString;
/// Import the owned filesystem path of the worktree a repair is asked about.
use std::path::PathBuf;
/// Import the shared list of workspaces the runner reads from several items.
use std::sync::Arc;
/// Import the clock that times the repair.
use std::time::Instant;

/// The label of a metadata read whose item panicked:
/// the directory it was reading.
struct ReadingLabel;

impl ItemLabel<PathBuf> for ReadingLabel {
    fn label(
        &self,
        directory: &PathBuf,
    ) -> String {
        return format!("reading the Cargo workspace at {}", directory.display());
    }
}

/// The label of a workspace repair whose item panicked:
/// the workspace it was repairing.
struct RepairLabel;

impl ItemLabel<Workspace> for RepairLabel {
    fn label(
        &self,
        workspace: &Workspace,
    ) -> String {
        return format!(
            "the repair of the Cargo workspace at {}",
            workspace.root.display()
        );
    }
}

/// What:
///  Repair or plan the Cargo workspaces in the given manifest directories on the runtime.
/// Why:
///   The add calls it for the workspaces settled before the answer and for the deferred ones when
///  no service took the look record,
///  and the service's look job calls it for every manifest directory its record names.
/// The program lookup and the worktree's real path are one job of the blocking pool,
/// because they read the search path and resolve a link,
/// which are storage waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repairCargoDirectoriesAwaiting(request, directories, preRead, steps, theProgram): Promise<Finding[]>;
/// ```
pub async fn repair_cargo_directories_awaiting(
    request: &RepairRequest<'_>,
    directories: &[PathBuf],
    pre_read: Vec<(PathBuf, Result<Workspace, WorkspaceReadFailure>)>,
    steps: &StepTimesMeasured,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) -> Vec<Finding> {
    let started: Instant = Instant::now();
    if directories.is_empty() {
        return Vec::new();
    }
    let search_path: Option<OsString> = request.environment.search_path.clone();
    let looked = run_a_job_or_in_turn(
        (
            search_path,
            request.destination.to_path_buf(),
            request.environment.start_directory.clone(),
        ),
        look_for_the_program,
    )
    .await;
    let (found_program, real_destination): (Option<PathBuf>, Result<PathBuf, std::io::Error>) =
        match looked {
            Ok(found) => found,
            Err(refused) => {
                return vec![Finding {
                    tool: Tool::Cargo,
                    outcome: Outcome::Failed {
                        reason: format!("the Cargo repair could not be prepared ({refused})"),
                        run_instead: manual_command(
                            request.destination,
                            &[String::from("<member>")],
                        ),
                    },
                    note: None,
                }];
            }
        };
    let Some(cargo) = found_program else {
        return vec![missing_tool(
            Tool::Cargo,
            PROGRAM,
            "cargo clean --offline --package <member> in each Cargo workspace of the worktree",
        )];
    };
    let common_dir: Option<PathBuf> = match request.common_directory.named().await {
        Ok(named) => Some(named),
        Err(_reason) => None,
    };
    let workers: usize = request.environment.workers;
    let tool: CargoTool = CargoTool {
        program: cargo,
        limits: request.environment.limits(),
    };
    let destination_root: PathBuf = match &real_destination {
        Ok(real) => real.clone(),
        Err(_cannot_be_resolved) => request.destination.to_path_buf(),
    };
    let mut unread: Vec<PathBuf> = Vec::new();
    for directory in directories {
        let mut already_read: bool = false;
        for (read_directory, _) in &pre_read {
            if read_directory == directory {
                already_read = true;
                break;
            }
        }
        if !already_read {
            unread.push(directory.clone());
        }
    }
    let listed: Arc<[PathBuf]> = Arc::from(unread.as_slice());
    let outcomes: Vec<Result<Result<Workspace, WorkspaceReadFailure>, String>> =
        map_concurrent_awaiting(
            Arc::clone(&listed),
            workers,
            Arc::new(ReadingLabel),
            Arc::new(ReadWorkspaceJob {
                tool: tool.clone(),
                steps: steps.clone(),
                the_program: Arc::clone(the_program),
            }),
        )
        .await;
    let mut by_directory: Vec<(PathBuf, Result<Workspace, WorkspaceReadFailure>)> = Vec::new();
    for (directory, outcome) in listed.iter().zip(outcomes) {
        // A panic in the read and a failed read are both a failed read.
        by_directory.push((
            directory.clone(),
            match outcome {
                Ok(inner) => inner,
                Err(reason) => Err(WorkspaceReadFailure {
                    reported: reason,
                    cargo_failure: None,
                }),
            },
        ));
    }
    by_directory.extend(pre_read);
    let mut read: Vec<Result<Workspace, WorkspaceReadFailure>> =
        Vec::with_capacity(directories.len());
    for directory in directories {
        let mut found_at: Option<usize> = None;
        for (at, (read_directory, _)) in by_directory.iter().enumerate() {
            if read_directory == directory {
                found_at = Some(at);
                break;
            }
        }
        let Some(position) = found_at else {
            read.push(Err(WorkspaceReadFailure {
                reported: format!(
                    "the Cargo workspace at {} was not read",
                    directory.display()
                ),
                cargo_failure: None,
            }));
            continue;
        };
        read.push(by_directory.remove(position).1);
    }
    let mut findings: Vec<Finding> = Vec::new();
    let mut found: Vec<Workspace> = Vec::new();
    for (directory, outcome) in directories.iter().zip(read) {
        match outcome {
            Ok(workspace) => found.push(workspace),
            Err(failure) => {
                let reported_finding: Option<Finding> =
                    finding_of_a_failed_copy_read_awaiting(FailedCopyRead {
                        tool: &tool,
                        failure,
                        directory: directory.as_path(),
                        destination: request.destination,
                        source: request.source,
                    })
                    .await;
                if let Some(finding) = reported_finding {
                    findings.push(finding);
                }
            }
        }
    }
    let all_workspaces: Vec<Workspace> = distinct_workspaces(found);
    let (usable, left_alone): (Vec<Workspace>, Vec<Workspace>) =
        if the_program.cargo_look_keeps_only_outside_workspaces() {
            split_workspaces_by_build_directory_outside(
                all_workspaces,
                request.destination,
                match &real_destination {
                    Ok(real) => Some(real.as_path()),
                    Err(_) => None,
                },
            )
        } else {
            (all_workspaces, Vec::new())
        };
    for workspace in &left_alone {
        the_program.a_cargo_workspace_was_left_alone(
            workspace.root.as_path(),
            workspace.build_directory.as_path(),
        );
    }
    let workspaces: Arc<[Workspace]> = Arc::from(usable);
    let repairer: RepairWorkspaceJob = RepairWorkspaceJob {
        tool,
        destination_root,
        source: request.source.to_path_buf(),
        kept_in: common_dir.clone(),
        steps: steps.clone(),
        write: request.exclusive_write,
        encoded_name_of_a_path: request.encoded_name_of_a_path,
        the_program: Arc::clone(the_program),
    };
    let repaired: Vec<Result<Done, String>> = map_concurrent_awaiting(
        Arc::clone(&workspaces),
        workers,
        Arc::new(RepairLabel),
        Arc::new(repairer),
    )
    .await;
    let mut done: Vec<Done> = Vec::new();
    for (outcome, workspace) in repaired.into_iter().zip(workspaces.iter()) {
        done.push(match outcome {
            Ok(finished) => finished,
            Err(reason) => Done::Failed(Finding {
                tool: Tool::Cargo,
                outcome: Outcome::Failed {
                    reason,
                    run_instead: manual_command(
                        workspace.root.as_path(),
                        &[String::from("<member>")],
                    ),
                },
                note: None,
            }),
        });
    }
    let mut cleaned: usize = 0;
    let mut displaced: Vec<String> = Vec::new();
    let mut handed_over: Vec<PrewarmEntry> = Vec::new();
    for outcome in done {
        match outcome {
            Done::Skipped => {}
            Done::Cleaned(said) => {
                cleaned += 1;
                if let Some(line) = said {
                    displaced.push(line);
                }
            }
            Done::HandedOver(entry) => handed_over.push(entry),
            Done::Failed(finding) => findings.push(finding),
        }
    }
    if cleaned > 0 {
        let workspace_noun: &str = if cleaned == 1 {
            "workspace"
        } else {
            "workspaces"
        };
        let kept: String = if displaced.is_empty() {
            String::new()
        } else {
            format!("; {}", displaced.join("; "))
        };
        findings.push(Finding { tool: Tool::Cargo, outcome: Outcome::Repaired { detail: format!("Cargo kept dependency builds and cleaned the worktree's own crates in {cleaned} {workspace_noun}{kept}"), millis: started.elapsed().as_millis() }, note: None });
    }
    if !handed_over.is_empty() {
        findings.push(
            the_program
                .hand_the_cargo_filling_over(
                    request,
                    handed_over.as_slice(),
                    common_dir.as_deref(),
                    steps,
                )
                .await,
        );
    }
    return findings;
}
