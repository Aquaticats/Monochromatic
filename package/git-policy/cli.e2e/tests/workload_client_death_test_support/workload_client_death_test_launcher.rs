//! What:
//!  Deterministic service and queued-attempt stand-ins for client death workload controls.
//! Why:
//!  Workload controls record stall and resume calls and run queued attempts without a real wrapper service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recording service and queued launcher stand-ins
//! ```

/// Import the process outcome and process boundary records.
/// What:
///     `ProcessOutcome` is unused here except by type inference and `ProcessSpec` describes one start.
/// Why:
///     The launcher forwards starts through the shared attempt helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessSpec } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the queued attempt contract types.
/// What:
///     `QueuedAttemptLauncher`,
/// `QueuedAttemptRequest` and `QueueConnection` drive queued attempts.
/// Why:
///     The test launcher mirrors the coordinator's live adapter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface QueueLauncher { startAttempt(context, request); waitForConnection(started); }
/// ```
use git_policy_cli_e2e::concurrent_catalog_scenario_queue::{
    QueueConnection,
    QueuedAttemptLauncher,
    QueuedAttemptRequest,
};
/// Import the boxed future alias and repository record.
/// What:
///     `ConcurrentCatalogFuture` is the boxed result and `ScenarioRepository` is the launcher context.
/// Why:
///     The trait names both types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<{ attempt: StartedAttempt; queued: boolean }>
/// ```
use git_policy_cli_e2e::concurrent_catalog_scenario_lifecycle::ConcurrentCatalogFuture;
use git_policy_cli_e2e::concurrent_repository_model::ScenarioRepository;
/// Import the attempt launch helper and queued wrapper.
/// What:
///     `start_attempt` launches one wrapper attempt and `ClientDeathQueuedAttempt` exposes its token.
/// Why:
///     The queued helper consumes exactly that started type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startAttempt({ ...context, label, paths, mode });
/// ```
use git_policy_cli_e2e::concurrent_worker_attempt_launch::start_attempt;
use git_policy_cli_e2e::workload_client_death::{
    ClientDeathQueuedAttempt,
    ClientDeathService,
};
/// Import the landing-kill service trait.
/// What:
///     `LandingKillService` names the stall operation.
/// Why:
///     The workload service boundary extends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// service.stall()
/// ```
use git_policy_cli_e2e::scenario_arrival_barrier_landing_kill::LandingKillService;
/// Import shared state and path types.
/// What:
///     `Arc`,
/// `Mutex` and `Vec` record service events while `BTreeMap` holds the empty attempt environment.
/// Why:
///     Both service and launcher are shared across concurrently awaited workload futures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const events: string[] = [];
/// ```
use std::collections::BTreeMap;
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///  Recording service control stand-in.
/// Why:
///  Queued and after-landing scenarios stall and resume the service through this fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = { stall() { events.push('stall'); }, resume() { events.push('resume'); } };
/// ```
#[derive(Clone)]
pub struct TestService {
    /// Shared event names in call order.
    events: Arc<Mutex<Vec<String>>>,
    /// Optional stall failure message.
    stall_failure: Option<String>,
    /// Optional resume failure message.
    resume_failure: Option<String>,
}

/// Methods that build and inspect the recording service.
impl TestService {
    /// What:
    ///  Build a recording service with optional failures.
    /// Why:
    ///  Controls exercise both the normal and rejected service control paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new TestService({ stallFailure, resumeFailure })
    /// ```
    pub fn new(
        stall_failure: Option<String>,
        resume_failure: Option<String>,
    ) -> Self {
        return Self {
            events: Arc::new(Mutex::new(Vec::new())),
            stall_failure,
            resume_failure,
        };
    }

    /// What:
    ///  Return the recorded event names in call order.
    /// Why:
    ///  Controls check the service was stalled before queued starts and resumed after the kill.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...events];
    /// ```
    pub fn events(&self) -> Vec<String> {
        let guard = self
            .events
            .lock()
            .unwrap_or_else(|poisoned| return poisoned.into_inner());
        return guard.clone();
    }
}

/// What:
///  Implementation of the stall boundary for the recording service.
/// Why:
///  The landing kill waits for a branch move and then freezes the service.
impl LandingKillService for TestService {
    /// What:
    ///  Record one stall and return the configured refusal.
    /// Why:
    ///  The after-landing scenario freezes the service at the instant the branch moved.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// events.push('stall'); if (stallFailure) throw new Error(stallFailure);
    /// ```
    fn stall(&self) -> Result<(), String> {
        {
            let mut guard = self
                .events
                .lock()
                .unwrap_or_else(|poisoned| return poisoned.into_inner());
            guard.push(String::from("stall"));
        }
        if let Some(message) = self.stall_failure.as_ref() {
            return Err(message.clone());
        }
        return Ok(());
    }
}

/// What:
///  Implementation of the resume boundary for the recording service.
/// Why:
///  Queued and gc scenarios let the frozen service run again.
impl ClientDeathService for TestService {
    /// What:
    ///  Record one resume and return the configured refusal.
    /// Why:
    ///  The workload handles a service resume failure as an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// events.push('resume'); if (resumeFailure) throw new Error(resumeFailure);
    /// ```
    fn resume(&self) -> Result<(), String> {
        {
            let mut guard = self
                .events
                .lock()
                .unwrap_or_else(|poisoned| return poisoned.into_inner());
            guard.push(String::from("resume"));
        }
        if let Some(message) = self.resume_failure.as_ref() {
            return Err(message.clone());
        }
        return Ok(());
    }
}

/// What:
///  Queued attempt launcher over the fake process.
/// Why:
///  It starts real wrapper attempts through the injected process and reports the configured connection verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const launcher = { startAttempt: (context, request) => startAttempt({ repository: context, label: request.label, paths: request.paths, mode: request.mode }), waitForConnection: async () => verdict };
/// ```
pub struct TestLauncher<'a> {
    /// Process boundary passed to attempt launch.
    pub process: &'a dyn ConcurrentWorkerProcess,
    /// Connection verdict returned for every queued start.
    pub connection: QueueConnection,
}

/// What:
///  Implementation of the queued attempt contract for workload controls.
/// Why:
///  The workload passes this launcher to `start_queued` exactly as the coordinator's live adapter will.
impl QueuedAttemptLauncher for TestLauncher<'_> {
    /// The scenario repository passed to each queued start.
    type Context = ScenarioRepository;
    /// The wrapper carrying the started attempt.
    type Started = ClientDeathQueuedAttempt;

    /// What:
    ///  Start one explicit queued attempt through the injected process.
    /// Why:
    ///  Request label,
    ///  paths and mode drive the real launch helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { attempt: await startAttempt({ repository: context, label: request.label, paths: request.paths, mode: request.mode }) };
    /// ```
    fn start_attempt<'a>(
        &'a self,
        context: &'a Self::Context,
        request: &'a QueuedAttemptRequest,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Started, String>> {
        return Box::pin(async move {
            let environment = BTreeMap::new();
            let attempt = start_attempt(
                self.process,
                context,
                request.label.as_str(),
                request.paths.as_slice(),
                request.mode,
                &environment,
                &[],
            )
            .await?;
            return Ok(ClientDeathQueuedAttempt::new(attempt));
        });
    }

    /// What:
    ///  Return the configured connection verdict.
    /// Why:
    ///  Controls pin the queued flag without opening a socket.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return connection;
    /// ```
    fn wait_for_connection<'a>(
        &'a self,
        _started: &'a Self::Started,
    ) -> ConcurrentCatalogFuture<'a, Result<QueueConnection, String>> {
        return Box::pin(async move { return Ok(self.connection); });
    }
}
