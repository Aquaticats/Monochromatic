//! What:
//!  The Cargo workspaces of a new worktree:
//! what `cargo metadata --no-deps` says about one,
//! and the order and uniqueness of the workspaces found.
//! Why:
//!  `package_repair_cargo.rs` decides what each workspace's build state needs and stays under the file-size limit;
//! the discovery of workspaces needs nothing from it,
//! so it lives in a file of its own that the repair imports.
//!  The directories of the tracked manifests are the caller's to list,
//! and it hands them in
//!  (`the_git_facts_a_package_repair_is_given.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const workspaces = distinctWorkspaces(await Promise.all(manifestDirectories.map(readWorkspace)));
//! ```

/// Entering the runtime,
/// for the synchronous face beside each awaited one.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use crate::repairing_installed_packages::package_repair_command::run_tool_awaiting;
/// The tool runner and its result words,
/// for the face that awaits and the one that enters the runtime.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::{
    ToolCommand,
    ToolEnd,
    ToolLimits,
    ToolRun,
};
/// `OsString` is owned operating-system text.
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  Whether a path component climbs out of its parent.
/// Why:
///  `..` resolves after symbolic links in the kernel,
///  so this file does not resolve it lexically.
fn is_parent_component(component: Component<'_>) -> bool {
    return matches!(component, Component::ParentDir);
}

/// What:
///  Whether a path comes from the root,
///  with no component that climbs out of its parent.
/// Why:
///  A relative path or a `..` component is not a path this file resolves lexically,
///  because the kernel resolves `..` after links.
pub(super) fn is_rooted_without_parent(path: &Path) -> bool {
    return path.is_absolute() && !path.components().any(is_parent_component);
}

/// What:
///  Whether a manifest directory lies inside the worktree once links are followed.
/// Why:
///  A link that leaves the worktree gives a workspace root outside it,
///  so such a directory is settled instead of grouped with the worktree's own.
pub(super) fn directory_is_inside(
    directory: &Path,
    worktree_root: &Path,
    canonical_worktree: &Path,
) -> bool {
    if !is_rooted_without_parent(directory) || !directory.starts_with(worktree_root) {
        return false;
    }
    let Ok(real_directory) = std::fs::canonicalize(directory) else {
        return false;
    };
    return real_directory.starts_with(canonical_worktree);
}

/// What:
///  Whether one workspace's root is provably inside the worktree once links are followed.
/// Why:
///  A root above the worktree makes a template relative to the workspace root depend on where the workspace stands,
///  so its group is settled instead of deferred.
pub(super) fn workspace_root_is_inside(
    workspace_root: &Path,
    canonical_worktree: &Path,
) -> bool {
    if !is_rooted_without_parent(workspace_root) {
        return false;
    }
    let Ok(real_workspace_root) = std::fs::canonicalize(workspace_root) else {
        return false;
    };
    return real_workspace_root.starts_with(canonical_worktree);
}

/// What:
///  Whether a Cargo answer's build directory lies provably outside the worktree once links are followed.
/// Why:
///  Only a path with no `..`,
///  lexically outside and resolving outside is deferred;
///  every other shape answers false,
///  which settles its group before the answer.
pub(super) fn build_directory_is_outside(
    build_directory: &Path,
    worktree_root: &Path,
    canonical_worktree: &Path,
) -> bool {
    if !is_rooted_without_parent(build_directory) {
        return false;
    }
    if build_directory.starts_with(worktree_root) || build_directory.starts_with(canonical_worktree)
    {
        return false;
    }
    match std::fs::canonicalize(build_directory) {
        Ok(real) => {
            return !real.starts_with(canonical_worktree) && !real.starts_with(worktree_root);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return false,
    }
    let mut existing: &Path = build_directory;
    let mut missing: Vec<std::ffi::OsString> = Vec::new();
    loop {
        match std::fs::canonicalize(existing) {
            Ok(real) => {
                let mut full: PathBuf = real;
                for part in missing.iter().rev() {
                    full.push(part);
                }
                return !full.starts_with(canonical_worktree) && !full.starts_with(worktree_root);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let Some(name) = existing.file_name() else {
                    return false;
                };
                missing.push(name.to_os_string());
                let Some(parent) = existing.parent() else {
                    return false;
                };
                existing = parent;
            }
            Err(_) => return false,
        }
    }
}

/// The manifest file that makes a directory a Cargo package or workspace root.
pub const MANIFEST: &str = "Cargo.toml";

/// Order two workspaces by their root directory.
/// `sort_by` takes this function by path;
/// the sort stays stable.
fn compare_by_root(
    left: &Workspace,
    right: &Workspace,
) -> std::cmp::Ordering {
    return left.root.cmp(&right.root);
}

/// Whether two workspaces have the same root.
/// `dedup_by` hands the later one first,
/// and drops it when this is true.
fn same_root(
    later: &mut Workspace,
    earlier: &mut Workspace,
) -> bool {
    return later.root == earlier.root;
}

/// One text field of the metadata as a path;
/// nothing when the field is missing or is not text.
fn text_field(
    metadata: &serde_json::Value,
    key: &str,
) -> Option<PathBuf> {
    return metadata
        .get(key)
        .and_then(serde_json::Value::as_str)
        .map(PathBuf::from);
}

/// What:
///  One Cargo workspace as `cargo metadata --no-deps` describes it.
/// Why:
///   The root identifies the workspace,
/// the two directories say where its state lives,
/// and the members are what gets cleaned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Workspace = { root: string; buildDirectory: string; targetDirectory: string; members: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Workspace {
    /// The directory holding the workspace's root manifest.
    pub root: PathBuf,
    /// Where intermediate build state lives.
    pub build_directory: PathBuf,
    /// Where final outputs live.
    pub target_directory: PathBuf,
    /// The package names of the workspace members.
    pub members: Vec<String>,
}

/// What:
///  Why a `cargo metadata` read of one workspace could not answer.
/// Why:
///   The repair tells a package whose cargo metadata ran and failed apart from one whose read timed out or wrote
///   unreadable output,
///   because only the first asks whether the source checkout fails the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkspaceReadFailure = { reported: string; cargoFailure?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceReadFailure {
    /// The words the repair reports for this failed read,
    /// which name the directory and the run's end.
    pub reported: String,
    /// Cargo's own failure words when `cargo metadata` ended with a failure status,
    /// or nothing for a timeout,
    /// a ceiling,
    /// a refused start or output that could not be read.
    pub cargo_failure: Option<String>,
}

/// What:
///  Read the workspace out of `cargo metadata --no-deps --format-version 1` output.
/// Why:
///   Only these four facts are used,
/// and any other shape is an error that names what is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseMetadata(text: string): Workspace; // throws
/// ```
pub fn parse_metadata(text: &str) -> Result<Workspace, String> {
    let metadata: serde_json::Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Err(format!(
                "the output of cargo metadata is not JSON ({error})"
            ));
        }
    };
    let Some(root) = text_field(&metadata, "workspace_root") else {
        return Err(String::from("cargo metadata names no workspace_root"));
    };
    // A Cargo that predates `build-dir` keeps intermediate state in the target directory.
    let Some(target_directory) = text_field(&metadata, "target_directory") else {
        return Err(String::from("cargo metadata names no target_directory"));
    };
    let build_directory: PathBuf = match text_field(&metadata, "build_directory") {
        Some(directory) => directory,
        None => target_directory.clone(),
    };
    let Some(packages) = metadata
        .get("packages")
        .and_then(serde_json::Value::as_array)
    else {
        return Err(String::from("cargo metadata names no packages"));
    };
    let mut members: Vec<String> = Vec::new();
    for package in packages {
        if let Some(name) = package.get("name").and_then(serde_json::Value::as_str) {
            members.push(name.to_owned());
        }
    }
    return Ok(Workspace {
        root,
        build_directory,
        target_directory,
        members,
    });
}

/// What:
///  The workspaces once each,
/// in root order.
/// Why:
///   Cargo describes a workspace the same way from any of its members' manifests,
/// so several manifests of one workspace must not be repaired several times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function distinctWorkspaces(found: Workspace[]): Workspace[];
/// ```
pub fn distinct_workspaces(mut found: Vec<Workspace>) -> Vec<Workspace> {
    found.sort_by(compare_by_root);
    found.dedup_by(same_root);
    return found;
}

/// What:
///  `cargo metadata` in a directory,
/// with the tool awaited on the runtime,
/// as a workspace.
/// Why:
///   `--no-deps` resolves nothing,
/// so it needs no network and writes no lock;
/// `--locked` makes that a promise,
///  and a task of the runtime awaits the child rather than entering the runtime to block on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readWorkspaceAwaiting(cargo: string, directory: string, limit: number): Promise<Workspace>;
/// ```
pub async fn read_workspace_awaiting(
    cargo: &Path,
    directory: &Path,
    limit: ToolLimits,
) -> Result<Workspace, String> {
    return match read_workspace_failure_awaiting(cargo, directory, limit).await {
        Ok(workspace) => Ok(workspace),
        Err(failure) => Err(failure.reported),
    };
}

/// What:
///  `cargo metadata` in a directory,
///  with the tool awaited on the runtime,
///  and the failure kept apart so the repair sees whether cargo itself failed.
/// Why:
///   Only a cargo run that ended with a failure is asked the same question in the source checkout;
///   a timeout or unreadable output has no source words to compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readWorkspaceFailureAwaiting(cargo: string, directory: string, limit: ToolLimits): Promise<{ ok: true; workspace: Workspace } | { ok: false; failure: WorkspaceReadFailure }>;
/// ```
pub async fn read_workspace_failure_awaiting(
    cargo: &Path,
    directory: &Path,
    limit: ToolLimits,
) -> Result<Workspace, WorkspaceReadFailure> {
    let arguments: Vec<OsString> = [
        "metadata",
        "--locked",
        "--offline",
        "--no-deps",
        "--format-version",
        "1",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let command: ToolCommand = ToolCommand {
        arguments,
        directory: PathBuf::from(directory),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool_awaiting(cargo, &command, limit).await;
    return workspace_of_the_run(run, directory);
}

/// What:
///  `read_workspace` for a caller that is not a task of the runtime.
/// Why:
///   The callers of this face are the controls and the synchronous repair,
/// and both faces must read a run the same way;
/// from inside the runtime it refuses,
/// and `read_workspace_awaiting` is the face such a caller uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readWorkspace(cargo: string, directory: string, limit: number): Workspace;
/// ```
pub fn read_workspace(
    cargo: &Path,
    directory: &Path,
    limit: ToolLimits,
) -> Result<Workspace, String> {
    return match run_on_runtime(read_workspace_awaiting(cargo, directory, limit)) {
        Ok(read) => read,
        Err(refusal) => Err(format!(
            "cargo metadata in {} could not be run: {refusal}",
            directory.display()
        )),
    };
}

/// What:
///  What a finished `cargo metadata` run says about the workspace of `directory`.
/// Why:
///   Both faces of the read make the same answer of the same run,
/// so neither can parse a run the other refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workspaceOfTheRun = (run: ToolRun, directory: string) => { ... };
/// ```
fn workspace_of_the_run(
    run: ToolRun,
    directory: &Path,
) -> Result<Workspace, WorkspaceReadFailure> {
    return match run.end {
        ToolEnd::Succeeded if !run.notes.is_empty() => Err(WorkspaceReadFailure {
            reported: format!(
                "cargo metadata in {} wrote output that could not be taken whole ({}), so it was not read",
                directory.display(),
                run.notes.join("; ")
            ),
            cargo_failure: None,
        }),
        ToolEnd::Succeeded => {
            match parse_metadata(String::from_utf8_lossy(run.stdout.as_slice()).as_ref()) {
                Ok(workspace) => Ok(workspace),
                Err(reason) => Err(WorkspaceReadFailure {
                    reported: reason,
                    cargo_failure: None,
                }),
            }
        }
        ToolEnd::Failed(reason) => Err(WorkspaceReadFailure {
            reported: format!("cargo metadata in {} failed: {reason}", directory.display()),
            cargo_failure: Some(reason),
        }),
        ToolEnd::TimedOut => Err(WorkspaceReadFailure {
            reported: format!(
                "cargo metadata in {} showed no sign of work for the quiet window and was stopped",
                directory.display()
            ),
            cargo_failure: None,
        }),
        ToolEnd::CeilingReached(ceiling) => Err(WorkspaceReadFailure {
            reported: format!(
                "cargo metadata in {} ran for {} seconds, the longest the wrapper lets one repair tool run, and was stopped with its whole process group",
                directory.display(),
                ceiling.as_secs()
            ),
            cargo_failure: None,
        }),
    };
}
