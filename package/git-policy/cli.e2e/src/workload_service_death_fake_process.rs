//! What:
//!  The recording process stand-in and queue attempt starter for service-death controls.
//! Why:
//!  Captured workload launches,
//!  held queued commits and head-query refusals are replayed without a real wrapper process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const process = recordingProcess();
//! ```

use crate::concurrent_catalog_scenario_lifecycle::ConcurrentCatalogFuture;
use crate::concurrent_catalog_scenario_queue::{
    QueuedAttemptLauncher,
    QueuedAttemptRequest,
};
use crate::concurrent_report_ledger_model::ProcessOutcome;
use crate::concurrent_repository_model::ScenarioRepository;
use crate::concurrent_worker_attempt_launch::StartedAttempt;
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
use crate::workload_service_death_fake_world::{
    FakeShared,
    FakeState,
    FakeWorld,
    COMMIT_OID,
    lock_state,
};
use std::sync::Arc;
use std::sync::MutexGuard;
use tokio::sync::watch;

fn success_outcome() -> ProcessOutcome {
    return ProcessOutcome {
        exit_code: 0.0,
        signal: None,
        stdout: String::new(),
        stderr: String::new(),
        duration_ms: 0.0,
    };
}

/// Recording process boundary stand-in.
pub(crate) struct FakeProcess {
    pub(crate) shared: Arc<FakeShared>,
}

impl FakeProcess {
    fn is_held_worker_commit(scenario: &str, args: &[String]) -> bool {
        if scenario != "sigkill-service-offset" {
            return false;
        }
        if args.first().map(String::as_str) != Some("commit") {
            return false;
        }
        return args.iter().any(|argument| {
            let Some(middle) = argument
                .strip_prefix("w-")
                .and_then(|rest| return rest.strip_suffix(".txt"))
            else {
                return false;
            };
            return !middle.is_empty() && middle.bytes().all(|byte| return byte.is_ascii_digit());
        });
    }
}

struct SettledRunning {
    outcome: ProcessOutcome,
}

impl RunningWorkerProcess for SettledRunning {
    fn is_settled(&self) -> bool {
        return true;
    }

    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        let outcome: ProcessOutcome = self.outcome.clone();
        return Box::pin(async move { return Ok(outcome); });
    }

    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async { return Ok(()); });
    }
}

struct HeldRunning {
    shared: Arc<FakeShared>,
}

impl RunningWorkerProcess for HeldRunning {
    fn is_settled(&self) -> bool {
        return *self.shared.release.borrow();
    }

    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        let shared: Arc<FakeShared> = Arc::clone(&self.shared);
        return Box::pin(async move {
            let mut receiver: watch::Receiver<bool> = shared.release.subscribe();
            if !*receiver.borrow() {
                loop {
                    if receiver.changed().await.is_err() {
                        break;
                    }
                    if *receiver.borrow() {
                        break;
                    }
                }
            }
            return Ok(success_outcome());
        });
    }

    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async { return Ok(()); });
    }
}

impl ConcurrentWorkerProcess for FakeProcess {
    fn start<'a>(&'a self, spec: &'a ProcessSpec) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        let shared: Arc<FakeShared> = Arc::clone(&self.shared);
        let command_text: String = spec.command.to_string_lossy().into_owned();
        if command_text != "git" {
            return Box::pin(
                async { return Err(String::from("fake process starts only wrapper git")); },
            );
        }
        let hold: bool;
        {
            let mut state: MutexGuard<'_, FakeState> = lock_state(shared.as_ref());
            if state.config.missing_wrapper_start {
                return Box::pin(async { return Err(String::from("could not start git")); });
            }
            let scenario: String = state.config.scenario.clone();
            state.invocations.push(spec.args.clone());
            hold = Self::is_held_worker_commit(scenario.as_str(), spec.args.as_slice());
        }
        let shared_for_handle: Arc<FakeShared> = Arc::clone(&shared);
        return Box::pin(async move {
            if hold {
                return Ok(Box::new(HeldRunning {
                    shared: shared_for_handle,
                }) as Box<dyn RunningWorkerProcess>);
            }
            return Ok(Box::new(SettledRunning {
                outcome: success_outcome(),
            }) as Box<dyn RunningWorkerProcess>);
        });
    }

    fn read_bytes<'a>(&'a self, _spec: &'a ProcessSpec) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async { return Err(String::from("fake process does not read bytes")); });
    }

    fn checked_output<'a>(&'a self, spec: &'a ProcessSpec) -> WorkerFuture<'a, String> {
        let state: MutexGuard<'_, FakeState> = lock_state(self.shared.as_ref());
        let refused: bool = state.config.head_read_refused;
        let arguments: String = spec.args.join(" ");
        if spec.args.len() == 2 && spec.args[0] == "rev-parse" && spec.args[1] == "HEAD" {
            if refused {
                let message: String = format!(
                    "{} {arguments} exited 1\nfatal: stand-in cannot read HEAD\n",
                    spec.command.display()
                );
                return Box::pin(async move { return Err(message); });
            }
            let output: String = format!("{COMMIT_OID}\n");
            return Box::pin(async move { return Ok(output); });
        }
        let message: String = format!(
            "fake process checked_output does not answer {} {arguments}",
            spec.command.display()
        );
        return Box::pin(async move { return Err(message); });
    }
}

/// Start one queued attempt through the recording process.
pub(crate) async fn launch_queued_attempt(
    process: &dyn ConcurrentWorkerProcess,
    context: &ScenarioRepository,
    request: &QueuedAttemptRequest,
) -> Result<StartedAttempt, String> {
    let environment: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    let extra_arguments: Vec<String> = Vec::new();
    return crate::concurrent_worker_attempt_launch::start_attempt(
        process,
        context,
        request.label.as_str(),
        request.paths.as_slice(),
        request.mode,
        &environment,
        &extra_arguments,
    )
    .await;
}

/// Build the recording process boundary for one world.
impl FakeWorld {
    pub(crate) fn process(&self) -> FakeProcess {
        return FakeProcess {
            shared: Arc::clone(&self.shared),
        };
    }
}

/// Build the queue launcher over one process boundary.
impl FakeWorld {
    pub(crate) fn launcher<'a>(&self, process: &'a dyn ConcurrentWorkerProcess) -> FakeQueueLauncher<'a> {
        return FakeQueueLauncher {
            process,
            shared: Arc::clone(&self.shared),
        };
    }
}

/// Queued-attempt launcher stand-in.
pub(crate) struct FakeQueueLauncher<'a> {
    process: &'a dyn ConcurrentWorkerProcess,
    shared: Arc<FakeShared>,
}

impl QueuedAttemptLauncher for FakeQueueLauncher<'_> {
    type Context = ScenarioRepository;
    type Started = StartedAttempt;

    fn start_attempt<'a>(
        &'a self,
        context: &'a Self::Context,
        request: &'a QueuedAttemptRequest,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Started, String>> {
        let process: &'a dyn ConcurrentWorkerProcess = self.process;
        let shared: Arc<FakeShared> = Arc::clone(&self.shared);
        return Box::pin(async move {
            let start_error: Option<String> = {
                let state: MutexGuard<'_, FakeState> = lock_state(shared.as_ref());
                state.config.queue_start_error.clone()
            };
            if let Some(message) = start_error {
                return Err(message);
            }
            return launch_queued_attempt(process, context, request).await;
        });
    }

    fn wait_for_connection<'a>(
        &'a self,
        _started: &'a Self::Started,
    ) -> ConcurrentCatalogFuture<'a, Result<crate::concurrent_catalog_scenario_queue::QueueConnection, String>> {
        let connection: (
            crate::concurrent_catalog_scenario_queue::QueueConnection,
            Option<String>,
        ) = {
            let state: MutexGuard<'_, FakeState> = lock_state(self.shared.as_ref());
            (state.config.queue_connection, state.config.queue_wait_error.clone())
        };
        return Box::pin(async move {
            if let Some(message) = connection.1 {
                return Err(message);
            }
            return Ok(connection.0);
        });
    }
}
