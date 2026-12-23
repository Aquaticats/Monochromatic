//! Connect the concurrent suite's repository to its worker,
//! process and service implementations.
//!
//! A scenario uses one checkout and one private service.
//! In particular,
//! the repository's direct Git environment and the wrapper environment must stay distinct.

/// Use the scenario's process runner so that cancellation sees setup commands too.
use crate::concurrent_process::{
    CommandSpec,
    ProcessOutcome,
    run_process,
};
/// The repository requests a command without providing any stdin.
use crate::concurrent_repository_command::{
    RepositoryCommand,
    RepositoryCommandRunner,
};
/// The checkout owns every path the worker uses.
use crate::concurrent_repository_model::{
    ScenarioRepository,
    ScenarioServiceBinding,
};
/// The live service and the worker view of this same checkout.
use crate::concurrent_service::ScenarioService;
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// Borrowed environment entries and filesystem paths stay unchanged.
use std::collections::BTreeMap;
use std::path::Path;
/// A boxed future gives the runner traits a single return type for asynchronous work.
use std::future::Future;
use std::pin::Pin;

/// What:
/// Use the same process tracker for setup and the live scenario.
/// Why:
/// A timeout between a local push and the first worker still needs to stop that push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commands = { run: ({ program, ...rest }) => runProcess({ command: program, ...rest }) };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct LiveRepositoryCommands;

/// The process owns its inputs while it is running,
/// even if its caller stops waiting.
impl RepositoryCommandRunner for LiveRepositoryCommands {
    /// Forward arguments as separate words with only the environment supplied by the scenario.
    fn run<'a>(
        &'a self,
        command: &'a RepositoryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ProcessOutcome, String>> + Send + 'a>> {
        // Box::pin holds the command in place until its asynchronous output is available.
        return Box::pin(run_process(CommandSpec {
            command: command.program.clone(),
            args: command.args.clone(),
            cwd: command.cwd.clone(),
            env: command.env.clone(),
            input: None,
        }));
    }
}

/// What:
/// Bind the actual private service to the Git directory selected during setup.
/// Why:
/// A linked checkout has its own Git directory.
/// Binding the main one would observe a different session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binder = { bind: gitDir => service.bind({ gitDir }) };
/// ```
impl ScenarioServiceBinding for ScenarioService {
    /// Use the service's own readiness check,
    /// including its startup failures.
    fn bind<'a>(
        &'a self,
        git_dir: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        return Box::pin(ScenarioService::bind(self, git_dir));
    }
}

/// What:
/// A worker borrows the checkout and the exact programs installed in its private folder.
/// Why:
/// Reconstructing those values would lose the linked branch or a per-scenario environment setting.
///
/// In TS the repository already satisfies the worker's interface structurally:
/// ```ts
/// const workerRepository: ConcurrentWorkerRepository = repository;
/// ```
impl ConcurrentWorkerRepository for ScenarioRepository {
    /// The working files,
    /// including a linked checkout when requested.
    fn worktree(&self) -> &Path {
        return &self.worktree;
    }

    /// The branch used to identify service claims.
    fn branch(&self) -> &str {
        return &self.branch;
    }

    /// Direct Git queries avoid running the command being observed.
    fn real_git(&self) -> &Path {
        return &self.real_git;
    }

    /// The environment for observing history independently of the wrapper.
    fn real_environment(&self) -> &BTreeMap<String, String> {
        return &self.real_env;
    }

    /// The environment that connects committing clients to this scenario's service.
    fn wrapper_environment(&self) -> &BTreeMap<String, String> {
        return &self.wrapper_env;
    }

    /// The editor held until the test releases it.
    fn editor_program(&self) -> &Path {
        return &self.editor_program;
    }

    /// The editor that marks two points in an interrupted commit.
    fn scripted_editor_program(&self) -> &Path {
        return &self.scripted_editor_program;
    }
}
