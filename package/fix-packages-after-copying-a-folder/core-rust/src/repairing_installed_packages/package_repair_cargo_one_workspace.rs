//! What:
//!  The repair of one Cargo workspace of a new worktree:
//! plan what its build state needs,
//! and clean the worktree's own crates here,
//! with every wait awaited on the runtime.
//! Why:
//!  Each workspace's state is in a directory of its own,
//! so one workspace is one item of the repair's ordered run,
//! and the Cargo program and the two bounds of its runs are the values an item owns.
//! A workspace whose build directory holds state the copy carried is cleaned here,
//! so a build cannot be overtaken by a later clean;
//! a worktree whose build directory the copy did not carry needs no clean.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CargoTool = { program: string; limits: { windowMs: number; ceilingMs: number } };
//! type Done = { kind: 'skipped' } | { kind: 'cleaned'; said?: string } | { kind: 'failed'; finding: Finding };
//! async function repairWorkspaceAwaiting(tool: CargoTool, workspace: Workspace, destinationRoot: string, source: string, keptIn: string | undefined, encode: EncodedNameOfAPath, steps: StepTimesMeasured, write: ExclusiveWrite): Promise<Done>;
//! ```

/// Import the plan of what a workspace's build state needs and the facts it is made from.
use crate::repairing_installed_packages::package_repair_cargo_build_state_plan::{
    BuildStatePlan,
    StateFacts,
    plan_build_state,
};
/// Import a Cargo workspace and the reading of one.
use crate::repairing_installed_packages::package_repair_cargo_workspaces::{
    MANIFEST,
    Workspace,
    WorkspaceReadFailure,
    read_workspace_failure_awaiting,
};
use crate::repairing_installed_packages::package_repair_command::run_tool_awaiting;
/// Import what a repair reports and the words of a ceiling it reached.
use crate::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
};
/// Import the steps one repair measures,
/// which its caller records in the add's timing record.
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the check that a directory a repair deletes from is inside the worktree it serves.
use crate::repairing_installed_packages::package_repair_touches_only_its_own_worktree::is_inside_the_worktree;
/// Import the reading of `Cargo.lock` and the restore of its checked-out bytes,
/// the write the program handed the repair,
/// which that restore makes its copies with,
/// and the directory those copies stand in.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::cargo_lock::{
    read_lock,
    restore_lock,
};
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::cargo_lock_keeping_the_bytes::ExclusiveWrite;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::cargo_lock_names::{
    EncodedNameOfAPath,
    LOCK_FILE,
    copies_directory,
};
/// Import the clean's arguments and the command a person runs instead.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::clean_arguments::{
    clean_arguments,
    manual_command,
};
/// Import the command one tool run is given,
/// its bounds and how it ended.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::{
    ToolCommand,
    ToolEnd,
    ToolLimits,
    ToolRun,
};
/// Import the borrowed and owned filesystem paths a repair names.
use std::path::{
    Path,
    PathBuf,
};
/// Import the clock that times the two tool steps.
use std::time::Instant;

/// Tag used for diagnostics from this module.
pub(super) const TAG: &str = "packageRepairCargo";
/// What the Cargo program and the bounds every one of its runs takes:
/// found once,
/// and owned by the tasks that start it.
/// Why:
///   The repair's items are tasks of the runtime,
/// which must own what they read;
/// the program is one path and the two bounds are copied values,
/// so each item holds them without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CargoTool = { program: string; limits: { windowMs: number; ceilingMs: number } };
/// ```
#[derive(Clone)]
pub struct CargoTool {
    /// The Cargo program found on the person's search path.
    pub program: PathBuf,
    /// The quiet window and the ceiling of one run.
    pub limits: ToolLimits,
}

/// What a repair of one workspace did.
pub enum Done {
    /// Nothing was needed;
    /// the text says why.
    Skipped,
    /// The members were cleaned at the add's own location,
    /// and the build directory they were cleaned in was the worktree's;
    /// the line is what the person reads about the lock bytes the clean displaced,
    /// if any.
    Cleaned(Option<String>),
    /// The workspace could not be repaired.
    Failed(Finding),
}

/// What:
///  Repair one workspace:
/// plan,
/// clean what is already here,
/// with every wait awaited on the runtime.
/// Why:
///   Each workspace's state is in a directory of its own,
/// so workspaces never touch each other's,
/// and the tool run is a wait a task cannot block on.
/// A workspace whose build directory holds state the copy carried is cleaned here and nowhere later:
/// Cargo would treat the copied artifacts of the worktree's own crates as fresh,
/// so a clean that ran after the add returned could be overtaken by a build that then reused them.
/// The Git program copies no Cargo build folder:
/// `cargo-shadow` fills a package's build folder from the main checkout at its first build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repairWorkspace(tool: CargoTool, workspace: Workspace, destinationRoot: string, source: string, keptIn: string | undefined, encode: EncodedNameOfAPath, write: ExclusiveWrite): Promise<Done>;
/// ```
pub async fn repair_workspace_awaiting(
    tool: &CargoTool,
    workspace: &Workspace,
    destination_root: &Path,
    source: &Path,
    kept_in: Option<&Path>,
    encode: EncodedNameOfAPath,
    steps: &StepTimesMeasured,
    write: ExclusiveWrite,
) -> Done {
    let manual: String = manual_command(workspace.root.as_path(), workspace.members.as_slice());
    let Ok(relative) = workspace.root.strip_prefix(destination_root) else {
        tracing::debug!(
            tag = TAG,
            message = format!(
                "{} lies outside {} and is left alone",
                workspace.root.display(),
                destination_root.display()
            )
            .as_str(),
        );
        return Done::Skipped;
    };
    let source_workspace: PathBuf = source.join(relative);
    let source_has_the_workspace: bool = source_workspace.join(MANIFEST).is_file();
    let destination_build_exists: bool = workspace.build_directory.exists();
    let facts: StateFacts = StateFacts {
        source_has_the_workspace,
        destination_build_exists,
        destination_build_is_inside: is_inside_the_worktree(
            destination_root,
            workspace.build_directory.as_path(),
        ),
        destination_target_is_inside: is_inside_the_worktree(
            destination_root,
            workspace.target_directory.as_path(),
        ),
    };
    let plan: BuildStatePlan = plan_build_state(workspace, destination_root, &facts);
    tracing::debug!(
        tag = TAG,
        message = format!("{}: {plan:?}", workspace.root.display()).as_str(),
    );
    match &plan {
        BuildStatePlan::Nothing(_) => return Done::Skipped,
        BuildStatePlan::Clean => {}
    }
    let command: ToolCommand = ToolCommand {
        arguments: clean_arguments(workspace.members.as_slice()),
        directory: workspace.root.clone(),
        set: Vec::new(),
    };
    let lock_before: Option<Vec<u8>> = read_lock(workspace.root.as_path());
    let run: ToolRun = timed_clean_awaiting(tool, &command, steps).await;
    // The bytes the clean displaced are kept before the checked-out lock comes back, and the line says where they are
    //  (`package_repair_cargo_lock.rs`). The copies directory is this workspace's own lock named by the program's encoder,
    //  so the library builds no such name itself.
    let lock: PathBuf = workspace.root.join(LOCK_FILE);
    let copies: Option<PathBuf> = kept_in.map(|git_directory| {
        return copies_directory(git_directory, encode(lock.as_path()).as_str());
    });
    let displaced: Option<String> = restore_lock(
        workspace.root.as_path(),
        lock_before.as_deref(),
        copies.as_deref(),
        write,
    );
    return match run.end {
        ToolEnd::Succeeded => Done::Cleaned(displaced),
        ToolEnd::Failed(reason) => workspace_failed(manual.as_str(), reason),
        ToolEnd::TimedOut => workspace_failed(
            manual.as_str(),
            String::from("it showed no sign of work for the quiet window and was stopped"),
        ),
        ToolEnd::CeilingReached(ceiling) => workspace_failed(
            manual.as_str(),
            crate::repairing_installed_packages::package_repair_report::ceiling_reason(
                crate::repairing_installed_packages::package_repair_report::Tool::Cargo,
                ceiling,
            ),
        ),
    };
}

/// What:
///  The finding of a workspace whose repair failed:
/// the reason,
/// and the command the person can run instead.
/// Why:
///   Every failing step of `repair_workspace` ends the same way,
/// and a named function stands where a closure that built this result stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workspaceFailed = (manual: string, reason: string) => ({ kind: 'Failed', reason, runInstead: manual });
/// ```
fn workspace_failed(
    manual: &str,
    reason: String,
) -> Done {
    return Done::Failed(Finding {
        tool: Tool::Cargo,
        outcome: Outcome::Failed {
            reason,
            run_instead: manual.to_owned(),
        },
        note: None,
    });
}

/// What:
///  Read one workspace with `cargo metadata`,
/// timed as the step `name`.
/// Why:
///   The repair's list of steps sums the work of its tasks by name,
/// and its caller's record keeps each of them;
/// the call runs in place between the clock reading and the note of its time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = Date.now();
/// const workspace = await readWorkspaceAwaiting(cargo, directory, limits);
/// steps.note(name, Date.now() - began);
/// ```
pub(super) async fn timed_read_workspace_failure_awaiting(
    name: &str,
    tool: &CargoTool,
    directory: &Path,
    steps: &StepTimesMeasured,
) -> Result<Workspace, WorkspaceReadFailure> {
    let began: Instant = Instant::now();
    let read: Result<Workspace, WorkspaceReadFailure> =
        read_workspace_failure_awaiting(tool.program.as_path(), directory, tool.limits).await;
    steps.note(name, began.elapsed());
    return read;
}

/// What:
///  Run `cargo clean` with the repair's step `cargoClean`.
/// Why:
///   Same as `timed_read_workspace_awaiting`:
/// the call runs in place between the clock reading and the note of its time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = Date.now();
/// const run = await runToolAwaiting(cargo, command, limits);
/// steps.note('cargoClean', Date.now() - began);
/// ```
async fn timed_clean_awaiting(
    tool: &CargoTool,
    command: &ToolCommand,
    steps: &StepTimesMeasured,
) -> ToolRun {
    let began: Instant = Instant::now();
    let run: ToolRun = run_tool_awaiting(tool.program.as_path(), command, tool.limits).await;
    steps.note("cargoClean", began.elapsed());
    return run;
}
