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

use crate::repairing_installed_packages::package_repair_cargo_concurrent::ConcurrentAwaitingWork;
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::{
    CargoTool,
    Done,
    repair_workspace_awaiting,
    timed_read_workspace_failure_awaiting,
};
use crate::repairing_installed_packages::package_repair_cargo_workspaces::{
    Workspace,
    WorkspaceReadFailure,
    build_directory_is_outside,
};
use crate::repairing_installed_packages::package_repair_command_finding_the_program::find_program;
/// Import the steps one repair measures,
/// so each job writes its own step's time into the repair's one list.
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the program's own part of the repair,
/// which waits before a workspace's work when a removal needs the service to step aside.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
/// Import the type of the one exclusive,
/// synced write the program handed the repair,
/// and the type of its encoder of a path into a directory's name.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::cargo_lock_keeping_the_bytes::ExclusiveWrite;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::cargo_lock_names::EncodedNameOfAPath;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::clean_arguments::PROGRAM;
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
