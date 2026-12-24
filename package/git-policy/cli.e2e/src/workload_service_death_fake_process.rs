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

/// What:
/// `ConcurrentCatalogFuture` is the boxed future the catalog's launcher trait answers each call with.
/// Why:
/// the fake queue launcher answers its two methods in this future type.
use crate::concurrent_catalog_scenario_lifecycle::ConcurrentCatalogFuture;
/// What:
/// `QueuedAttemptLauncher` is the trait the fake launcher implements,
/// and `QueuedAttemptRequest` is the label,
/// paths and mode of one queued attempt.
/// Why:
/// the service-death workload starts its queued attempts through this launcher trait.
use crate::concurrent_catalog_scenario_queue::{
    QueuedAttemptLauncher,
    QueuedAttemptRequest,
};
/// What:
/// `ProcessOutcome` is the exit code,
/// signal,
/// streams and duration of one finished command;
/// its sibling a bare status code would lose the output and duration.
/// Why:
/// the fake running commit handles answer their settled state in this type.
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// What:
/// `ScenarioRepository` holds the worktree,
/// Git directories,
/// directories and environments a queued attempt reads;
/// its sibling a bare path would lose the environment and branch.
/// Why:
/// the queued attempt launcher names this repository as its context type.
use crate::concurrent_repository_model::ScenarioRepository;
/// What:
/// `StartedAttempt` is one launched wrapper commit with its token and process handle.
/// Why:
/// the queued attempt launcher returns one of these from `start_attempt`.
use crate::concurrent_worker_attempt_launch::StartedAttempt;
/// What:
/// `ConcurrentWorkerProcess` is the injectable process boundary,
/// `ProcessSpec` is one command to start and `RunningWorkerProcess` is a started handle;
/// `WorkerFuture` is the boxed future each process-boundary call answers with.
/// Why:
/// the fake process implements this trait so workloads run without spawning a wrapper.
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// What:
/// `FakeShared`,
/// `FakeState`,
/// `FakeWorld`,
/// `COMMIT_OID` and `lock_state`
/// are the shared world record,
/// its state type,
/// the fixed commit id and the lock helper these stand-ins read.
/// Why:
/// the fake process reports its invocations and reads its scenario word from the one fake world.
use crate::workload_service_death_fake_world::{
    COMMIT_OID,
    FakeShared,
    FakeState,
    FakeWorld,
    lock_state,
};
/// What:
/// `Arc` is the shared-ownership pointer that lets the world and handles share one state;
/// its sibling `Rc` is single-threaded and `Box` would give one owner only.
/// Why:
/// the started handles keep the shared state alive after the process call returns.
use std::sync::Arc;
/// What:
/// `MutexGuard` is the held lock that grants access to the guarded fake state;
/// its sibling a raw reference would not keep the lock held.
/// Why:
/// each method takes this guard from the shared state lock before reading or pushing.
use std::sync::MutexGuard;
/// What:
/// `tokio::sync::watch` is the broadcast channel carrying one changing boolean value;
/// its sibling a one-shot channel cannot be read by several waiting receivers.
/// Why:
/// the offset scenario releases its held queued commit through this channel.
use tokio::sync::watch;

/// What:
/// `success_outcome()` builds the zero exit code,
/// empty streams and zero duration of a successful command.
/// Why:
/// every settled stand-in commit answers with the same success outcome.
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
    /// What:
    /// `shared` is the shared-ownership pointer to the fake world state and event channel;
    /// its sibling `Rc` would not be safe to share across threads.
    /// Why:
    /// the process records each invocation and reads its configuration from this one world.
    pub(crate) shared: Arc<FakeShared>,
}

/// What:
/// `impl FakeProcess` holds the private helper that recognizes a worker commit to hold.
/// Why:
/// only the process start decides whether a commit is held,
/// and that decision lives in this helper.
impl FakeProcess {
    /// What:
    /// `is_held_worker_commit(scenario, args)` answers true only in `sigkill-service-offset` for a `commit` call naming a `w-<digits>.txt` file.
    /// Why:
    /// that scenario keeps its worker commit pending until the offset release,
    /// and the others let it settle at once.
    fn is_held_worker_commit(
        scenario: &str,
        args: &[String],
    ) -> bool {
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

/// What:
/// `SettledRunning` is a started commit that is already settled and answers success when settled.
/// Why:
/// the other scenarios answer their started commits at once without a held handle.
struct SettledRunning {
    /// What:
    /// `outcome` is the success outcome this handle answers whenever it is settled.
    /// Why:
    /// the workload reads the outcome once it settles this handle.
    outcome: ProcessOutcome,
}

/// What:
/// `impl RunningWorkerProcess for SettledRunning` implements the started-handle trait.
/// Why:
/// the workload receives this handle as a `RunningWorkerProcess` implementer.
impl RunningWorkerProcess for SettledRunning {
    /// What:
    /// `is_settled()` answers true at once.
    /// Why:
    /// the settled scenario's commit is already finished when the workload asks.
    fn is_settled(&self) -> bool {
        return true;
    }

    /// What:
    /// `settle()` answers a copy of this handle's success outcome.
    /// Why:
    /// the workload awaits this to receive the commit's finished outcome.
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        let outcome: ProcessOutcome = self.outcome.clone();
        return Box::pin(async move {
            return Ok(outcome);
        });
    }

    /// What:
    /// `kill()` does nothing and answers success.
    /// Why:
    /// a settled commit has nothing left to kill for the workload.
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async {
            return Ok(());
        });
    }
}

/// What:
/// `HeldRunning` is a started commit that waits on the world's release channel before it settles.
/// Why:
/// the offset scenario holds one queued commit pending while the service restarts.
struct HeldRunning {
    /// What:
    /// `shared` is the shared-ownership pointer whose release channel this handle subscribes to;
    /// its sibling `Rc` would not be safe to share across threads.
    /// Why:
    /// the handle waits for the world to release it before it settles.
    shared: Arc<FakeShared>,
}

/// What:
/// `impl RunningWorkerProcess for HeldRunning` implements the started-handle trait.
/// Why:
/// the workload receives this handle as a `RunningWorkerProcess` implementer.
impl RunningWorkerProcess for HeldRunning {
    /// What:
    /// `is_settled()` answers the current value of the world's release flag.
    /// Why:
    /// the workload polls this until the offset release arrives.
    fn is_settled(&self) -> bool {
        return *self.shared.release.borrow();
    }

    /// What:
    /// `settle()` waits until the world's release flag turns true,
    /// then answers the success outcome.
    /// Why:
    /// the one held commit finishes only when the offset release fires.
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

    /// What:
    /// `kill()` answers success without changing the release flag.
    /// Why:
    /// the workload never kills this held commit;
    /// it releases it through the flag.
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async {
            return Ok(());
        });
    }
}

/// What:
/// `impl ConcurrentWorkerProcess for FakeProcess` implements the process boundary the workload calls.
/// Why:
/// the workload receives this stand-in as a `ConcurrentWorkerProcess` implementer.
impl ConcurrentWorkerProcess for FakeProcess {
    /// What:
    /// `start(spec)` records the invocation,
    /// refuses a missing wrapper and answers either a held or a settled handle for a `git` command.
    /// Why:
    /// the service-death workload starts its wrapper commits through this boundary without spawning them.
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        let shared: Arc<FakeShared> = Arc::clone(&self.shared);
        let command_text: String = spec.command.to_string_lossy().into_owned();
        if command_text != "git" {
            return Box::pin(async {
                return Err(String::from("fake process starts only wrapper git"));
            });
        }
        let hold: bool;
        {
            let mut state: MutexGuard<'_, FakeState> = lock_state(shared.as_ref());
            if state.config.missing_wrapper_start {
                return Box::pin(async {
                    return Err(String::from("could not start git"));
                });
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

    /// What:
    /// `read_bytes(spec)` refuses with an error message.
    /// Why:
    /// the service-death workload never reads bytes from its fake process.
    fn read_bytes<'a>(
        &'a self,
        _spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async {
            return Err(String::from("fake process does not read bytes"));
        });
    }

    /// What:
    /// `checked_output(spec)` answers the fixed commit id for `rev-parse HEAD`,
    /// refuses it when configured and refuses every other query.
    /// Why:
    /// the service-death controls check the head read refusal and the normal head answers.
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        let state: MutexGuard<'_, FakeState> = lock_state(self.shared.as_ref());
        let refused: bool = state.config.head_read_refused;
        let arguments: String = spec.args.join(" ");
        if spec.args.len() == 2 && spec.args[0] == "rev-parse" && spec.args[1] == "HEAD" {
            if refused {
                let message: String = format!(
                    "{} {arguments} exited 1\nfatal: stand-in cannot read HEAD\n",
                    spec.command.display()
                );
                return Box::pin(async move {
                    return Err(message);
                });
            }
            let output: String = format!("{COMMIT_OID}\n");
            return Box::pin(async move {
                return Ok(output);
            });
        }
        let message: String = format!(
            "fake process checked_output does not answer {} {arguments}",
            spec.command.display()
        );
        return Box::pin(async move {
            return Err(message);
        });
    }
}

/// Start one queued attempt through the recording process.
pub(crate) async fn launch_queued_attempt(
    process: &dyn ConcurrentWorkerProcess,
    context: &ScenarioRepository,
    request: &QueuedAttemptRequest,
) -> Result<StartedAttempt, String> {
    let environment: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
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
    /// What:
    /// `process()` builds a `FakeProcess` pointing at this world's shared state.
    /// Why:
    /// the workload asks the fake world for its recording process instead of spawning one.
    pub(crate) fn process(&self) -> FakeProcess {
        return FakeProcess {
            shared: Arc::clone(&self.shared),
        };
    }
}

/// Build the queue launcher over one process boundary.
impl FakeWorld {
    /// What:
    /// `launcher(process)` builds a `FakeQueueLauncher` over the given process and this world's shared state.
    /// Why:
    /// the service-death workload starts its queued attempts through this launcher.
    pub(crate) fn launcher<'a>(
        &self,
        process: &'a dyn ConcurrentWorkerProcess,
    ) -> FakeQueueLauncher<'a> {
        return FakeQueueLauncher {
            process,
            shared: Arc::clone(&self.shared),
        };
    }
}

/// Queued-attempt launcher stand-in.
pub(crate) struct FakeQueueLauncher<'a> {
    /// What:
    /// `process` is the borrowed process boundary each queued attempt starts through;
    /// its sibling an owned process would force an allocation for one borrow.
    /// Why:
    /// the launcher launches its queued attempts through the workload's injected process.
    process: &'a dyn ConcurrentWorkerProcess,
    /// What:
    /// `shared` is the shared-ownership pointer to the fake world state whose error words this launcher reads;
    /// its sibling `Rc` would not be safe to share across threads.
    /// Why:
    /// the launcher reads the configured start and wait errors from this world.
    shared: Arc<FakeShared>,
}

/// What:
/// `impl QueuedAttemptLauncher for FakeQueueLauncher` implements the queued attempt launcher trait.
/// Why:
/// the service-death workload uses this stand-in as a `QueuedAttemptLauncher` implementer.
impl QueuedAttemptLauncher for FakeQueueLauncher<'_> {
    /// What:
    /// `Context` is the scenario repository each queued attempt runs against.
    /// Why:
    /// the launcher trait's methods take this context type.
    type Context = ScenarioRepository;
    /// What:
    /// `Started` is the launched attempt record answering a fresh wrapper commit.
    /// Why:
    /// the launcher trait's `start_attempt` returns this started type.
    type Started = StartedAttempt;

    /// What:
    /// `start_attempt(context, request)` refuses with the configured start error or launches a fresh attempt.
    /// Why:
    /// the rejection controls check both the refused and the accepted start.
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

    /// What:
    /// `wait_for_connection(started)` answers the configured connection or refuses with the configured wait error.
    /// Why:
    /// the rejection controls check both the refused and the accepted connection wait.
    fn wait_for_connection<'a>(
        &'a self,
        _started: &'a Self::Started,
    ) -> ConcurrentCatalogFuture<
        'a,
        Result<crate::concurrent_catalog_scenario_queue::QueueConnection, String>,
    > {
        let connection: (
            crate::concurrent_catalog_scenario_queue::QueueConnection,
            Option<String>,
        ) = {
            let state: MutexGuard<'_, FakeState> = lock_state(self.shared.as_ref());
            (
                state.config.queue_connection,
                state.config.queue_wait_error.clone(),
            )
        };
        return Box::pin(async move {
            if let Some(message) = connection.1 {
                return Err(message);
            }
            return Ok(connection.0);
        });
    }
}
