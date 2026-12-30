//! What:
//!  Which manifest directories of a new worktree are settled before the add answers
//!  and which configuration groups are handed to the commit service.
//! Why:
//!  Cargo reads the same configuration files for every directory of one group,
//!  so one metadata answer decides the group's placement;
//!  a package Cargo refuses in both checkouts is passed over without settling its whole group,
//!  and a group is probed once per configuration with a package the file system does not already show broken in both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const split = await splitByTheCargoLookAwaiting({ request, tool, canonicalWorktree, directories, steps, theProgram });
//! ```

/// Import the concurrent runner and its panic label.
use crate::repairing_installed_packages::package_repair_cargo_concurrent::{
    ItemLabel,
    map_concurrent_awaiting,
};
/// Import the job that reads one workspace's metadata.
use crate::repairing_installed_packages::package_repair_cargo_jobs::ReadWorkspaceJob;
/// Import the Cargo program and its bounds.
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::CargoTool;
/// Import the source counterpart lookup and the manifest refusal check.
use crate::repairing_installed_packages::package_repair_cargo_source_failure::{
    source_directory_of_copy,
    source_manifest_refuses_the_same_way,
};
/// Import the workspace facts and the manifest name.
use crate::repairing_installed_packages::package_repair_cargo_workspaces::{
    MANIFEST,
    Workspace,
    WorkspaceReadFailure,
    build_directory_is_outside,
    directory_is_inside,
    is_rooted_without_parent,
    workspace_root_is_inside,
};
/// Import what a repair reads.
use crate::repairing_installed_packages::package_repair_request::RepairRequest;
/// Import the steps one repair measures.
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the program's own part of a repair.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
/// Import borrowed and owned paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared pointer the probe job takes.
use std::sync::Arc;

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
    /// Every manifest directory of the group,
    /// in their original order.
    members: Vec<PathBuf>,
    /// The directory of the group whose metadata read decides the group.
    probe: PathBuf,
    /// Whether every member was already shown broken in both checkouts.
    only_broken: bool,
    /// The members already asked as this group's probe.
    tried: Vec<PathBuf>,
    /// The probe results kept for the directory repair or the look that follows.
    pre_read: Vec<(PathBuf, Result<Workspace, WorkspaceReadFailure>)>,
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
///  `last` is the last folder looked into;
///  without it the search goes up to the root of the file system,
///  as Cargo's does.
pub(super) fn has_manifest_above_worktree(
    canonical_worktree: &Path,
    last: Option<&Path>,
) -> bool {
    for ancestor in canonical_worktree.ancestors().skip(1) {
        match std::fs::metadata(ancestor.join(MANIFEST).as_path()) {
            Ok(_) => return true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return true,
        }
        if last == Some(ancestor) {
            return false;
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
///  Whether the source counterpart of one copied manifest directory refuses the same way.
/// Why:
///  A package broken in both checkouts must not be chosen as its group's probe.
fn broken_in_both(
    directory: &Path,
    destination: &Path,
    source: &Path,
) -> bool {
    let Some(source_directory) = source_directory_of_copy(directory, destination, source) else {
        return false;
    };
    return source_manifest_refuses_the_same_way(directory, source_directory.as_path());
}

/// What:
///  The first member that is not shown broken in both checkouts,
///  or the first member when every one of them is.
/// Why:
///  The second value says whether every member was already shown broken in both,
///  so a failure there keeps the group settled as before.
fn first_probe_of(
    members: &[PathBuf],
    destination: &Path,
    source: &Path,
) -> (PathBuf, bool) {
    for member in members {
        if !broken_in_both(member.as_path(), destination, source) {
            return (member.clone(), false);
        }
    }
    let first: PathBuf = match members.first() {
        Some(member) => member.clone(),
        None => PathBuf::new(),
    };
    return (first, true);
}

/// What:
///  The next untried member of a group that the file system does not show broken in both checkouts.
/// Why:
///  A probe that failed the same way in the source is passed over and the group asks the next healthy candidate once.
fn next_probe_of(
    group: &CargoLookGroup,
    destination: &Path,
    source: &Path,
) -> Option<PathBuf> {
    for member in &group.members {
        if group.tried.contains(member) {
            continue;
        }
        if !broken_in_both(member.as_path(), destination, source) {
            return Some(member.clone());
        }
    }
    return None;
}

/// What:
///  Split the manifest directories into those settled before the answer and those whose whole group goes to the service.
/// Why:
///  One metadata question per group of shared Cargo configuration decides the group's placement;
///  an unreadable configuration look,
///  a link out of the worktree,
///  a root above the worktree,
///  a refusal or a path with `..` settles its group before the answer,
///  while a package that refuses in the source too is passed over and another member of its group is asked.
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
        || has_manifest_above_worktree(
            canonical_worktree,
            request
                .environment
                .last_folder_searched_for_a_manifest_above
                .as_deref(),
        )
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
            groups[group_index].members.push(directory.clone());
            group_of_directory[index] = group_index;
            continue;
        }
        group_of_directory[index] = groups.len();
        groups.push(CargoLookGroup {
            configuration,
            members: vec![directory.clone()],
            probe: PathBuf::new(),
            only_broken: false,
            tried: Vec::new(),
            pre_read: Vec::new(),
        });
    }
    for group in &mut groups {
        let (probe, only_broken): (PathBuf, bool) = first_probe_of(
            group.members.as_slice(),
            request.destination,
            request.source,
        );
        group.probe = probe.clone();
        group.only_broken = only_broken;
        group.tried.push(probe);
    }
    let mut group_is_deferred: Vec<bool> = vec![false; groups.len()];
    let mut pending: Vec<usize> = (0..groups.len()).collect();
    while !pending.is_empty() {
        let mut probes: Vec<PathBuf> = Vec::with_capacity(pending.len());
        for group_index in &pending {
            probes.push(groups[*group_index].probe.clone());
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
        let mut next: Vec<usize> = Vec::new();
        let mut answers_in_order = outcomes.into_iter();
        for group_index in pending {
            let read: Result<Workspace, WorkspaceReadFailure> = match answers_in_order.next() {
                Some(Ok(inner)) => inner,
                Some(Err(reason)) => Err(WorkspaceReadFailure {
                    reported: reason,
                    cargo_failure: None,
                }),
                None => Err(WorkspaceReadFailure {
                    reported: format!(
                        "the Cargo look of {} gave no result",
                        groups[group_index].probe.display()
                    ),
                    cargo_failure: None,
                }),
            };
            let probe: PathBuf = groups[group_index].probe.clone();
            let refused_from_source: bool = match &read {
                Err(failure)
                    if failure.cargo_failure.is_some() && !groups[group_index].only_broken =>
                {
                    broken_in_both(probe.as_path(), request.destination, request.source)
                }
                _ => false,
            };
            if refused_from_source {
                groups[group_index].pre_read.push((probe, read));
                match next_probe_of(&groups[group_index], request.destination, request.source) {
                    Some(next_probe) => {
                        groups[group_index].probe = next_probe.clone();
                        groups[group_index].tried.push(next_probe);
                        next.push(group_index);
                    }
                    None => {
                        group_is_deferred[group_index] = false;
                    }
                }
                continue;
            }
            let deferred: bool = match &read {
                Ok(workspace) => {
                    !groups[group_index].only_broken
                        && workspace_root_is_inside(workspace.root.as_path(), canonical_worktree)
                        && build_directory_is_outside(
                            workspace.build_directory.as_path(),
                            request.destination,
                            canonical_worktree,
                        )
                }
                Err(_) => false,
            };
            groups[group_index].pre_read.push((probe, read));
            group_is_deferred[group_index] = deferred;
        }
        pending = next;
    }
    let mut split: CargoLookSplit = CargoLookSplit {
        settled: Vec::new(),
        deferred: Vec::new(),
        settled_pre_read: Vec::new(),
        deferred_pre_read: Vec::new(),
    };
    for (index, group) in groups.into_iter().enumerate() {
        if group_is_deferred[index] {
            split.deferred_pre_read.extend(group.pre_read);
        } else {
            split.settled_pre_read.extend(group.pre_read);
        }
    }
    for (index, directory) in directories.iter().enumerate() {
        if settled_directories[index] || !group_is_deferred[group_of_directory[index]] {
            split.settled.push(directory.clone());
        } else {
            split.deferred.push(directory.clone());
        }
    }
    return split;
}
