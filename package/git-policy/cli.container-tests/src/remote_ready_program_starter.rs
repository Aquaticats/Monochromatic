//! The production machine operations start the build in a thread of this process.

/// Import the borrowed path type.
///
/// What:
///     `Path` is a borrowed filesystem path;
///     its sibling `PathBuf` is the owned one the thread takes.
/// Why:
///     The gate lends its worktree's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Folder = string;
/// ```
use std::path::Path;

/// Import the production machine operations.
use crate::remote_verdict_production_machine::SystemMachineOperations;
/// Import the trait and the thread that builds.
use crate::remote_ready_program_thread::{
    RunningProgramBuild,
    StartsProgramBuild,
    start_the_program_build_here,
};

/// The real build,
/// on this computer.
impl StartsProgramBuild for SystemMachineOperations {
    /// Start it in a thread.
    fn start_the_program_build(
        &self,
        root: &Path,
        checked_commit: Option<&str>,
    ) -> Box<dyn RunningProgramBuild> {
        return start_the_program_build_here(root.to_path_buf(), checked_commit.map(String::from));
    }
}
