//! What:
//!  The typed runtime seam and clock used by the scenario lifecycle runner.
//! Why:
//!  Repository setup,
//!  service control and workloads stay behind this trait so the runner can be tested deterministically.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface ScenarioRuntime { ... }
//! type Clock = { nowMilliseconds(): number };
//! ```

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
use crate::seeded_random::SeededRandom;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::time::Instant;

/// What:
///  A boxed future the runtime trait returns.
/// Why:
///  Boxing keeps the trait object safe without a third-party async trait crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Future<T> = Promise<T>;
/// ```
pub type ConcurrentCatalogFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The scenario polls this future alongside its timeout on the same task.
/// Workloads borrow the ledger and marker callbacks until that poll finishes.
/// The child processes still run concurrently under the supervisor.
pub type WorkloadFuture<'a> = Pin<Box<dyn Future<Output = Result<Expectations, String>> + 'a>>;

/// What:
///  Observations a scenario's repository setup makes checkable.
/// Why:
///  The runtime maps its own repository options into these three flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HookChecks = { editorTrailer: boolean; afterCommitRecords: boolean; signature: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScenarioHookChecks {
    /// Whether the scenario's editor appends a trailer.
    pub editor_trailer: bool,
    /// Whether each landed commit expects one settled push record.
    pub after_commit_records: bool,
    /// Whether commits are SSH-signed.
    pub signature: bool,
}

/// What:
///  A monotonic wall clock measured from its own creation.
/// Why:
///  The public runner times a scenario without exposing a system clock dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clock = { start: performance.now() };
/// ```
pub struct ElapsedMillisecondsClock {
    /// Instant the clock started measuring.
    start: Instant,
}

impl ElapsedMillisecondsClock {
    /// What:
    ///  Start a monotonic clock at zero.
    /// Why:
    ///  Each scenario measures its duration from its own start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// performance.now()
    /// ```
    pub fn start() -> Self {
        return Self {
            start: Instant::now(),
        };
    }
}

/// What:
///  A clock that reports elapsed milliseconds to the scenario runner.
/// Why:
///  Tests inject fixed times while the executable uses a monotonic clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Clock = { nowMilliseconds(): number };
/// ```
pub trait ConcurrentCatalogClock: Send + Sync {
    /// What:
    ///  Return the current clock reading in milliseconds.
    /// Why:
    ///  The runner rounds the difference between two readings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// performance.now()
    /// ```
    fn now_milliseconds(&self) -> f64;
}

/// Implementation of the monotonic clock trait.
/// What:
///     Reports elapsed milliseconds since `start`.
/// Why:
///     `performance.now()` is monotonic in the TypeScript runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now() - start
/// ```
impl ConcurrentCatalogClock for ElapsedMillisecondsClock {
    /// What:
    ///  Return elapsed milliseconds as a floating-point number.
    /// Why:
    ///  The result duration is rounded to an integer millisecond.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// performance.now() - start
    /// ```
    fn now_milliseconds(&self) -> f64 {
        return self.start.elapsed().as_secs_f64() * 1000.0;
    }
}

/// What:
///  Repository and workload operations the scenario runner needs.
/// Why:
///  Concrete workloads,
///  repository setup and service control stay behind this typed trait
///  while the runner owns skip checks,
///  timeouts,
///  observation,
///  verdict and result fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ScenarioRuntime {
///   repositoryOptions(definition, random): RepositoryOptions;
///   startService(root): Promise<Service>;
///   createRepository(root, options, service): Promise<Repository>;
///   runWorkload(definition, context): Promise<Expectations>;
///   ensureServiceRunning(service): Promise<void>;
///   observeRun(repository, ledger, checks, expectations): Promise<RunObservation>;
///   stopService(service): Promise<void>;
///   killActiveGroups(): void;
/// }
/// ```
pub trait ConcurrentCatalogScenarioRuntime: Send + Sync {
    /// Repository setup options supplied by the concrete runtime.
    type RepositoryOptions: Send;
    /// Scenario service handle.
    type Service: Send;
    /// Ready scenario repository handle.
    type Repository: Send + Sync;

    /// Build repository options for one scenario and its repository fork.
    fn repository_options(
        &self,
        definition: &ScenarioDefinition,
        random: SeededRandom,
    ) -> Result<Self::RepositoryOptions, String>;
    /// Read the observation checks implied by repository options.
    fn hook_checks(&self, options: &Self::RepositoryOptions) -> ScenarioHookChecks;
    /// Start one scenario's commit service under the scenario root.
    fn start_service<'a>(
        &'a self,
        root: &'a Path,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Service, String>>;
    /// Create fresh repositories for one scenario.
    fn create_repository<'a>(
        &'a self,
        root: &'a Path,
        options: Self::RepositoryOptions,
        service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Repository, String>>;
    /// Run the scenario's workload.
    fn run_workload<'a>(
        &'a self,
        definition: &'a ScenarioDefinition,
        context: ScenarioContext<'a, Self::Repository>,
    ) -> WorkloadFuture<'a>;
    /// Ensure the service still runs before observation.
    fn ensure_service_running<'a>(
        &'a self,
        service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>>;
    /// Gather the complete run observation.
    /// Showing a deferred push notice can add a command to the ledger before the snapshot.
    fn observe_run<'a>(
        &'a self,
        repository: &'a Self::Repository,
        ledger: &'a mut WorkloadLedger,
        checks: ScenarioHookChecks,
        expectations: &'a [ExpectationObservation],
    ) -> ConcurrentCatalogFuture<'a, Result<RunObservation, String>>;
    /// Stop the scenario's service when the scenario ends.
    fn stop_service<'a>(
        &'a self,
        service: Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>>;
    /// Kill every process group the workload left active.
    fn kill_active_groups(&self);
}
