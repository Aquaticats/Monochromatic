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

/// What:
///  `RunObservation` is everything one finished run reports:
///  attempts,
///  auxiliaries,
///  worktree and staged paths,
///  leftovers,
///  unsettled work,
///  the `fsck` result and the expectations,
///  and `ExpectationObservation` is one named expectation with its holds flag and detail.
///  Their sibling `empty_observation` in another module builds a passing one.
/// Why:
///  the trait's `observe_run` below answers this record for one scenario run.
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
///  Its sibling `ScenarioHookChecks` in this module is what observation checks instead.
/// Why:
///  the trait below passes the definition and context to a workload and answers its expectations,
///  and `hook_checks` reads the definition.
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
///  Its sibling `RunObservation` above is the finished observation report.
/// Why:
///  the trait's `observe_run` below receives the ledger so the observer can compare it with the observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './concurrent-report-ledger.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  `SeededRandom` is the deterministic random source whose state advances on each draw from one run seed.
///  Its sibling `SeededRandomError` in the same module is the error it raises on a refused draw.
/// Why:
///  the trait's `repository_options` below takes one of these so a scenario's
///  repository shape derives from the run seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// What:
///  `Future` is the standard trait of an operation that answers later,
///  which `async` blocks implement.
///  Its sibling `Pin` below holds one in place so a boxed `dyn Future` can be polled.
/// Why:
///  `ConcurrentCatalogFuture` and `WorkloadFuture` below are boxed futures of this type,
///  which the trait's async methods return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<T>
/// ```
use std::future::Future;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  the trait's `start_service` and `create_repository` below take the scenario root
///  as a borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::Path;
/// What:
///  `Pin` is a wrapper that fixes a value at its address in memory,
///  so a future that holds a borrowed reference can be polled without moving it.
///  Its sibling `Box` alone moves the value when it is moved,
///  which a self-referencing future cannot survive.
/// Why:
///  `ConcurrentCatalogFuture` below boxes its future behind `Pin`,
///  which is what makes the boxed trait object safe to return from a trait method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS engines move their promises freely; Rust needs Pin for this.
/// ```
use std::pin::Pin;
/// What:
///  `Instant` is a moment on the monotonic clock that only moves forward.
///  Its sibling `SystemTime` is the wall clock,
///  which a clock change can step backwards.
/// Why:
///  `ElapsedMillisecondsClock` below stores the moment it started and reports the elapsed milliseconds since it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now()
/// ```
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

/// What:
///  This `impl` block gives `ElapsedMillisecondsClock` its only constructor,
///  `start`,
///  which records the moment the clock begins measuring.
/// Why:
///  each scenario measures its duration from its own start,
///  so the runner creates one clock just before the scenario begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clock = { start: performance.now() };
/// ```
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
/// What:
///  This `impl` block makes `ElapsedMillisecondsClock` a `ConcurrentCatalogClock`
///  by reporting the milliseconds elapsed since its stored `Instant` as a floating-point number.
/// Why:
///  the runner times a scenario in fractional milliseconds and rounds the difference,
///  so one implementation reports the same `performance.now()` reading the TypeScript did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ElapsedMillisecondsClock implements ConcurrentCatalogClock {
///   nowMilliseconds() { return performance.now() - start; }
/// }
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
    fn hook_checks(
        &self,
        options: &Self::RepositoryOptions,
    ) -> ScenarioHookChecks;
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
