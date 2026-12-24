//! What:
//!  The adapter from the worker process boundary to repository commands and
//!  the typed seam for observing a wrapper's service connection.
//! Why:
//!  Trace seeding runs real Git commands through the injected worker process,
//!  while trace execution waits for a client connection before releasing a path claim.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // RepositoryCommandRunner over worker process, and waitForConnection seam
//! ```

/// Import the service connection wait result.
/// What:
///     `ConnectionWait` reports whether a wrapper connected,
///     settled first or timed out.
/// Why:
///     The seam returns the same result the existing client-connection observer returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectionWait = 'connected' | 'settled' | 'timeout';
/// ```
use crate::concurrent_leftovers_connection::ConnectionWait;
/// Import the shared process outcome record.
/// What:
///     `ProcessOutcome` holds exit code,
///     signal,
///     streams and duration.
/// Why:
///     Repository command results return this shared outcome type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessOutcome = { exitCode: number; signal?: string; stdout: string; stderr: string; durationMs: number };
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// Import the repository command record and runner trait.
/// What:
///     `RepositoryCommand` is one exact program call and `RepositoryCommandRunner` is the async boundary.
/// Why:
///     Trace seeding accepts a repository command runner,
///     so this adapter forwards its commands through the worker process trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommandSpec, runProcess } from './process-fixture.ts';
/// ```
use crate::concurrent_repository_command::{
    RepositoryCommand,
    RepositoryCommandRunner,
};
/// Import the worker process boundary and its handle traits.
/// What:
///     `ConcurrentWorkerProcess` starts commands,
///     `RunningWorkerProcess` settles them,
///     `ProcessSpec` is the exact command record and `WorkerFuture` is the boxed async result.
/// Why:
///     The adapter runs every trace seeding command through the existing worker process interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess, ProcessSpec, RunningWorkerProcess } from './worker-process';
/// ```
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// Import standard future pinning types.
/// What:
///     `Future` and `Pin` spell one pinned boxed future for the runner trait.
/// Why:
///     The repository command trait is object-safe through a pinned boxed future.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Future<T> = Promise<T>;
/// ```
use std::future::Future;
/// What:
/// `Pin` is the wrapper that fixes a value in place so a self-referential async future can be boxed;
/// its sibling a plain reference cannot guarantee the future stays put.
/// Why:
/// the runner trait returns a boxed pinned future so it can be held as a trait object.
use std::pin::Pin;

/// What:
///  Observe whether a running wrapper connected to its commit service or settled.
/// Why:
///  Trace path claims wait for the wrapper's preparation to end,
///  and a client can exit before the first socket lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForConnection(attempt.running)
/// ```
pub trait RunningConnectionWait: Send + Sync {
    /// What:
    ///  Wait for one running process to connect or settle.
    /// Why:
    ///  The trace executor calls this after starting an attempt and before releasing its captured claim.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await waitForConnection(running);
    /// ```
    fn wait_for_connection<'a>(
        &'a self,
        running: &'a dyn RunningWorkerProcess,
    ) -> WorkerFuture<'a, ConnectionWait>;
}

/// Worker IDs and settlement come from the same process used for queued commits.
impl RunningConnectionWait for crate::concurrent_live_queue::LiveQueue<'_> {
    /// Only a socket or the client's exit can release the trace claim before its deadline.
    fn wait_for_connection<'a>(
        &'a self,
        running: &'a dyn RunningWorkerProcess,
    ) -> WorkerFuture<'a, ConnectionWait> {
        return Box::pin(crate::concurrent_live_queue::worker_connection(running));
    }
}

/// What:
///  Adapt the worker process boundary to the repository command runner trait.
/// Why:
///  Trace seeding calls real Git through the shared seeded-repository helpers,
///  which accept a repository command runner rather than the worker process trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { run: async (spec) => (await startProcess(spec)).outcome }
/// ```
pub(crate) struct WorkerProcessCommands<'a> {
    /// The injected worker process boundary.
    pub(crate) process: &'a dyn ConcurrentWorkerProcess,
}

/// What:
///  Implementation of the repository command runner trait.
/// Why:
///  Each exact command becomes one worker `ProcessSpec` and settles to its recorded outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkerProcessCommands implements RepositoryCommandRunner { ... }
/// ```
impl RepositoryCommandRunner for WorkerProcessCommands<'_> {
    /// What:
    ///  Run one command through the worker process and return its settled outcome.
    /// Why:
    ///  The seeding step inspects exit code and output through the shared checked helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await (await startProcess({ command: command.program, args: command.args, cwd: command.cwd, env: command.env })).outcome;
    /// ```
    fn run<'a>(
        &'a self,
        command: &'a RepositoryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ProcessOutcome, String>> + Send + 'a>> {
        return Box::pin(async move {
            // What: Copy the exact command fields into one process specification.
            // Why: The worker process trait takes owned path and argument lists.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const spec = { command: command.program, args: command.args, cwd: command.cwd, env: command.env };
            // ```
            let spec = ProcessSpec {
                command: command.program.clone(),
                args: command.args.clone(),
                cwd: command.cwd.clone(),
                env: command.env.clone(),
            };
            // What: Start the process through the injected worker boundary.
            // Why: Process control and errors stay with the existing supervisor or stand-in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const running = await process.start(spec);
            // ```
            let running = self.process.start(&spec).await?;
            // What: Wait for settlement and hand back the recorded outcome.
            // Why: The repository command runner contract returns one settled outcome.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await running.settle();
            // ```
            return running.settle().await;
        });
    }
}
