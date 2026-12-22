//! What:
//!  The typed service boundary and dispatch for the service-death workloads.
//! Why:
//!  Production passes the live `ScenarioService` while controls need an isolated
//!  recording stand-in,
//!  and the live queue launcher needs a started attempt token implementation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const service = context.repository.service;
//! ```

/// Import the future and pinning types for the service boundary.
/// What:
///     `Future` and `Pin` let the trait return one object-safe async operation.
/// Why:
///     Restart and kill are awaited while controls can substitute an inert service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Future<T> = Promise<T>;
/// ```
use std::future::Future;
use std::pin::Pin;

/// Import the scenario context and expectation types.
/// What:
///     `ScenarioContext` carries the repository,
///     ledger and seeded random source,
///     and `Expectations` is the returned record list.
/// Why:
///     Dispatch hands one context to the selected workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Context = ScenarioContext; type Expectations = Expectation[];
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the queue launcher trait and its token trait.
/// What:
///     `QueuedAttemptLauncher` starts queued attempts and `QueuedAttemptToken` names them.
/// Why:
///     The offset scenario starts queued attempts and builds its expect name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { QueueLauncher, StartedAttempt } from './scenario-queue-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_queue::{
    QueuedAttemptLauncher,
    QueuedAttemptToken,
};
/// Import the live scenario service and repository model.
/// What:
///     `ScenarioService` is the production service and `ScenarioRepository` is the queue context.
/// Why:
///     The public run entry names the concrete production service and queue context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.repository; context.repository.service
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
use crate::concurrent_service::ScenarioService;
/// Import the worker process boundary and real-Git runner trait.
/// What:
///     `ConcurrentWorkerProcess` starts wrapper commands and `RunningRealGit` reads kept references.
/// Why:
///     Workloads operate over both typed seams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process; realGit
/// ```
use crate::concurrent_git_read_target::RunningRealGit;
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the started attempt type.
/// What:
///     `StartedAttempt` is the live queued attempt value.
/// Why:
///     Its token and settlement are needed by the offset scenario and token trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StartedAttempt } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::StartedAttempt;

/// What:
///  The boxed future of one service operation.
/// Why:
///  Object safety lets the production service and recording controls share one trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<void>
/// ```
pub(crate) type DeathServiceFuture<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

/// What:
///  The service operations the service-death workloads call.
/// Why:
///  Production delegates to the live `ScenarioService` while controls record calls
///  and never signal a real process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Service { restart(fault?): Promise<void>; restartAfterExit(): Promise<void>; log(): string; stall(): void; resume(): void; kill(): Promise<void>; }
/// ```
pub(crate) trait ServiceDeathService: Send + Sync {
    /// Restart the service,
    /// optionally armed with one fault point.
    fn restart<'a>(&'a self, fault: Option<&'a str>) -> DeathServiceFuture<'a>;

    /// Wait for the current service to end and restart a clean one.
    fn restart_after_exit(&self) -> DeathServiceFuture<'_>;

    /// Return the accumulated service standard-error log.
    fn log(&self) -> String;

    /// Freeze the service process.
    fn stall(&self) -> Result<(), String>;

    /// Let a frozen service process run again.
    fn resume(&self) -> Result<(), String>;

    /// Kill the current service process and wait for it to end.
    fn kill(&self) -> DeathServiceFuture<'_>;
}

/// What:
///  Adapt the real scenario service to the typed workload service boundary.
/// Why:
///  Every production operation delegates to the service's own lifecycle methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = context.repository.service;
/// ```
impl ServiceDeathService for ScenarioService {
    /// Forward the armed restart to the scenario service.
    fn restart<'a>(&'a self, fault: Option<&'a str>) -> DeathServiceFuture<'a> {
        return Box::pin(ScenarioService::restart(self, fault));
    }

    /// Forward restart-after-exit to the scenario service.
    fn restart_after_exit(&self) -> DeathServiceFuture<'_> {
        return Box::pin(ScenarioService::restart_after_exit(self));
    }

    /// Read the live service log.
    fn log(&self) -> String {
        return ScenarioService::log(self);
    }

    /// Freeze the live service process.
    fn stall(&self) -> Result<(), String> {
        return ScenarioService::stall(self);
    }

    /// Resume the live service process.
    fn resume(&self) -> Result<(), String> {
        return ScenarioService::resume(self);
    }

    /// Kill the live service process.
    fn kill(&self) -> DeathServiceFuture<'_> {
        return Box::pin(ScenarioService::kill(self));
    }
}

/// What:
///  Let a started attempt satisfy the shared queued-attempt token trait.
/// Why:
///  `queued_expectation` names each unqueued attempt through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entry.attempt.token
/// ```
impl QueuedAttemptToken for StartedAttempt {
    /// Return the attempt's message token.
    fn token(&self) -> &str {
        return StartedAttempt::token(self);
    }
}

/// What:
///  Run one named service-death workload over injected boundaries.
/// Why:
///  The public entry passes production boundaries while controls inject sterile fakes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scenario = [...PHASE_KILL_SCENARIOS, ...SERVICE_KILL_SCENARIOS].find((s) => s.name === name);
/// return await scenario.run(context);
/// ```
pub(crate) async fn run_with_operations<S, Q, R>(
    name: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    service: &S,
    queue_launcher: &Q,
    runner: &R,
) -> Result<Expectations, String>
where
    S: ServiceDeathService + ?Sized,
    Q: QueuedAttemptLauncher<Context = ScenarioRepository, Started = StartedAttempt>,
    R: RunningRealGit + Sync + ?Sized,
{
    for (point, _instant) in crate::workload_service_death::FAULT_POINTS {
        if name == format!("sigkill-service-{point}") {
            return crate::workload_service_death_phase_kill::run_phase_kill(
                point, context, process, service, runner,
            )
            .await;
        }
    }
    if name == "sigkill-service-offset" {
        return crate::workload_service_death_service_kill::run_service_offset(
            context, process, service, queue_launcher,
        )
        .await;
    }
    if name == "sigkill-service-during-work" {
        return crate::workload_service_death_service_kill::run_kill_during_work(
            true, context, process, service,
        )
        .await;
    }
    if name == "sigkill-service-then-idle" {
        return crate::workload_service_death_service_kill::run_kill_during_work(
            false, context, process, service,
        )
        .await;
    }
    return Err(crate::workload_service_death::unknown_scenario_message(name));
}
