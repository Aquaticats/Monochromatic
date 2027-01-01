//! Starts the hosted command once the screen reader is ready.
//!
//! The compositor's event loop must run while Orca starts,
//!  because Orca's Gdk initialization waits for a Wayland roundtrip the compositor serves.
//! Therefore the hosted command is not spawned synchronously in `run`:
//!  it is queued in [`PendingHostedChild`] and a timer spawns it as soon as the screen
//!  reader reports its accessibility event listeners registered.

/// Imports the child process type the pending spawn stores.
use crate::child::spawn_child;

/// Imports the systemd isolation settings carried to the child spawn.
use crate::systemd::Isolation;

/// Imports the compositor state and the control socket protocol response.
use crate::state::Compositor;

/// Imports the calloop loop handle and timer types.
use smithay::reexports::calloop::{
    LoopHandle,
    timer::{
        TimeoutAction,
        Timer,
    },
};

/// Imports the time types used by the timer callback.
use std::time::{
    Duration,
    Instant,
};

/// How often the startup timer checks the screen reader's readiness.
///
/// What:
///      `const READINESS_POLL_INTERVAL: Duration = Duration::from_millis(20)`.
/// Why:
///       Orca registers its listeners about 0.8 s after launch on this host;
///  a 20 ms poll spawns the client promptly without busy spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READINESS_POLL_INTERVAL_MS = 20;
/// ```
const READINESS_POLL_INTERVAL: Duration = Duration::from_millis(20);

/// The hosted command waiting for the screen reader to become ready.
///
/// What:
///      `pub struct PendingHostedChild { ... }`.
///  Owns the child argument vector,
///  the isolation settings,
///  and the two optional private bus addresses the child environment receives.
/// Why:
///       `run` builds these before entering the event loop and the startup timer consumes them
///  after readiness is observed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingHostedChild = {
///   command: string[]; isolation: Isolation;
///   sessionBusAddress?: string; accessibilityBusAddress?: string;
/// };
/// ```
pub struct PendingHostedChild {
    /// Program and arguments of the hosted client.
    pub command: Vec<String>,
    /// Resource isolation settings for the child.
    pub isolation: Isolation,
    /// Private session bus address passed as `DBUS_SESSION_BUS_ADDRESS`.
    pub session_bus_address: Option<String>,
    /// Private accessibility bus address passed as `AT_SPI_BUS_ADDRESS`.
    pub accessibility_bus_address: Option<String>,
}

/// Registers the startup timer that polls the screen reader and spawns the hosted command.
///
/// What:
///      `pub fn register(loop_handle: &LoopHandle<Compositor>)`.
/// Why:
///       Only `--screen-reader` sessions wait for a screen reader;
///  other sessions keep spawning the child synchronously in `run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function register(loopHandle): void {
///   loopHandle.insertSource(Timer.fromDuration(20), onStartupPoll);
/// }
/// ```
pub fn register(loop_handle: &LoopHandle<Compositor>) {
    let inserted = loop_handle.insert_source(
        Timer::from_duration(READINESS_POLL_INTERVAL),
        on_startup_poll,
    );
    if inserted.is_err() {
        tracing::error!("failed to register the screen reader startup timer");
    }
}

/// The startup timer callback:
///  poll readiness and spawn the hosted command when it succeeds.
///
/// What:
///      `fn on_startup_poll(_deadline: Instant, _metadata: &mut (), state: &mut Compositor) -> TimeoutAction`.
/// Why:
///       A named function fills calloop's callback signature without a closure.
fn on_startup_poll(
    _deadline: Instant,
    _metadata: &mut (),
    state: &mut Compositor,
) -> TimeoutAction {
    let readiness = match state.screen_reader.as_mut() {
        Some(reader) => reader.poll_ready(),
        None => {
            return TimeoutAction::Drop;
        }
    };
    match readiness {
        Ok(true) => {
            // What: An input method session waits for fcitx before the hosted program too.
            // Why: The program's first text-input enable is discarded without an input method object.
            if state.input_method.is_some() && !state.ime.ready {
                return TimeoutAction::ToDuration(READINESS_POLL_INTERVAL);
            }
            spawn_pending_child(state);
            return TimeoutAction::Drop;
        }
        Ok(false) => return TimeoutAction::ToDuration(READINESS_POLL_INTERVAL),
        Err(error) => {
            state.fail(error.context("waiting for the Orca screen reader to become ready"));
            return TimeoutAction::Drop;
        }
    }
}

/// Spawns the queued hosted command and records a spawn failure as the session's error.
///
/// What:
///      `fn spawn_pending_child(state: &mut Compositor)`.
/// Why:
///       The timer callback cannot return an error;
///  recording it through `state.fail` ends the loop and returns it from `run`.
fn spawn_pending_child(state: &mut Compositor) {
    let Some(pending) = state.pending_hosted_child.take() else {
        return;
    };
    let spawned = spawn_child(
        state,
        &pending.command,
        &pending.isolation,
        pending.session_bus_address.as_deref(),
        pending.accessibility_bus_address.as_deref(),
    );
    if let Err(error) = spawned {
        state.fail(error);
    }
}
