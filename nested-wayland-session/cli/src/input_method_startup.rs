//! Starts the hosted command only once the input method is ready.
//!
//! Fcitx connects to the nested display as its own Wayland client and needs the compositor's
//!  event loop to answer its registry roundtrip and create its input method object.
//! The hosted command is therefore queued and spawned by a timer once an input method has
//!  created `zwp_input_method_v2`,
//!  so the program's first text-input enable reaches it.

/// Starting the hosted command once the input method is ready.
use crate::child::spawn_child;
/// The compositor state.
use crate::state::Compositor;

/// Imports calloop's loop handle and timer types.
use smithay::reexports::calloop::{
    LoopHandle,
    timer::{
        TimeoutAction,
        Timer,
    },
};

/// Time between readiness checks.
use std::time::{
    Duration,
    Instant,
};

/// How often the startup timer checks whether the input method created its object.
///
/// What:
///      `const POLL_INTERVAL: Duration = Duration::from_millis(20)`.
/// Why:
///       Fcitx creates its input method within a second of the launcher handing it the
///  connection;
///      a 20 ms poll starts the program promptly without busy spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL_MS = 20;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// Longest wait for the input method to create its object.
///
/// What:
///      `const READY_BOUND: Duration = Duration::from_secs(10)`.
/// Why:
///       A missing or broken fcitx must end the session with an error naming it
///  instead of waiting forever before the hosted program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READY_BOUND_MS = 10_000;
/// ```
const READY_BOUND: Duration = Duration::from_secs(10);

/// Register the input method startup timer.
///
/// What:
///      `pub fn register(loop_handle: &LoopHandle<Compositor>)`.
/// Why:
///       Called when `--input-method` is given and no screen reader already owns the
///  pending-child timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerInputMethodStartup(loopHandle) { loopHandle.insertSource(Timer.fromDuration(POLL), onPoll); }
/// ```
pub fn register(loop_handle: &LoopHandle<Compositor>) {
    let deadline = Instant::now() + READY_BOUND;
    let inserted = loop_handle.insert_source(
        Timer::from_duration(POLL_INTERVAL),
        move |_deadline: Instant, _metadata: &mut (), state: &mut Compositor| {
            return on_startup_poll(deadline, state);
        },
    );
    if inserted.is_err() {
        tracing::error!("failed to register the input method startup timer");
    }
}

/// Spawn the queued hosted command once fcitx's input method object exists.
///
/// What:
///      `fn on_startup_poll(deadline: Instant, state: &mut Compositor) -> TimeoutAction`.
/// Why:
///       The timer callback cannot return an error;
///  a timeout is recorded through `state.fail` and ends the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onStartupPoll(deadline, state) { if (!state.ime.ready) { if (now >= deadline) state.fail(...); return ToDuration(20); } spawnPendingChild(state); return Drop; }
/// ```
fn on_startup_poll(
    deadline: Instant,
    state: &mut Compositor,
) -> TimeoutAction {
    if !state.ime.ready {
        if Instant::now() >= deadline {
            state.fail(anyhow::anyhow!(
                "the input method did not create zwp_input_method_v2 within {READY_BOUND:?}; \
                 check that fcitx started on the session's private bus"
            ));
            return TimeoutAction::Drop;
        }
        return TimeoutAction::ToDuration(POLL_INTERVAL);
    }
    spawn_pending_child(state);
    return TimeoutAction::Drop;
}

/// Spawn the queued hosted command and record a spawn failure as the session's error.
///
/// What:
///      `fn spawn_pending_child(state: &mut Compositor)`.
/// Why:
///       Sharing the pending child record with the screen reader startup keeps one spawn path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnPendingChild(state) { const pending = state.pendingHostedChild; if (!pending) return; state.pendingHostedChild = undefined; const result = spawnChild(state, pending); if (result.error) state.fail(result.error); }
/// ```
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
