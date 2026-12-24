//! What:
//!  The typed service boundary and dispatch for the service-death workloads.
//! Why:
//!  Production passes the live `ScenarioService` while controls need an isolated recording stand-in,
//!  and the live queue launcher needs a started attempt token implementation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const service = context.repository.service;
//! ```

/// The live scenario service implements the same operations as the recorded fixture.
use crate::concurrent_service::ScenarioService;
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
/// What:
/// `Pin` is the wrapper that fixes a value in place so a self-referential async future can be boxed;
/// its sibling a plain reference cannot guarantee the future stays put.
/// Why:
/// each service method answers a boxed pinned future.
use std::pin::Pin;

/// What:
///  The boxed future of one service operation.
/// Why:
///  Object safety lets the production service and recording controls share one trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<void>
/// ```
pub(crate) type DeathServiceFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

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
    fn restart<'a>(
        &'a self,
        fault: Option<&'a str>,
    ) -> DeathServiceFuture<'a>;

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
    fn restart<'a>(
        &'a self,
        fault: Option<&'a str>,
    ) -> DeathServiceFuture<'a> {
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
///  Text size of rewritten files in the phase-kill workload.
/// Why:
///  TypeScript writes victim,
///  bystander and follow-up files at this exact size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FILE_BYTES = 400;
/// ```
pub const FILE_BYTES: f64 = 400.0;

/// What:
///  Agents queued at the frozen service in the offset scenario.
/// Why:
///  The TypeScript constant is six and the seed paths and worker plans depend on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KILLED_SERVICE_AGENTS = 6;
/// ```
pub const KILLED_SERVICE_AGENTS: f64 = 6.0;

/// What:
///  Earliest offset in milliseconds of the seeded external kill window.
/// Why:
///  The offset scenario draws one inclusive integer in this window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_KILL_WINDOW = { minMs: 0, maxMs: 5 };
/// ```
pub const SERVICE_KILL_WINDOW_MIN_MS: f64 = 0.0;

/// What:
///  Latest offset in milliseconds of the seeded external kill window.
/// Why:
///  The offset scenario draws one inclusive integer in this window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_KILL_WINDOW = { minMs: 0, maxMs: 5 };
/// ```
pub const SERVICE_KILL_WINDOW_MAX_MS: f64 = 5.0;

/// What:
///  Lease duration in milliseconds of a killed service's claim.
/// Why:
///  The wrapper's Rust declaration is the source of truth and the TypeScript fixture's
///  `service-kill-lease.unit.test.ts` holds this number to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CLAIM_LEASE_MS = 120_000;
/// ```
pub const CLAIM_LEASE_MS: u64 = 120_000;

/// What:
///  Extra wait in milliseconds beyond the claim lease.
/// Why:
///  A recovery scenario allows the successor service this margin to requeue and run claims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CLAIM_RECOVERY_MARGIN_MS = 30_000;
/// ```
pub const CLAIM_RECOVERY_MARGIN_MS: u64 = 30_000;

/// What:
///  Total wait in milliseconds for a killed service's claims to be run.
/// Why:
///  The lease plus the margin stays under the scenario timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CLAIM_RECOVERY_BUDGET_MS = CLAIM_LEASE_MS + CLAIM_RECOVERY_MARGIN_MS;
/// ```
pub const CLAIM_RECOVERY_BUDGET_MS: u64 = CLAIM_LEASE_MS + CLAIM_RECOVERY_MARGIN_MS;

/// What:
///  Fault points of a landing batch in the order the service reaches them.
/// Why:
///  Scenario names and armed fault points follow this exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAULT_POINTS = [
///   { point: 'after-objects', instant: '...' },
///   { point: 'after-intent', instant: '...' },
///   { point: 'after-ref', instant: '...' },
///   { point: 'after-index', instant: '...' },
///   { point: 'before-ack', instant: '...' },
/// ] as const;
/// ```
pub const FAULT_POINTS: [(&str, &str); 5] = [
    (
        "after-objects",
        "the batch's objects exist and nothing is journaled",
    ),
    (
        "after-intent",
        "the intent is journaled and the branch has not moved",
    ),
    (
        "after-ref",
        "the branch moved and the real index is not updated",
    ),
    (
        "after-index",
        "the real index is updated and the intent is open",
    ),
    ("before-ack", "everything is done and no client is told"),
];

/// What:
///  Build the error for a name outside this module's eight scenarios.
/// Why:
///  Both repository setup and workload dispatch refuse unknown names with one message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown scenario ${name}`);
/// ```
pub(crate) fn unknown_scenario_message(name: &str) -> String {
    return format!("unknown service-death scenario: {name}");
}
