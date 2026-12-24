//! What:
//!  Adapts the injected concurrent worker process to the repository command runner boundary.
//! Why:
//!  The amend workload helpers issue real-Git commands through `RepositoryCommandRunner`,
//!  while scenarios and tests supply one `ConcurrentWorkerProcess`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const runner = { run: async (command) => { const running = process.start(spec); return await running.outcome; } };
//! ```

/// Import the shared process outcome record.
/// What:
///     `ProcessOutcome` carries exit code,
///     signal,
///     streams and duration.
/// Why:
///     The repository runner returns the same settled outcome type the process uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './concurrent_report_ledger_model.ts';
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// Import the exact repository command record and its runner trait.
/// What:
///     `RepositoryCommand` and `RepositoryCommandRunner` are the real-Git command boundary.
/// Why:
///     The workload calls existing real-Git helpers through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryCommand, RepositoryCommandRunner } from './concurrent_repository_command.ts';
/// ```
use crate::concurrent_repository_command::{
    RepositoryCommand,
    RepositoryCommandRunner,
};
/// Import the injected process trait and its specification record.
/// What:
///     `ConcurrentWorkerProcess` and `ProcessSpec` start one exact child without a shell.
/// Why:
///     The adapter keeps every command on the caller's process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess, ProcessSpec } from './concurrent_worker_process.ts';
/// ```
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
};
/// Import the standard future and pinning types.
/// What:
///     `Future` and `Pin<Box<_>>` let the runner trait return an object-safe future.
/// Why:
///     The trait method borrows the process and command for the whole async call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<ProcessOutcome>
/// ```
use std::future::Future;
/// What:
///  `Pin` fixes a value at its address in memory,
///  so a future holding a borrowed reference can be polled without moving it.
///  Its sibling `Box` alone moves the value when it is moved,
///  which a self-referencing future cannot survive.
/// Why:
///  `Pin<Box<...>>` lets the runner trait below return an object-safe future that
///  borrows the process and command for the whole async call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS engines move their promises freely; Rust needs Pin for this.
/// ```
use std::pin::Pin;

/// What:
///  A repository command runner backed by one injected concurrent worker process.
/// Why:
///  The amend workload helpers accept a repository runner while the public scenario entry receives a process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessRepositoryRunner = { process: ConcurrentWorkerProcess };
/// ```
pub struct WorkloadRepositoryRunner<'a> {
    /// The process boundary every command starts through.
    process: &'a dyn ConcurrentWorkerProcess,
}

/// Construction and runner behavior for the injected process adapter.
impl<'a> WorkloadRepositoryRunner<'a> {
    /// What:
    ///  Borrow one process boundary as a repository command runner.
    /// Why:
    ///  Workloads build the adapter beside the process they already received.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new WorkloadRepositoryRunner(process)
    /// ```
    pub fn new(process: &'a dyn ConcurrentWorkerProcess) -> Self {
        // What: Store the borrowed process reference in the adapter.
        // Why: The adapter lives only for the workload call that owns the process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { process };
        // ```
        return Self {
            process,
        };
    }
}

/// What:
///  Run one exact repository command through the injected process boundary.
/// Why:
///  Existing real-Git helpers use this trait for setup and observation commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repositoryCommandRunner.run(command): Promise<ProcessOutcome>
/// ```
impl<'a> RepositoryCommandRunner for WorkloadRepositoryRunner<'a> {
    /// What:
    ///  Start the command and await its settled outcome.
    /// Why:
    ///  The repository helper only needs the settled exit and streams.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const running = await process.start(spec); return await running.outcome;
    /// ```
    fn run<'b>(
        &'b self,
        command: &'b RepositoryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ProcessOutcome, String>> + Send + 'b>> {
        // What: Borrow the process boundary outside the async block.
        // Why: The returned future must own only borrows that live as long as the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const process = this.process;
        // ```
        let process: &'b dyn ConcurrentWorkerProcess = self.process;
        return Box::pin(async move {
            // What: Build the process specification from the repository command.
            // Why: The process boundary starts programs from exact typed fields.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const spec = { command: command.program, args: command.args, cwd: command.cwd, env: command.env };
            // ```
            let spec: ProcessSpec = ProcessSpec {
                command: command.program.clone(),
                args: command.args.clone(),
                cwd: command.cwd.clone(),
                env: command.env.clone(),
            };
            // What: Start the command through the injected process boundary.
            // Why: A refused start keeps its exact error text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const running = await process.start(spec);
            // ```
            let running = process.start(&spec).await?;
            // What: Await settlement and return the outcome record.
            // Why: The real-Git helper inspects exit code and streams.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await running.outcome;
            // ```
            return running.settle().await;
        });
    }
}
