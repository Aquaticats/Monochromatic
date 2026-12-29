//! What:
//!  The jobs of the Cargo repair:
//! the lookup of the program beside the worktree's real path,
//! and the two jobs the runner starts for one workspace,
//! whose Cargo program and bounds are `package_repair_cargo_one_workspace.rs`'s.
//! Why:
//!  `package_repair_cargo.rs` would otherwise pass the file-size limit,
//! and the jobs need nothing of its decisions but the two timed reads and the result of one workspace,
//! so they live in a file of their own that the repair imports.
//!  They name the program's name and the one-workspace reading where those are defined
//!  (`package_repair_cargo_clean_arguments.rs` and `package_repair_cargo_one_workspace.rs`),
//!  so this file uses the Cargo repair and is never used by it in turn.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class ReadWorkspaceJob { ... }
//! ```

use crate::repairing_installed_packages::package_repair_cargo_clean_arguments::PROGRAM;
use crate::repairing_installed_packages::package_repair_cargo_concurrent::{
    ConcurrentAwaitingWork,
    ItemLabel,
    map_concurrent_awaiting,
};
/// Import the type of the one exclusive,
/// synced write the program handed the repair,
/// and the type of its encoder of a path into a directory's name.
use crate::repairing_installed_packages::package_repair_cargo_lock_keeping_the_bytes::ExclusiveWrite;
use crate::repairing_installed_packages::package_repair_cargo_lock_names::EncodedNameOfAPath;
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::{
    CargoTool,
    Done,
    repair_workspace_awaiting,
    timed_read_workspace_failure_awaiting,
};
use crate::repairing_installed_packages::package_repair_cargo_workspaces::{
    MANIFEST,
    Workspace,
    WorkspaceReadFailure,
    build_directory_is_outside,
    directory_is_inside,
    is_rooted_without_parent,
    workspace_root_is_inside,
};
use crate::repairing_installed_packages::package_repair_command_finding_the_program::find_program;
/// Import the steps one repair measures,
/// so each job writes its own step's time into the repair's one list.
use crate::repairing_installed_packages::package_repair_request::RepairRequest;
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the program's own part of the repair,
/// which waits before a workspace's work when a removal needs the service to step aside.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
use std::ffi::OsString;
use std::future::Future;
use std::path::{
    Path,
    PathBuf,
};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Instant;

/// What:
///  The job of reading the Cargo workspace of one directory,
/// timed as the step `cargoMetadataWorktree`,
/// as an item of the awaited runner.
/// Why:
///   The runner owns the work it starts,
/// so the job owns the program and the bounds,
/// and `cargo metadata` is a child the task awaits rather than a thread it blocks.
///  It owns a share of the repair's step list too,
/// because a job of the pool cannot borrow the frame that started it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReadWorkspaceJob implements ConcurrentAwaitingWork<string, Workspace> { constructor(readonly tool: CargoTool, readonly steps: StepTimesMeasured) {} async run(directory) { return timedReadWorkspaceAwaiting('cargoMetadataWorktree', this.tool, directory, this.steps) } }
/// ```
pub(super) struct ReadWorkspaceJob {
    /// The Cargo program and the bounds of its runs.
    pub(super) tool: CargoTool,
    /// The repair's step list,
    /// shared with every other lane of it.
    pub(super) steps: StepTimesMeasured,
    /// The program's own part,
    /// whose wait pauses this read while a removal holds the worktree's record.
    pub(super) the_program: Arc<dyn TheProgramsOwnPartOfARepair>,
}

impl ConcurrentAwaitingWork<PathBuf, Result<Workspace, WorkspaceReadFailure>> for ReadWorkspaceJob {
    fn run<'a>(
        &'a self,
        directory: &'a PathBuf,
    ) -> Pin<Box<dyn Future<Output = Result<Workspace, WorkspaceReadFailure>> + Send + 'a>> {
        return Box::pin(async move {
            self.the_program.before_a_workspace_work().await;
            return timed_read_workspace_failure_awaiting(
                "cargoMetadataWorktree",
                &self.tool,
                directory.as_path(),
                &self.steps,
            )
            .await;
        });
    }
}

/// The two configuration file names Cargo looks for under a `.cargo` folder.
const CARGO_CONFIGURATION_FILE_NAMES: [&str; 2] = ["config", "config.toml"];

/// What:
///  One group of manifest directories whose Cargo configuration files are the same.
/// Why:
///  Every directory of a group reads the same configuration files and environment,
///  so one metadata answer of one workspace decides the placement of the group.
struct CargoLookGroup {
    /// The configuration file paths that exist in the ancestors of every directory of the group.
    configuration: Vec<PathBuf>,
    /// The first directory of the group,
    /// whose workspace answers for the group.
    probe: PathBuf,
}

/// What:
///  The manifest directories split by the one Cargo question per configuration group.
/// Why:
///  The settled directories are repaired before the answer and carry the metadata results the probes already gave,
///  while the deferred ones go into the service's look record.
pub(super) struct CargoLookSplit {
    /// The directories settled before the answer,
    /// in their original order.
    pub(super) settled: Vec<PathBuf>,
    /// The directories whose whole group may be looked at after the answer,
    /// in their original order.
    pub(super) deferred: Vec<PathBuf>,
    /// The metadata results of the probes of settled groups,
    /// keyed by the probe directory.
    pub(super) settled_pre_read: Vec<(PathBuf, Result<Workspace, WorkspaceReadFailure>)>,
    /// The metadata results of the probes of deferred groups,
    /// keyed by the probe directory.
    pub(super) deferred_pre_read: Vec<(PathBuf, Result<Workspace, WorkspaceReadFailure>)>,
}

/// What:
///  Whether a manifest above the worktree could be a workspace root.
/// Why:
///  A workspace root above the worktree can place a template or the default target outside for that workspace alone,
///  so the whole worktree is settled before the answer when such a manifest exists.
fn has_manifest_above_worktree(canonical_worktree: &Path) -> bool {
    for ancestor in canonical_worktree.ancestors().skip(1) {
        match std::fs::metadata(ancestor.join(MANIFEST).as_path()) {
            Ok(_) => return true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return true,
        }
    }
    return false;
}

/// What:
///  The paths of the `.cargo/config` and `.cargo/config.toml` files existing in a directory's ancestors.
/// Why:
///  Cargo merges exactly those files for a manifest directory;
///  only their existence is asked,
///  never their contents,
///  and a look that fails answers an error so the directory is settled.
fn existing_configuration_files(directory: &Path) -> Result<Vec<PathBuf>, ()> {
    let mut found: Vec<PathBuf> = Vec::new();
    for ancestor in directory.ancestors() {
        let cargo_directory: PathBuf = ancestor.join(".cargo");
        for name in CARGO_CONFIGURATION_FILE_NAMES {
            let path: PathBuf = cargo_directory.join(name);
            match std::fs::metadata(path.as_path()) {
                Ok(_) => found.push(path),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(()),
            }
        }
    }
    return Ok(found);
}

/// The label of one probe item.
struct ProbeLabel;

impl ItemLabel<PathBuf> for ProbeLabel {
    fn label(
        &self,
        directory: &PathBuf,
    ) -> String {
        return format!("the Cargo look of {}", directory.display());
    }
}

/// What:
///  The workspaces whose build directory lies provably outside the worktree,
///  and those whose directory could not be proved outside.
/// Why:
///  The service's look runs with its own environment and must leave alone any workspace whose answer could lie inside.
pub(super) fn split_workspaces_by_build_directory_outside(
    workspaces: Vec<Workspace>,
    worktree_root: &Path,
    canonical_worktree: Option<&Path>,
) -> (Vec<Workspace>, Vec<Workspace>) {
    let mut outside: Vec<Workspace> = Vec::new();
    let mut not_outside: Vec<Workspace> = Vec::new();
    for workspace in workspaces {
        let provably_outside: bool = match canonical_worktree {
            Some(canonical) => build_directory_is_outside(
                workspace.build_directory.as_path(),
                worktree_root,
                canonical,
            ),
            None => false,
        };
        if provably_outside {
            outside.push(workspace);
        } else {
            not_outside.push(workspace);
        }
    }
    return (outside, not_outside);
}

/// What:
///  Split the manifest directories into those settled before the answer and those whose whole group goes to the service.
/// Why:
///  One metadata question per group of shared Cargo configuration decides the group's placement;
///  an unreadable configuration look,
///  a link out of the worktree,
///  a root above the worktree,
///  a refusal or a path with `..` settles its group before the answer.
pub(super) async fn split_by_the_cargo_look_awaiting(
    request: &RepairRequest<'_>,
    tool: &CargoTool,
    real_worktree: Option<&Path>,
    directories: &[PathBuf],
    steps: &StepTimesMeasured,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) -> CargoLookSplit {
    let Some(canonical_worktree) = real_worktree else {
        return CargoLookSplit {
            settled: directories.to_vec(),
            deferred: Vec::new(),
            settled_pre_read: Vec::new(),
            deferred_pre_read: Vec::new(),
        };
    };
    if !is_rooted_without_parent(request.destination)
        || has_manifest_above_worktree(canonical_worktree)
        || request.environment.cargo_build_environment_is_set
    {
        return CargoLookSplit {
            settled: directories.to_vec(),
            deferred: Vec::new(),
            settled_pre_read: Vec::new(),
            deferred_pre_read: Vec::new(),
        };
    }
    let mut settled_directories: Vec<bool> = vec![false; directories.len()];
    let mut group_of_directory: Vec<usize> = vec![usize::MAX; directories.len()];
    let mut groups: Vec<CargoLookGroup> = Vec::new();
    for (index, directory) in directories.iter().enumerate() {
        if !directory_is_inside(directory.as_path(), request.destination, canonical_worktree) {
            settled_directories[index] = true;
            continue;
        }
        let Ok(configuration) = existing_configuration_files(directory.as_path()) else {
            settled_directories[index] = true;
            continue;
        };
        let mut found_group: Option<usize> = None;
        for (group_index, group) in groups.iter().enumerate() {
            if group.configuration == configuration {
                found_group = Some(group_index);
                break;
            }
        }
        if let Some(group_index) = found_group {
            group_of_directory[index] = group_index;
            continue;
        }
        group_of_directory[index] = groups.len();
        groups.push(CargoLookGroup {
            configuration,
            probe: directory.clone(),
        });
    }
    let mut probes: Vec<PathBuf> = Vec::with_capacity(groups.len());
    for group in &groups {
        probes.push(group.probe.clone());
    }
    let listed: Arc<[PathBuf]> = Arc::from(probes.as_slice());
    let outcomes: Vec<Result<Result<Workspace, WorkspaceReadFailure>, String>> =
        map_concurrent_awaiting(
            listed,
            request.environment.workers,
            Arc::new(ProbeLabel),
            Arc::new(ReadWorkspaceJob {
                tool: tool.clone(),
                steps: steps.clone(),
                the_program: Arc::clone(the_program),
            }),
        )
        .await;
    let mut group_is_deferred: Vec<bool> = vec![false; groups.len()];
    let mut settled_pre_read: Vec<(PathBuf, Result<Workspace, WorkspaceReadFailure>)> = Vec::new();
    let mut deferred_pre_read: Vec<(PathBuf, Result<Workspace, WorkspaceReadFailure>)> = Vec::new();
    let mut answers_in_order = outcomes.into_iter();
    for (group_index, group) in groups.iter().enumerate() {
        let read: Result<Workspace, WorkspaceReadFailure> = match answers_in_order.next() {
            Some(Ok(inner)) => inner,
            Some(Err(reason)) => Err(WorkspaceReadFailure {
                reported: reason,
                cargo_failure: None,
            }),
            None => Err(WorkspaceReadFailure {
                reported: format!("the Cargo look of {} gave no result", group.probe.display()),
                cargo_failure: None,
            }),
        };
        let deferred: bool = match &read {
            Ok(workspace) => {
                workspace_root_is_inside(workspace.root.as_path(), canonical_worktree)
                    && build_directory_is_outside(
                        workspace.build_directory.as_path(),
                        request.destination,
                        canonical_worktree,
                    )
            }
            Err(_) => false,
        };
        group_is_deferred[group_index] = deferred;
        if deferred {
            deferred_pre_read.push((group.probe.clone(), read));
        } else {
            settled_pre_read.push((group.probe.clone(), read));
        }
    }
    let mut split: CargoLookSplit = CargoLookSplit {
        settled: Vec::new(),
        deferred: Vec::new(),
        settled_pre_read,
        deferred_pre_read,
    };
    for (index, directory) in directories.iter().enumerate() {
        if settled_directories[index] || !group_is_deferred[group_of_directory[index]] {
            split.settled.push(directory.clone());
        } else {
            split.deferred.push(directory.clone());
        }
    }
    return split;
}

/// What:
///  The job of repairing one Cargo workspace,
/// timed as the step `cargoRepairWorkspace`.
/// Why:
///   Same as `ReadWorkspaceJob`:
/// what the repair reads is owned,
/// so the task may outlive the caller's borrows,
/// and its step's time goes into the repair's one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RepairWorkspaceJob implements ConcurrentAwaitingWork<Workspace, Done> {}
/// ```
pub(super) struct RepairWorkspaceJob {
    /// The Cargo program and the bounds of its runs.
    pub(super) tool: CargoTool,
    /// The real path of the new worktree.
    pub(super) destination_root: PathBuf,
    /// The checkout the build state is carried from.
    pub(super) source: PathBuf,
    /// The Git directory the lock bytes a clean displaces are kept in,
    /// or nothing when no Git directory is known,
    /// in which case a lock the clean changed is left as it is found.
    pub(super) kept_in: Option<PathBuf>,
    /// The repair's step list,
    /// shared with every other lane of it.
    pub(super) steps: StepTimesMeasured,
    /// The one exclusive,
    /// synced write the program handed the repair.
    pub(super) write: ExclusiveWrite,
    /// The program's own encoder,
    /// which names each workspace's own copies directory.
    pub(super) encoded_name_of_a_path: EncodedNameOfAPath,
    /// The program's own part,
    /// whose wait pauses this repair while a removal holds the worktree's record.
    pub(super) the_program: Arc<dyn TheProgramsOwnPartOfARepair>,
}

impl ConcurrentAwaitingWork<Workspace, Done> for RepairWorkspaceJob {
    fn run<'a>(
        &'a self,
        workspace: &'a Workspace,
    ) -> Pin<Box<dyn Future<Output = Done> + Send + 'a>> {
        return Box::pin(async move {
            self.the_program.before_a_workspace_work().await;
            let began: Instant = Instant::now();
            let done: Done = repair_workspace_awaiting(
                &self.tool,
                workspace,
                self.destination_root.as_path(),
                self.source.as_path(),
                self.kept_in.as_deref(),
                self.encoded_name_of_a_path,
                &self.steps,
                self.write,
            )
            .await;
            self.steps.note("cargoRepairWorkspace", began.elapsed());
            return done;
        });
    }
}

/// What the preparation of a Cargo repair reads:
/// the search path,
/// the worktree,
/// and the directory the command was started in,
/// as the path it read or as the operating system's own words for why there is none.
/// Why:
///   The lookup and the resolve are one job of the pool,
/// so they travel as one state and may be taken again where no thread can start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePreparation = [string | undefined, string, string | Error];
/// ```
type ThePreparation = (Option<OsString>, PathBuf, Result<PathBuf, String>);

/// What:
///  The Cargo program the search path resolves,
/// and the worktree's real path.
/// Why:
///   Both faces of the repair need the program and the real path,
/// and reading the search path and resolving a link are storage work,
///  so they run as a job of the pool.
///  The directory the command was started in is handed on as the value it was read into,
///  so a relative entry of the search path names a directory of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lookForTheProgram = ([searchPath, destination, start]) => [findProgram('cargo', searchPath, start), canonicalize(destination)];
/// ```
pub(super) fn look_for_the_program(
    (search_path, destination, start): ThePreparation
) -> (Option<PathBuf>, Result<PathBuf, std::io::Error>) {
    return (
        find_program(PROGRAM, search_path.as_deref(), &start),
        std::fs::canonicalize(destination.as_path()),
    );
}
