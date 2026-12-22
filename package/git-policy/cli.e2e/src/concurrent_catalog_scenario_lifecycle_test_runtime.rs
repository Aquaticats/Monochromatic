//! What:
//!  Controllable stand-in runtime for scenario lifecycle tests.
//! Why:
//!  Lifecycle order,
//!  timeout and error handling are verified without Git,
//!  services or real processes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // injectable ScenarioRuntime fake
//! ```

use super::super::{
    ConcurrentCatalogFuture,
    ConcurrentCatalogScenarioRuntime,
    ScenarioHookChecks,
};
use crate::commit_invariants_observation::{
    ExpectationObservation,
    RunObservation,
};
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
    ScenarioDefinition,
};
use crate::concurrent_report_ledger::WorkloadLedger;
use crate::concurrent_report_ledger_model::AttemptRecord;
use crate::seeded_random::SeededRandom;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Mutex;

/// What:
///  Repository options the fake runtime stores.
/// Why:
///  The checks mapping exercises the typed option-to-checks handoff.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { editorTrailer: boolean; afterCommitRecords: boolean; signing: boolean }
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TestOptions {
    /// Whether the scenario editor appends a trailer.
    pub editor_trailer: bool,
    /// Whether each commit expects a settled push record.
    pub after_commit_records: bool,
    /// Whether commits are SSH-signed.
    pub signing: bool,
}

/// What:
///  Service handle the fake runtime returns.
/// Why:
///  Lifecycle tests need a distinct service value to stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestService = { id: number };
/// ```
#[derive(Debug)]
pub struct TestService;

/// What:
///  Repository handle the fake runtime returns.
/// Why:
///  Workloads and observation receive the created repository without reading fields in these controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestRepository = { root: string; options: TestOptions };
/// ```
#[derive(Debug)]
pub struct TestRepository;

/// What:
///  All configurable facts and recorded calls of the fake runtime.
/// Why:
///  Tests set one failure or workload behavior and inspect the call order afterward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { calls: [], ... };
/// ```
pub struct FakeState {
    /// Calls in invocation order.
    pub calls: Vec<String>,
    /// Seeded source recorded for repository options.
    pub repository_random_seed: Option<f64>,
    /// Seeded source recorded for the workload.
    pub workload_random_seed: Option<f64>,
    /// Checks received by observation.
    pub observed_checks: Option<ScenarioHookChecks>,
    /// Expectations received by observation.
    pub observed_expectations: Vec<ExpectationObservation>,
    /// Number of attempts in the ledger at observation time.
    pub observed_ledger_attempts: usize,
    /// Count of active-group kill calls.
    pub kill_calls: usize,
    /// Options fields mapped into checks.
    pub options: TestOptions,
    /// Optional repository options failure.
    pub repository_options_error: Option<String>,
    /// Optional service start failure.
    pub start_error: Option<String>,
    /// Optional repository creation failure.
    pub repository_error: Option<String>,
    /// Optional workload failure.
    pub workload_error: Option<String>,
    /// Whether the workload future stays pending until timeout.
    pub workload_pending: bool,
    /// Attempts the workload adds to the ledger.
    pub workload_attempts: Vec<AttemptRecord>,
    /// Expectations the workload returns.
    pub workload_expectations: Expectations,
    /// Optional ensure-running failure.
    pub ensure_error: Option<String>,
    /// Optional observation failure.
    pub observe_error: Option<String>,
    /// Observation returned when observing succeeds.
    pub observation: RunObservation,
    /// Optional stop-service failure.
    pub stop_error: Option<String>,
    /// Root directory passed to service start.
    pub started_root: Option<PathBuf>,
    /// Whether the service was stopped.
    pub stopped: bool,
}

/// What:
///  A controllable scenario runtime for deterministic lifecycle tests.
/// Why:
///  It isolates the runner from repository setup,
///  workloads,
///  service control and observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeRuntime implements ScenarioRuntime { ... }
/// ```
pub struct FakeRuntime {
    /// Shared state guarded for convenient test updates.
    state: Mutex<FakeState>,
}

impl FakeRuntime {
    /// What:
    ///  Build the fake runtime with one configured observation.
    /// Why:
    ///  Each test starts with clean defaults and changes only its conditions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new FakeRuntime(observation)
    /// ```
    pub fn new(observation: RunObservation) -> Self {
        return Self {
            state: Mutex::new(FakeState {
                calls: Vec::new(),
                repository_random_seed: None,
                workload_random_seed: None,
                observed_checks: None,
                observed_expectations: Vec::new(),
                observed_ledger_attempts: 0,
                kill_calls: 0,
                options: TestOptions::default(),
                repository_options_error: None,
                start_error: None,
                repository_error: None,
                workload_error: None,
                workload_pending: false,
                workload_attempts: Vec::new(),
                workload_expectations: Vec::new(),
                ensure_error: None,
                observe_error: None,
                observation,
                stop_error: None,
                started_root: None,
                stopped: false,
            }),
        };
    }

    /// What:
    ///  Update or read the shared fake state.
    /// Why:
    ///  Tests configure failures and inspect recorded calls through one lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// update(state => { ... })
    /// ```
    pub fn update<T>(&self, change: impl FnOnce(&mut FakeState) -> T) -> T {
        let mut guard = self.state.lock().expect("the fake runtime lock is unpoisoned");
        return change(&mut guard);
    }
}

impl ConcurrentCatalogScenarioRuntime for FakeRuntime {
    type RepositoryOptions = TestOptions;
    type Service = TestService;
    type Repository = TestRepository;

    fn repository_options(
        &self,
        _definition: &ScenarioDefinition,
        random: SeededRandom,
    ) -> Result<Self::RepositoryOptions, String> {
        return self.update(|state| {
            state.calls.push(String::from("repository_options"));
            state.repository_random_seed = Some(random.seed());
            if let Some(message) = &state.repository_options_error {
                return Err(message.clone());
            }
            return Ok(state.options);
        });
    }

    fn hook_checks(&self, options: &Self::RepositoryOptions) -> ScenarioHookChecks {
        return ScenarioHookChecks {
            editor_trailer: options.editor_trailer,
            after_commit_records: options.after_commit_records,
            signature: options.signing,
        };
    }

    fn start_service<'a>(
        &'a self,
        root: &'a Path,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Service, String>> {
        return Box::pin(async move {
            return self.update(|state| {
                state.calls.push(String::from("start_service"));
                state.started_root = Some(root.to_path_buf());
                if let Some(message) = &state.start_error {
                    return Err(message.clone());
                }
                return Ok(TestService);
            });
        });
    }

    fn create_repository<'a>(
        &'a self,
        _root: &'a Path,
        _options: Self::RepositoryOptions,
        _service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Repository, String>> {
        return Box::pin(async move {
            return self.update(|state| {
                state.calls.push(String::from("create_repository"));
                if let Some(message) = &state.repository_error {
                    return Err(message.clone());
                }
                return Ok(TestRepository);
            });
        });
    }

    fn run_workload<'a>(
        &'a self,
        _definition: &'a ScenarioDefinition,
        context: ScenarioContext<'a, Self::Repository>,
    ) -> crate::concurrent_catalog_scenario_runtime::WorkloadFuture<'a> {
        return Box::pin(async move {
            let (attempts, pending, error, expectations) = self.update(|state| {
                state.calls.push(String::from("run_workload"));
                state.workload_random_seed = Some(context.random.seed());
                return (
                    state.workload_attempts.clone(),
                    state.workload_pending,
                    state.workload_error.clone(),
                    state.workload_expectations.clone(),
                );
            });
            for attempt in attempts {
                context.ledger.add_attempt(attempt);
            }
            if pending {
                return std::future::pending().await;
            }
            if let Some(message) = error {
                return Err(message);
            }
            return Ok(expectations);
        });
    }

    fn ensure_service_running<'a>(
        &'a self,
        _service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(async move {
            return self.update(|state| {
                state.calls.push(String::from("ensure_service_running"));
                if let Some(message) = &state.ensure_error {
                    return Err(message.clone());
                }
                return Ok(());
            });
        });
    }

    fn observe_run<'a>(
        &'a self,
        _repository: &'a Self::Repository,
        ledger: &'a mut WorkloadLedger,
        checks: ScenarioHookChecks,
        expectations: &'a [ExpectationObservation],
    ) -> ConcurrentCatalogFuture<'a, Result<RunObservation, String>> {
        let received_expectations: Vec<ExpectationObservation> = expectations.to_vec();
        let attempt_count: usize = ledger.snapshot().attempts.len();
        return Box::pin(async move {
            return self.update(|state| {
                state.calls.push(String::from("observe_run"));
                state.observed_checks = Some(checks);
                state.observed_expectations = received_expectations;
                state.observed_ledger_attempts = attempt_count;
                if let Some(message) = &state.observe_error {
                    return Err(message.clone());
                }
                return Ok(state.observation.clone());
            });
        });
    }

    fn stop_service<'a>(
        &'a self,
        _service: Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(async move {
            return self.update(|state| {
                state.calls.push(String::from("stop_service"));
                state.stopped = true;
                if let Some(message) = &state.stop_error {
                    return Err(message.clone());
                }
                return Ok(());
            });
        });
    }

    fn kill_active_groups(&self) {
        self.update(|state| {
            state.calls.push(String::from("kill_active_groups"));
            state.kill_calls += 1;
        });
    }
}
