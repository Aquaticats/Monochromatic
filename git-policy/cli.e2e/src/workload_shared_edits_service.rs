//! What:
//!  The restart boundary the shared-file pair workload needs from a scenario service.
//! Why:
//!  The pair lands the first agent,
//!  settles its after-commit work and restarts the service so the second agent replays without the first capture stamp.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await service.restart();
//! ```

/// Import the future and pinned-pointer types used by an object-safe async boundary.
/// What:
///     `Future` is a value that resolves later,
///     and `Pin<Box<...>>` keeps the boxed future address stable while it is polled.
/// Why:
///     The workload accepts a real scenario service or a recording test stand-in through one trait object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RestartPromise = Promise<void>;
/// ```
use std::future::Future;
/// What:
/// `Pin` is the wrapper that fixes a value in place so a self-referential async future can be boxed;
/// its sibling a plain reference cannot guarantee the future stays put.
/// Why:
/// the restart boundary returns a boxed pinned future so it can be held as a trait object.
use std::pin::Pin;

/// Import the real scenario commit service whose restart this boundary adapts.
/// What:
///     `ScenarioService` owns the launched wrapper service process and its journal directory.
/// Why:
///     Production callers pass their live service directly and need no wrapper type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioService } from './service-fixture.ts';
/// ```
use crate::concurrent_service::ScenarioService;

/// What:
///  A boxed future for one scenario-service restart.
/// Why:
///  Boxing keeps `SharedEditsService` object safe while the async restart borrows the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RestartFuture = Promise<void>;
/// ```
pub type SharedEditsServiceFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

/// What:
///  The scenario service operation the shared-file pair workload invokes.
/// Why:
///  The pair must restart the service between the two landings while tests can record or refuse the restart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface SharedEditsService { restart(): Promise<void>; }
/// ```
pub trait SharedEditsService: Send + Sync {
    /// What:
    ///  Stop the current scenario service and start a fresh one with no fault.
    /// Why:
    ///  A fresh service remembers no landed capture stamp,
    ///  so replay decides the second prepared change by subsumption and merge.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await service.restart();
    /// ```
    fn restart(&self) -> SharedEditsServiceFuture<'_>;
}

/// What:
///  Adapt the real started scenario service to the workload boundary.
/// Why:
///  Production scenarios own a `ScenarioService` already and should not construct another wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = context.repository.service;
/// await service.restart();
/// ```
impl SharedEditsService for ScenarioService {
    /// What:
    ///  Delegate a plain restart to the scenario service's own lifecycle method.
    /// Why:
    ///  Stop and launch ordering,
    ///  socket probing and startup errors must stay in the service implementation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return service.restart();
    /// ```
    fn restart(&self) -> SharedEditsServiceFuture<'_> {
        // What: Box the async call so the trait method has one concrete return type.
        // Why: `self` is borrowed for the whole restart, and `Box::pin` keeps that future in place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return service.restart();
        // ```
        return Box::pin(async move {
            return ScenarioService::restart(self, None).await;
        });
    }
}
