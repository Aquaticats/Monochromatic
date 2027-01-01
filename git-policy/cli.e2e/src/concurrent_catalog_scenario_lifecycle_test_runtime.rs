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

/// What:
///  `ConcurrentCatalogScenarioRuntime` is the runtime trait naming the repository,
///  service and workload operations the scenario runner calls,
///  `ConcurrentCatalogFuture` is the boxed future its async methods return,
///  and `ScenarioHookChecks` is the three flags describing the observations one repository setup makes checkable.
///  Its sibling `ConcurrentCatalogSuiteRunner` in the consumer module adds the wrapper verification.
/// Why:
///  the `impl` block below makes `FakeRuntime` that trait,
///  and its methods answer this future shape and these three flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentCatalogFuture, ConcurrentCatalogScenarioRuntime, ScenarioHookChecks } from '../concurrent-catalog-scenario-lifecycle.ts';
/// ```
use super::super::{
    ConcurrentCatalogFuture,
    ConcurrentCatalogScenarioRuntime,
    ScenarioHookChecks,
};
/// What:
///  `RunObservation` is everything one finished run reports:
///  attempts,
///  auxiliaries,
///  worktree and staged paths,
///  leftovers,
///  unsettled work,
///  the `fsck` result and the expectations,
///  and `ExpectationObservation` is one named expectation with its holds flag and detail.
///  Its sibling `empty_observation` in another module builds a passing one.
/// Why:
///  each `FakeRuntime` is built around one such observation,
///  and its `observe_run` below records the expectations it was handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ExpectationObservation, RunObservation } from './commit-invariants-observation.ts';
/// ```
use crate::commit_invariants_observation::{
    ExpectationObservation,
    RunObservation,
};
/// What:
///  `Expectations` is the list of expectations a workload reports,
///  `ScenarioDefinition` is one catalog entry's metadata,
///  and `ScenarioContext` is the handles a workload receives:
///  repository,
///  ledger,
///  seeded source,
///  trace and Git version.
///  Its sibling `TestOptions` in this module is the fake runtime's repository options.
/// Why:
///  the fake `run_workload` below reads the seeded source from that context,
///  and its methods take the definitions of the catalog entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations, ScenarioContext, ScenarioDefinition } from './concurrent-catalog-scenario-types.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
    ScenarioDefinition,
};
/// What:
///  `WorkloadLedger` is the mutable per-scenario ledger a workload records its attempts
///  and writes in.
///  Its sibling `AttemptRecord` below is one attempt a test plants into it.
/// Why:
///  the fake `run_workload` below adds its planted attempts to this ledger,
///  and `observe_run` below snapshots it to record how many attempts it held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './concurrent-report-ledger.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  `AttemptRecord` is the ledger's record of one finished attempt:
///  its label,
///  its outcome with both streams and the exit code,
///  and whether it was killed.
///  Its sibling `ExpectationObservation` above is the observed shape the report reads.
/// Why:
///  a test plants finished attempt records in the fake state so the fake workload adds them to the ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './concurrent-report-ledger-model.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;
/// What:
///  `SeededRandom` is the deterministic random source whose state advances on each draw from one run seed.
///  Its sibling `SeededRandomError` in the same module is the error it raises on a refused draw.
/// Why:
///  the fake methods below record the seed they were handed,
///  so a test can check the runner passed the scenario's derived seed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the fake `start_service` below takes the scenario root as a borrowed `Path`
///  and stores a copy of it as an owned `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Path } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Mutex` is a lock that lets one thread at a time read or change a value,
///  guarding the value it holds.
///  Its sibling `RwLock` allows several readers at once but only one writer.
/// Why:
///  `FakeRuntime` below holds its mutable fake state behind one `Mutex`,
///  so its methods can record calls through a shared reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Recorded calls and failure switches held in one object.
/// ```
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

/// What:
///  This `impl` block gives `FakeRuntime` its two ways in:
///  a constructor that starts from clean defaults and one configured observation,
///  and `update`,
///  which runs a closure over the locked fake state and answers what the closure returns.
/// Why:
///  lifecycle tests configure failures and read the recorded calls through these two methods alone,
///  so the lock is never held by a test itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeRuntime {
///   constructor(observation: RunObservation) { ... }
///   update<T>(change: (state: FakeState) => T): T { ... }
/// }
/// ```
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
    pub fn update<T>(
        &self,
        change: impl FnOnce(&mut FakeState) -> T,
    ) -> T {
        let mut guard = self
            .state
            .lock()
            .expect("the fake runtime lock is unpoisoned");
        return change(&mut guard);
    }
}

/// What:
///  This `impl` block makes `FakeRuntime` a `ConcurrentCatalogScenarioRuntime`:
///  every method records its own name in `calls` and any distinguishing fact the test reads,
///  then answers either the planted error message or a clean value.
/// Why:
///  lifecycle tests check the order the runner makes its calls in and how it handles each planted refusal,
///  so one controllable stand-in replaces Git,
///  services and processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeRuntime implements ConcurrentCatalogScenarioRuntime { ... }
/// ```
impl ConcurrentCatalogScenarioRuntime for FakeRuntime {
    /// What:
    ///  `RepositoryOptions` is this fake's repository options type,
    ///  `TestOptions` above,
    ///  which carries the three check flags a test sets.
    ///  Its sibling `Service` below is the empty service handle.
    /// Why:
    ///  the fake `hook_checks` below maps these options one-to-one onto the three `ScenarioHookChecks` flags.
    type RepositoryOptions = TestOptions;
    /// What:
    ///  `Service` is this fake's service handle,
    ///  `TestService` above,
    ///  a unit struct carrying no value.
    /// Why:
    ///  the lifecycle passes a service handle to three calls,
    ///  and the fake needs no identity in it.
    type Service = TestService;
    /// What:
    ///  `Repository` is this fake's repository handle,
    ///  `TestRepository` above,
    ///  also a unit struct carrying no value.
    /// Why:
    ///  the fake workload and observation take the handle,
    ///  but these controls never read a field from it.
    type Repository = TestRepository;

    /// What:
    ///  `repository_options` records the call and the random source's seed,
    ///  answers the planted refusal if `repository_options_error` is set,
    ///  and otherwise answers the configured `TestOptions`.
    /// Why:
    ///  a test can check the scenario's derived seed reached repository setup and can plant its refusal here.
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

    /// What:
    ///  `hook_checks` maps the stored `TestOptions` flags one-to-one onto the three `ScenarioHookChecks` flags.
    /// Why:
    ///  the typed option-to-checks handoff is what this method exercises.
    fn hook_checks(
        &self,
        options: &Self::RepositoryOptions,
    ) -> ScenarioHookChecks {
        return ScenarioHookChecks {
            editor_trailer: options.editor_trailer,
            after_commit_records: options.after_commit_records,
            signature: options.signing,
        };
    }

    /// What:
    ///  `start_service` records the call and the scenario root it was given,
    ///  then answers the planted start error or a unit `TestService`.
    /// Why:
    ///  a test plants a start refusal to check the runner abandons the scenario before any repository exists.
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

    /// What:
    ///  `create_repository` records the call,
    ///  then answers the planted repository error or a unit `TestRepository`.
    /// Why:
    ///  a test plants this refusal to check the service is stopped when repository setup fails.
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

    /// What:
    ///  `run_workload` records the call and the workload random seed,
    ///  adds every planted attempt to the ledger,
    ///  then either waits forever when `workload_pending` is set,
    ///  answers the planted workload error,
    ///  or answers the planted expectations.
    /// Why:
    ///  one method covers the pending timeout case,
    ///  the failed workload and the passing one,
    ///  so each test plants only the outcome it checks.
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

    /// What:
    ///  `ensure_service_running` records the call and answers the planted ensure error
    ///  or success.
    /// Why:
    ///  a test plants this refusal to check the runner reports it after a workload timeout.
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

    /// What:
    ///  `observe_run` records the call,
    ///  the hook checks it was handed,
    ///  the expectations it was handed and how many attempts the ledger held,
    ///  then answers the planted observe error or the configured observation.
    /// Why:
    ///  a test checks the runner passed the workload's expectations and the ledger's attempts on to observation,
    ///  and plants this refusal to check the runner still stops the service.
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

    /// What:
    ///  `stop_service` records the call and sets the `stopped` flag,
    ///  then answers the planted stop error or success.
    /// Why:
    ///  a test checks the service is always stopped,
    ///  and plants this refusal to check the run reports it beside the work's own failure.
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

    /// What:
    ///  `kill_active_groups` records the call and increases the kill counter.
    /// Why:
    ///  a test checks the runner kills leftover process groups on its timeout path.
    fn kill_active_groups(&self) {
        self.update(|state| {
            state.calls.push(String::from("kill_active_groups"));
            state.kill_calls += 1;
        });
    }
}
