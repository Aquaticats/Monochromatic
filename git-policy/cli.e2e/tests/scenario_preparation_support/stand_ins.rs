//! What:
//!  Recording command and process stand-ins for scenario preparation controls.
//! Why:
//!  Positive cases execute real Git and pin exact invocations while failure cases
//!  replay captured nonzero exits without depending on host wording.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recording stand-ins for the scenario setup process and repository boundaries
//! ```

/// Import the existing disposable command harness.
/// What:
///     `DisposableCommandHarness` runs exact Git commands through the shared supervisor.
/// Why:
///     The recording runner delegates real commands to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DisposableCommandHarness } from './disposable-command-harness.ts';
/// ```
use super::disposable_command_harness::DisposableCommandHarness;

/// Import the repository command record and runner trait.
/// What:
///     `RepositoryCommand` is one exact child command and `RepositoryCommandRunner` its async boundary.
/// Why:
///     Production real-Git helpers accept this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RepositoryCommand, RepositoryCommandRunner } from 'git-policy-cli-e2e';
/// ```
use git_policy_cli_e2e::concurrent_repository_command::{
    RepositoryCommand,
    RepositoryCommandRunner,
};

/// Import the process outcome model.
/// What:
///     `ProcessOutcome` holds exit code,
///     signal,
///     streams and duration.
/// Why:
///     Both stand-ins return this shared result record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_report_ledger_model::ProcessOutcome;

use super::records::{
    CapturedInvocation,
    normalized_command,
    normalized_process,
};
/// Import the worker process traits and spec record.
/// What:
///     `ProcessSpec`,
///     `ConcurrentWorkerProcess`,
///     `RunningWorkerProcess` and `WorkerFuture` describe the worker process boundary.
/// Why:
///     Partial staging starts its wrapper command through this boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommandSpec, RunningProcess } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
use git_policy_cli_e2e::concurrent_worker_supervised_process::SupervisedWorkerProcess;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::Mutex;

/// What:
///  A runner that records every repository command and delegates to the real harness.
/// Why:
///  Positive setup cases execute real Git and also compare exact command records.
pub struct RecordingRunner {
    /// Real command runner used for execution.
    inner: DisposableCommandHarness,
    /// Recorded commands in call order.
    commands: Mutex<Vec<RepositoryCommand>>,
}

impl RecordingRunner {
    /// What:
    ///  Build a runner with an empty command log.
    /// Why:
    ///  Each fixture case gets an independent log.
    pub fn new() -> Self {
        return Self {
            inner: DisposableCommandHarness,
            commands: Mutex::new(Vec::new()),
        };
    }

    /// What:
    ///  Return every recorded command normalized to the captured shape.
    /// Why:
    ///  Captured invocations compare args,
    ///  cwd and environment.
    pub fn normalized_invocations(
        &self,
        root: &Path,
    ) -> Vec<CapturedInvocation> {
        let guard = self
            .commands
            .lock()
            .expect("the recording runner command lock is healthy");
        let mut rows: Vec<CapturedInvocation> = Vec::with_capacity(guard.len());
        for command in guard.iter() {
            rows.push(normalized_command(root, command));
        }
        return rows;
    }
}

impl RepositoryCommandRunner for RecordingRunner {
    /// What:
    ///  Record one command and execute it through the disposable harness.
    /// Why:
    ///  The captured case pins every argument and environment while real Git runs.
    fn run<'a>(
        &'a self,
        command: &'a RepositoryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ProcessOutcome, String>> + Send + 'a>> {
        return Box::pin(async move {
            {
                let mut guard = self
                    .commands
                    .lock()
                    .expect("the recording runner command lock is healthy");
                guard.push(command.clone());
            }
            return self.inner.run(command).await;
        });
    }
}

/// What:
///  A runner that records commands and returns one captured failure outcome.
/// Why:
///  Rejected setup cases replay the captured Git failure without depending on host wording.
pub struct FixedOutcomeRunner {
    /// Captured outcome returned for every command.
    outcome: ProcessOutcome,
    /// Recorded commands in call order.
    commands: Mutex<Vec<RepositoryCommand>>,
}

impl FixedOutcomeRunner {
    /// What:
    ///  Build a runner with one fixed outcome.
    /// Why:
    ///  Rejection cases stop after the first failed command.
    pub fn new(outcome: ProcessOutcome) -> Self {
        return Self {
            outcome,
            commands: Mutex::new(Vec::new()),
        };
    }

    /// What:
    ///  Return every recorded command normalized to the captured shape.
    /// Why:
    ///  Rejected cases still pin the exact failing command and environment.
    pub fn normalized_invocations(
        &self,
        root: &Path,
    ) -> Vec<CapturedInvocation> {
        let guard = self
            .commands
            .lock()
            .expect("the fixed runner command lock is healthy");
        let mut rows: Vec<CapturedInvocation> = Vec::with_capacity(guard.len());
        for command in guard.iter() {
            rows.push(normalized_command(root, command));
        }
        return rows;
    }
}

impl RepositoryCommandRunner for FixedOutcomeRunner {
    /// What:
    ///  Record one command and return the configured outcome.
    /// Why:
    ///  The rejected case inspects the command history and returned error.
    fn run<'a>(
        &'a self,
        command: &'a RepositoryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ProcessOutcome, String>> + Send + 'a>> {
        let outcome: ProcessOutcome = self.outcome.clone();
        return Box::pin(async move {
            {
                let mut guard = self
                    .commands
                    .lock()
                    .expect("the fixed runner command lock is healthy");
                guard.push(command.clone());
            }
            return Ok(outcome);
        });
    }
}

/// What:
///  A running process that settles immediately with one fixed outcome.
/// Why:
///  Partial staging failure controls need a deterministic wrapper exit.
struct SettledRunning {
    /// Outcome returned when the process settles.
    outcome: ProcessOutcome,
}

impl RunningWorkerProcess for SettledRunning {
    /// What:
    ///  Report the process as already settled.
    /// Why:
    ///  A fixed outcome needs no wait.
    fn is_settled(&self) -> bool {
        return true;
    }

    /// What:
    ///  Return the fixed outcome.
    /// Why:
    ///  Partial staging reads the outcome through settlement.
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        let outcome: ProcessOutcome = self.outcome.clone();
        return Box::pin(async move {
            return Ok(outcome);
        });
    }

    /// What:
    ///  Accept a kill request without effect.
    /// Why:
    ///  The fixed process has already settled.
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async {
            return Ok(());
        });
    }
}

/// What:
///  A process boundary that records specs and either delegates or returns a fixed outcome.
/// Why:
///  Partial staging positive cases run real Git and failure cases replay the captured exit.
pub struct RecordingProcess {
    /// Fixed outcome when present;
    /// otherwise commands run through the supervisor.
    outcome: Option<ProcessOutcome>,
    /// Supervised production boundary used when no fixed outcome is set.
    inner: SupervisedWorkerProcess,
    /// Recorded process specifications in call order.
    invocations: Mutex<Vec<ProcessSpec>>,
}

impl RecordingProcess {
    /// What:
    ///  Build a recording process that delegates to the supervised boundary.
    /// Why:
    ///  Positive partial staging cases execute real Git in a disposable repository.
    pub fn real() -> Self {
        return Self {
            outcome: None,
            inner: SupervisedWorkerProcess::default(),
            invocations: Mutex::new(Vec::new()),
        };
    }

    /// What:
    ///  Build a recording process that returns one fixed outcome.
    /// Why:
    ///  Failure cases replay the captured nonzero wrapper exit and stderr.
    pub fn fixed(outcome: ProcessOutcome) -> Self {
        return Self {
            outcome: Some(outcome),
            inner: SupervisedWorkerProcess::default(),
            invocations: Mutex::new(Vec::new()),
        };
    }

    /// What:
    ///  Return every recorded spec normalized to the captured invocation shape.
    /// Why:
    ///  Partial staging cases compare its exact `git add` command and environment.
    pub fn normalized_invocations(
        &self,
        root: &Path,
    ) -> Vec<CapturedInvocation> {
        let guard = self
            .invocations
            .lock()
            .expect("the recording process spec lock is healthy");
        let mut rows: Vec<CapturedInvocation> = Vec::with_capacity(guard.len());
        for spec in guard.iter() {
            rows.push(normalized_process(root, spec));
        }
        return rows;
    }
}

impl ConcurrentWorkerProcess for RecordingProcess {
    /// What:
    ///  Record one process spec and start it.
    /// Why:
    ///  The wrapper command starts through this trait method.
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            {
                let mut guard = self
                    .invocations
                    .lock()
                    .expect("the recording process spec lock is healthy");
                guard.push(spec.clone());
            }
            if let Some(outcome) = &self.outcome {
                return Ok(Box::new(SettledRunning {
                    outcome: outcome.clone(),
                }) as Box<dyn RunningWorkerProcess>);
            }
            return self.inner.start(spec).await;
        });
    }

    /// What:
    ///  Delegate a byte read to the supervised boundary.
    /// Why:
    ///  Partial staging does not call it,
    ///  but the trait requires it.
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return self.inner.read_bytes(spec);
    }

    /// What:
    ///  Delegate a checked output read to the supervised boundary.
    /// Why:
    ///  Partial staging does not call it,
    ///  but the trait requires it.
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        return self.inner.checked_output(spec);
    }
}
