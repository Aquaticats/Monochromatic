//! What:
//!  The typed metadata the concurrent worker fixtures read from a scenario repository.
//! Why:
//!  The worker needs only the worktree path,
//!  branch,
//!  real Git program and environments,
//!  and the two installed editor program paths;
//!  a caller supplies these through this trait instead of a parallel scenario model.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ScenarioRepository = Pick<...> // worktree, branch, realGit, realEnv, wrapperEnv, editorProgram, scriptedEditorProgram
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::collections::BTreeMap;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::path::Path;

/// What:
///  The repository metadata a worker invocation reads.
/// Why:
///  Scenario and fixture code can implement this trait over its own repository record,
///  so this module never depends on a concurrently written sibling model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WorkerRepository {
///   worktree: string; branch: string; realGit: string;
///   realEnv: NodeJS.ProcessEnv; wrapperEnv: NodeJS.ProcessEnv;
///   editorProgram: string; scriptedEditorProgram: string;
/// }
/// ```
pub trait ConcurrentWorkerRepository: Send + Sync {
    /// The scenario worktree directory.
    fn worktree(&self) -> &Path;

    /// The branch `HEAD` is expected to name.
    fn branch(&self) -> &str;

    /// The real Git executable path or PATH name.
    fn real_git(&self) -> &Path;

    /// The complete environment real Git runs with.
    fn real_environment(&self) -> &BTreeMap<String, String>;

    /// The complete environment wrapper Git runs with.
    fn wrapper_environment(&self) -> &BTreeMap<String, String>;

    /// The ordinary real-Git editor program path.
    fn editor_program(&self) -> &Path;

    /// The suite's scripted editor program path.
    fn scripted_editor_program(&self) -> &Path;
}

/// What:
///  Build the process specification for one real-Git command.
/// Why:
///  Head reads and index reads share the same command,
///  working directory and complete environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { command: repository.realGit, args, cwd: repository.worktree, env: repository.realEnv };
/// ```
pub(crate) fn real_git_spec(
    repository: &dyn ConcurrentWorkerRepository,
    args: &[&str],
) -> ProcessSpec {
    let mut owned_arguments: Vec<String> = Vec::with_capacity(args.len());
    for word in args {
        owned_arguments.push((*word).to_owned());
    }
    return ProcessSpec {
        command: repository.real_git().to_path_buf(),
        args: owned_arguments,
        cwd: repository.worktree().to_path_buf(),
        env: repository.real_environment().clone(),
    };
}

/// What:
///  Run one real-Git command that must succeed and return its standard output text.
/// Why:
///  The worker reads `HEAD` and the stage-zero entry through this checked route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// realGit({ repository, args });
/// ```
pub(crate) async fn real_git_output(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    args: &[&str],
) -> Result<String, String> {
    let spec: ProcessSpec = real_git_spec(repository, args);
    return process.checked_output(&spec).await;
}
