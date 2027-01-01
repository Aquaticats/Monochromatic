//! Run the captured repository cases through the same command implementation as the live suite.
//! The fixture has its own deadline because these cases run without the scenario watchdog.

use git_policy_cli_e2e::concurrent_live_repository::LiveRepositoryCommands;
/// On timeout,
/// settle the process groups belonging to this nextest process.
use git_policy_cli_e2e::concurrent_process::{
    ProcessOutcome,
    kill_active_groups,
};
/// Repository setup and the actual command implementation.
use git_policy_cli_e2e::concurrent_repository_command::{
    RepositoryCommand,
    RepositoryCommandRunner,
};
/// The repository command interface returns asynchronous results in a fixed location.
use std::future::Future;
use std::pin::Pin;
/// The fixture's deadline is measured in elapsed time.
use std::time::Duration;

/// What:
///  Wait ceiling for one fixture command.
/// Why:
///  Nextest's suite slow timeout is sixty seconds and fixture commands answer in milliseconds,
///  so thirty seconds bounds a hung child before the suite watchdog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_COMMAND_CEILING = 30_000;
/// ```
const FIXTURE_COMMAND_CEILING: Duration = Duration::from_secs(30);

/// What:
/// Apply the fixture deadline to the scenario command runner.
/// Why:
/// A blocked setup must release its children before reporting the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await runWithDeadline(() => commands.run(request), stopGroups);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct DisposableCommandHarness;

/// Adapt only the deadline.
/// Argument handling and process outcomes belong to the runner.
impl RepositoryCommandRunner for DisposableCommandHarness {
    /// The deadline covers the entire command,
    /// including draining both pipes.
    fn run<'a>(
        &'a self,
        command: &'a RepositoryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ProcessOutcome, String>> + Send + 'a>> {
        return Box::pin(async move {
            let pending = LiveRepositoryCommands.run(command);
            if let Ok(outcome) = tokio::time::timeout(FIXTURE_COMMAND_CEILING, pending).await {
                return outcome;
            }
            let cleanup = kill_active_groups();
            return Err(format!(
                "{} exceeded the fixture deadline of {FIXTURE_COMMAND_CEILING:?}. Process group cleanup returned {cleanup:?}",
                command.program.display()
            ));
        });
    }
}
