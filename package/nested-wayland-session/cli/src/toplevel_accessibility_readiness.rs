//! Watches the private accessibility bus until a new window's named toplevel appears.
//!
//! A screen-reader session withholds first keyboard focus until the toolkit has exposed the
//! window's accessible object with its name,
//! so the active-state and focused events that focus triggers reach a live object on the screen reader's side.
//! The observation runs on a worker thread with bounded D-Bus steps;
//! the compositor's event loop only reads the shared ready flag from a timer.

/// Imports shared ownership,
///  locking,
///  poison recovery,
///  atomics,
///  and the thread builder.
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
    PoisonError,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// Imports the duration type for the poll,
///  step,
///  and bound values.
use std::time::Duration;

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
};

/// Imports structured logging for worker failures and the matched toplevel.
use tracing::{
    debug,
    info,
};

/// Imports the bounded D-Bus step and connection builder.
use zbus::connection::Builder;

/// Imports the bounded blocking helpers.
use crate::bus_step_bound::{
    BUS_STEP_BOUND,
    block_on_within,
};

/// Imports the reader that lists named toplevels on the accessibility bus.
use crate::a11y_tree::named_toplevels_within;

/// How often the worker thread polls the accessibility bus.
///
/// What:
///      `const PROBE_POLL_INTERVAL: Duration = Duration::from_millis(20);`.
/// Why:
///       A toolkit exposes its window a few milliseconds after the commit;
///  a short interval delivers focus promptly while the timer polls the ready flag separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_POLL_INTERVAL_MS = 20;
/// ```
const PROBE_POLL_INTERVAL: Duration = Duration::from_millis(20);

/// Longest one accessibility query or connection method call may take.
///
/// What:
///      `const PROBE_STEP_BOUND: Duration = Duration::from_millis(500);`.
/// Why:
///       A toolkit that is still mapping can stop answering for a moment;
///  a short step lets the worker stop promptly and retry,
///  and the timer's bound still ends the wait when the application never registers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_STEP_BOUND_MS = 500;
/// ```
const PROBE_STEP_BOUND: Duration = Duration::from_millis(500);

/// What the worker thread has observed.
///
/// What:
///      `struct ToplevelReadinessState { ready: bool, error: Option<String> }`.
///  `ready` becomes true once a matching named toplevel is seen;
///  `error` keeps the latest failed D-Bus step for diagnostics.
/// Why:
///       The compositor timer reads the ready flag without doing any bus work itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToplevelReadinessState = { ready: boolean; error?: string };
/// ```
#[derive(Debug, Default)]
struct ToplevelReadinessState {
    /// Whether a matching named toplevel has appeared.
    ready: bool,
    /// Latest failure from the worker's bus steps if any.
    error: Option<String>,
}

/// Locks the probe state and recovers the value if an earlier lock panicked.
fn lock_state(state: &Mutex<ToplevelReadinessState>) -> MutexGuard<'_, ToplevelReadinessState> {
    return state.lock().unwrap_or_else(PoisonError::into_inner);
}

/// Whether one accessible name satisfies the window's expected title.
///
/// What:
///      `fn toplevel_name_matches(name: &str, expected_name: Option<&str>) -> bool`.
/// Why:
///       An empty accessible name cannot be announced as a window title;
///  when the Wayland title is known,
///  only the matching named toplevel proves this window is ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toplevelNameMatches = (name: string, expected?: string): boolean =>
///   name.length > 0 && (!expected || name === expected);
/// ```
fn toplevel_name_matches(
    name: &str,
    expected_name: Option<&str>,
) -> bool {
    if name.is_empty() {
        return false;
    }
    match expected_name {
        Some(expected) if !expected.is_empty() => return name == expected,
        _ => return true,
    }
}

/// Starts the accessibility toplevel probe and its worker thread.
///
/// What:
///      `pub struct ToplevelAccessibilityProbeStart<'a> { ... }`.
///  Groups the accessibility bus address,
///  the expected accessible window name,
///  and the connection to exclude (the session's own screen reader).
/// Why:
///       One named argument object keeps the three inputs at the call site readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToplevelAccessibilityProbeStart = { accessibilityAddress: string; expectedName?: string; excludedBusName?: string };
/// ```
pub struct ToplevelAccessibilityProbeStart<'a> {
    /// Address of the private accessibility bus the hosted application uses.
    pub accessibility_address: &'a str,
    /// Expected accessible name of the new window when the Wayland title is known.
    pub expected_name: Option<&'a str>,
    /// Bus name to ignore (usually the screen reader's own connection).
    pub excluded_bus_name: Option<&'a str>,
}

/// A running worker thread that watches for a named window toplevel.
///
/// What:
///      `pub struct ToplevelAccessibilityProbe { state, stop }`.
///  Owns the shared state the worker writes and the stop flag Drop sets.
/// Why:
///       Dropping a pending focus stops its worker without joining it on the compositor thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ToplevelAccessibilityProbe { state: SharedState; stop: SharedFlag; isReady(): boolean; }
/// ```
pub struct ToplevelAccessibilityProbe {
    /// Observation state shared with the worker thread.
    state: Arc<Mutex<ToplevelReadinessState>>,
    /// Setting this makes the worker leave its loop.
    stop: Arc<AtomicBool>,
}

/// Reads the named toplevel list until a matching window appears or the probe stops.
///
/// What:
///      `fn run_probe(address, expected_name, excluded_bus_name, state, stop)`.
///  Connects on the worker thread with bounded method calls,
///  polls the accessibility bus at `PROBE_POLL_INTERVAL`,
///  and marks the shared state ready when a matching named toplevel is present.
/// Why:
///       All D-Bus waiting stays off the compositor thread,
///  so mapping other windows and serving Orca's Wayland roundtrips continue while the probe waits.
fn run_probe(
    accessibility_address: String,
    expected_name: Option<String>,
    excluded_bus_name: Option<String>,
    state: Arc<Mutex<ToplevelReadinessState>>,
    stop: Arc<AtomicBool>,
) {
    let builder = Builder::address(accessibility_address.as_str()).method_timeout(PROBE_STEP_BOUND);
    let connected = block_on_within(
        BUS_STEP_BOUND,
        "connecting the toplevel accessibility readiness probe",
        async move {
            return builder.build().await;
        },
    );
    let connection = match connected {
        Ok(connection) => connection,
        Err(error) => {
            let message = format!("{error:#}");
            debug!(%message, "the toplevel accessibility readiness probe could not connect");
            lock_state(&state).error = Some(message);
            return;
        }
    };
    while !stop.load(Ordering::Relaxed) {
        match named_toplevels_within(&connection, excluded_bus_name.as_deref(), PROBE_STEP_BOUND) {
            Ok(toplevels) => {
                let matched = toplevels.iter().any(|toplevel| {
                    return toplevel_name_matches(&toplevel.name, expected_name.as_deref());
                });
                let mut guard = lock_state(&state);
                guard.error = None;
                if matched {
                    guard.ready = true;
                    info!(
                        expected_name = ?expected_name,
                        "the named accessible toplevel appeared on the accessibility bus"
                    );
                    return;
                }
            }
            Err(error) => {
                let message = format!("{error:#}");
                debug!(%message, "reading accessible toplevels while waiting for the new window failed");
                lock_state(&state).error = Some(message);
            }
        }
        std::thread::sleep(PROBE_POLL_INTERVAL);
    }
}

/// Starting the probe and reading what it observed.
impl ToplevelAccessibilityProbe {
    /// Spawns the worker thread that observes the accessibility bus.
    ///
    /// What:
    ///      `pub fn start(start: ToplevelAccessibilityProbeStart<'_>) -> Result<Self>`.
    ///  Copies the inputs into the worker thread and returns at once;
    ///  connecting and polling happen only on that thread.
    /// Why:
    ///       The compositor calls this from a surface commit and must not wait for D-Bus.
    ///
    /// # Errors
    ///
    /// Fails only when the operating system refuses to start the worker thread.
    pub fn start(start: ToplevelAccessibilityProbeStart<'_>) -> Result<Self> {
        let state = Arc::new(Mutex::new(ToplevelReadinessState::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let address = start.accessibility_address.to_owned();
        let expected_name = start.expected_name.map(str::to_owned);
        let excluded_bus_name = start.excluded_bus_name.map(str::to_owned);
        let worker_state = Arc::clone(&state);
        let worker_stop = Arc::clone(&stop);
        let spawned = std::thread::Builder::new()
            .name("nws-toplevel-ready".to_owned())
            .spawn(move || {
                run_probe(
                    address,
                    expected_name,
                    excluded_bus_name,
                    worker_state,
                    worker_stop,
                );
            });
        spawned.context("starting the toplevel accessibility readiness worker thread")?;
        return Ok(Self {
            state,
            stop,
        });
    }

    /// Answers whether a matching named toplevel has appeared,
    ///  without blocking on any D-Bus call.
    ///
    /// What:
    ///      `pub fn is_ready(&self) -> bool`.
    /// Why:
    ///       The compositor's first-focus timer polls this flag on the event-loop thread.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        return lock_state(&self.state).ready;
    }

    /// The latest worker bus error when the last poll failed.
    ///
    /// What:
    ///      `pub fn error(&self) -> Option<String>`.
    /// Why:
    ///       A timed-out first focus logs why the observation never became ready.
    #[must_use]
    pub fn error(&self) -> Option<String> {
        return lock_state(&self.state).error.clone();
    }
}

/// Stops the worker thread when the probe is dropped.
impl Drop for ToplevelAccessibilityProbe {
    /// Sets the stop flag without joining,
    ///  so dropping never blocks the event loop.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Unit tests for the accessibility toplevel readiness probe.
#[cfg(test)]
#[path = "toplevel_accessibility_readiness_tests.rs"]
mod tests;
