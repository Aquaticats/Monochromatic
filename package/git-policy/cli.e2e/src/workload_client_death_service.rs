//! What:
//!  The service control boundary the client death workloads call.
//! Why:
//!  The scenario repository record carries only the service runtime path,
//!  while the live suite holds the real service handle beside the repository and will pass it in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import type { ScenarioService } from './service-model-fixture.ts';
//! ```

/// Import the landing-kill service trait whose stall method the scenarios share.
/// What:
///     `LandingKillService` exposes `stall`,
/// freezing the service with `SIGSTOP`.
/// Why:
///     The landing kill and queued scenarios both need the same stall operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// service.stall()
/// ```
use crate::scenario_arrival_barrier_landing_kill::LandingKillService;

/// Import the live scenario service implementation.
/// What:
///     `ScenarioService` owns the pinned service process and its signal operations.
/// Why:
///     The concrete live implementation delegates its stall and resume to that type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioService } from './service-fixture.ts';
/// ```
use crate::concurrent_service::ScenarioService;

/// What:
///  The service operations the client death scenarios invoke.
/// Why:
///  Workloads receive the live service beside the repository,
///  and controls substitute a recording stand-in without starting a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ClientDeathService { stall(): void; resume(): void }
/// ```
pub trait ClientDeathService: LandingKillService {
    /// What:
    ///  Let a frozen service run again with `SIGCONT`.
    /// Why:
    ///  Queued and after-landing scenarios resume the service after the victim is killed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.resume()
    /// ```
    fn resume(&self) -> Result<(), String>;
}

/// What:
///  Implementation of the service control boundary for the live scenario service.
/// Why:
///  The coordinator passes the live service handle directly without an adapter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ScenarioService.stall(); ScenarioService.resume();
/// ```
impl ClientDeathService for ScenarioService {
    /// What:
    ///  Resume the live service through its own `SIGCONT` method.
    /// Why:
    ///  Reusing the type's method keeps the pinned-process signal path in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.resume()
    /// ```
    fn resume(&self) -> Result<(), String> {
        return ScenarioService::resume(self);
    }
}
