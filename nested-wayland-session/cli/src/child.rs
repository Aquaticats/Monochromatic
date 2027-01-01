//! Spawning and lifecycle of the single hosted client process.
//!
//! The fixture forks exactly one client,
//!  pointed at the nested socket via `WAYLAND_DISPLAY`,
//!  and stops the event loop (propagating the exit code) when that client exits.
//!  Child exit is detected by a periodic calloop timer that polls `try_wait`,
//!  which keeps everything on the event loop's single thread.

/// What:
///      `use std::time::Duration;`.
///  `Duration` is the exit-poll interval.
///  The child `Command` itself is built by the `systemd` module,
///  so it is not named here.
/// Why:
///       Needed to schedule the exit poll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Duration ~ a ms count.
/// ```
use std::{
    ffi::OsStr,
    os::unix::process::ExitStatusExt,
    process::{
        Command,
        ExitStatus,
    },
    time::{
        Duration,
        Instant,
    },
};

/// What:
///      Grouped `use` of the calloop timer types and loop handle.
/// Why:
///       `register_exit_poll` inserts a `Timer` source through the `LoopHandle`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Timer, TimeoutAction, LoopHandle } from "smithay/calloop";
/// ```
use smithay::reexports::calloop::{
    LoopHandle,
    timer::{
        TimeoutAction,
        Timer,
    },
};

/// What:
///      `use anyhow::Result;`.
///  The error channel.
/// Why:
///       `spawn_child` returns `Result`.
use anyhow::Result;

/// Error text that is built only on failure.
use crate::lazy_error_text::with_message;

/// What:
///      `use tracing::{info, warn};`.
///  Structured log macros.
/// Why:
///       Report spawn and exit events.
use tracing::{
    info,
    warn,
};

/// What:
///      `use crate::{state::Compositor, systemd::Isolation};`.
///  Our state type and the CPU-isolation settings.
/// Why:
///       `spawn_child` reads/writes state and builds the child command per the isolation settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Compositor } from "./state"; import { Isolation } from "./systemd";
/// ```
use crate::{
    state::Compositor,
    systemd::Isolation,
};

/// How often to poll the hosted child for exit.
///
/// What:
///      `const POLL_INTERVAL: Duration = Duration::from_millis(200);`.
///  A fixed 200-millisecond interval.
/// Why:
///       Frequent enough to shut down promptly after the app exits,
///  rare enough to cost nothing measurable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL_MS = 200;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(200);

/// Grace period between compositor close request and forced child termination.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(2);

/// Offset the shell convention adds to a signal number in an exit code.
///
/// What:
///      `const SIGNAL_EXIT_CODE_OFFSET: i32 = 128;`.
///  A process killed by signal `n` is reported as `128 + n`,
///  the status shells return for the same event.
/// Why:
///       A signal-killed hosted client must not be reported as a successful run;
///       128 + n is the established non-zero code that names the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNAL_EXIT_CODE_OFFSET = 128;
/// ```
const SIGNAL_EXIT_CODE_OFFSET: i32 = 128;

/// Exit code reported when a wait status carries neither an exit code nor a signal.
///
/// What:
///      `const FALLBACK_EXIT_CODE: i32 = 1;`.
///  The conventional failure status.
/// Why:
///       A status of an unknown shape still must not report success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FALLBACK_EXIT_CODE = 1;
/// ```
const FALLBACK_EXIT_CODE: i32 = 1;

/// Applies child-only Wayland,
/// private session bus and optional private accessibility bus environment.
fn configure_child_environment(
    command: &mut Command,
    socket_name: &OsStr,
    session_bus_address: Option<&str>,
    accessibility_bus_address: Option<&str>,
    gpu_variables: &[(&str, Option<&str>)],
    speaks_text_input: bool,
) {
    // Keep the child on the compositor's device: variables Mesa reads in the client (headless GPU choice only).
    for (name, value) in gpu_variables {
        match value {
            Some(text) => command.env(name, text),
            None => command.env_remove(name),
        };
    }
    command.env("WAYLAND_DISPLAY", socket_name);
    command.env_remove("WAYLAND_SOCKET");
    // Do not let a clipboard library or child GUI fall back to the host X11 display.
    command.env_remove("DISPLAY");
    command.env_remove("XAUTHORITY");
    // What: Remove every toolkit IM module switch for a text-input-v3 input method session.
    // Why: With GTK_IM_MODULE or QT_IM_MODULE set a toolkit loads fcitx's own IM module
    //      instead of speaking text-input-v3 to the compositor.
    if speaks_text_input {
        for name in [
            "GTK_IM_MODULE",
            "QT_IM_MODULE",
            "QT_IM_MODULES",
            "SDL_IM_MODULE",
        ] {
            command.env_remove(name);
        }
    }
    if let Some(address) = session_bus_address {
        command.env("DBUS_SESSION_BUS_ADDRESS", address);
        command.env_remove("DBUS_STARTER_ADDRESS");
        command.env_remove("DBUS_STARTER_BUS_TYPE");
    }
    if let Some(address) = accessibility_bus_address {
        command.env("AT_SPI_BUS_ADDRESS", address);
        // What: Chromium and Electron enable their accessibility tree from this variable.
        // Why: They ignore the true org.a11y.Status properties, so a browser would expose no content.
        command.env("GNOME_ACCESSIBILITY", "1");
        // What: Older Chromium versions read this second accessibility switch.
        // Why: Setting both covers Electron and Chromium builds that check either name.
        command.env("ACCESSIBILITY_ENABLED", "1");
        // What: Drop any inherited bridge switch that turns GTK accessibility off.
        // Why: A screen reader session must publish the hosted app's tree even when the caller disabled it.
        command.env_remove("NO_AT_BRIDGE");
    }
}

/// Spawn the hosted client,
///  pointed at the nested Wayland socket.
///
/// What:
///      `pub fn spawn_child(...) -> Result<()>` receives compositor state,
///           command,
///           isolation,
///           optional private session-bus address,
///           and optional private accessibility-bus address.
/// Why:
///       Launch the one client on nested Wayland and isolated appearance portal
///           rather than host compositor or host Settings portal,
///  and let it find the private accessibility bus without asking the session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnChild(state, command): void { ... }
/// ```
///
/// @example
/// ```ts
/// spawnChild(state, ["music-player", "fixtures"]);
/// ```
pub fn spawn_child(
    state: &mut Compositor,
    command: &[String],
    isolation: &Isolation,
    session_bus_address: Option<&str>,
    accessibility_bus_address: Option<&str>,
) -> Result<()> {
    // What:     `let program = &command[0];`. Borrow the first token (the executable).
    //           `parse_args` guarantees `command` is non-empty, so index 0 is safe.
    // Why:      Names the program to launch and to report in messages.
    let program = &command[0];

    // What:     `let mut cmd = crate::systemd::build_child_command(program, &command[1..],
    //           isolation);`. Build the spawn command: either a `systemd-run --scope`
    //           wrapper (when isolation is enabled and systemd is available) or the app
    //           directly. `program` (a `&String`) coerces to the `&str` the helper takes.
    // Why:      Centralise the isolate-or-degrade decision in one place; `mut` because we
    //           set the Wayland environment on it next.
    let mut cmd = crate::systemd::build_child_command(program, &command[1..], isolation);

    // Point child at nested Wayland and optional private appearance portal only.
    let gpu_variables = state
        .backend
        .child_gpu_environment()
        .map(crate::gpu_choice::child_variables)
        .unwrap_or_default();
    configure_child_environment(
        &mut cmd,
        state.socket_name.as_os_str(),
        session_bus_address,
        accessibility_bus_address,
        &gpu_variables,
        state.input_method.is_some(),
    );

    // What:     `let child = cmd.spawn().with_context(|| format!("failed to spawn {program}"))?;`.
    //           `spawn()` starts the process, returning `io::Result<Child>`;
    //           `.with_context(closure)` lazily attaches a message on error; `?` unwraps
    //           or returns the error.
    // Why:      Actually launch the client, failing cleanly if the binary is missing.
    let child = with_message(
        cmd.spawn(),
        format_args!("failed to spawn hosted client: {program}"),
    )?;

    // What:     `info!(...)`. Log the spawn with the socket the child will use.
    // Why:      Make the wiring visible for debugging.
    info!("spawned hosted client {program} on {:?}", state.socket_name);

    // What:     `state.child = Some(child);`. Store the process handle. `Some(child)`
    //           wraps it in the present variant of `Option`.
    // Why:      The exit-poll timer needs the handle to `try_wait` on.
    state.child = Some(child);

    // What:     `return Ok(());`. Success with unit value.
    // Why:      Signal the spawn succeeded.
    return Ok(());
}

/// What the event loop does when the nested window's close button is pressed.
///
/// What:
///      `pub enum WindowCloseAction { RequestShutdown, StopLoop }`.
///  `RequestShutdown` asks the hosted client to close,
///  and keeps the loop running until the child exits;
///  `StopLoop` ends the loop at once.
/// Why:
///       A live hosted client must be stopped and waited for;
///  only when no child remains may the loop end directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowCloseAction = 'request-shutdown' | 'stop-loop';
/// ```
pub enum WindowCloseAction {
    /// Ask the hosted client to close and let the poll timer wait for it.
    RequestShutdown,
    /// End the event loop now because no hosted client remains.
    StopLoop,
}

/// Decide what a nested-window close request does with the hosted client.
///
/// What:
///      `pub fn window_close_action(hosted_child_running: bool) -> WindowCloseAction`.
///  Returns `RequestShutdown` while a hosted child is present and `StopLoop` otherwise.
/// Why:
///       Stopping the loop drops the child handle without killing the process,
///  so a running hosted app and its wrapper would outlive the compositor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowCloseAction(hostedChildRunning: boolean): WindowCloseAction {
///   return hostedChildRunning ? 'request-shutdown' : 'stop-loop';
/// }
/// ```
pub fn window_close_action(hosted_child_running: bool) -> WindowCloseAction {
    // What:     `if hosted_child_running { return WindowCloseAction::RequestShutdown; }`.
    //           The usual case: a child is still hosted.
    // Why:      Its close request must be sent and its exit awaited.
    if hosted_child_running {
        return WindowCloseAction::RequestShutdown;
    }
    // What:     `return WindowCloseAction::StopLoop;`. No child handle remains.
    // Why:      Nothing would ever stop the loop again, so end it directly.
    return WindowCloseAction::StopLoop;
}

/// Requests graceful xdg-toplevel close and schedules force-stop fallback.
pub fn request_hosted_client_shutdown(state: &mut Compositor) {
    let mut toplevels = Vec::new();
    for window in state.space.elements() {
        if let Some(toplevel) = window.toplevel() {
            toplevels.push(toplevel.clone());
        }
    }
    state.shutdown_deadline = Some(Instant::now() + SHUTDOWN_GRACE);
    if toplevels.is_empty() {
        warn!("no hosted toplevel available for graceful close; scheduling forced shutdown");
        return;
    }
    for toplevel in toplevels {
        toplevel.send_close();
    }
    info!("requested graceful close from hosted client");
}

/// Returns whether pending graceful shutdown passed its fallback deadline.
fn shutdown_expired(
    deadline: Option<Instant>,
    now: Instant,
) -> bool {
    return matches!(deadline, Some(value) if now >= value);
}

/// The exit code the compositor reports for a hosted client's wait status.
///
/// What:
///      `fn reported_exit_code(status: ExitStatus) -> i32`.
///  Returns the child's own code when it exited normally,
///  `128 + signal` when a signal killed it,
///  and `FALLBACK_EXIT_CODE` for a status with neither.
/// Why:
///       `ExitStatus::code` is `None` for a signal-killed process;
///  mapping that to 0 reported success for a client the compositor had to kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportedExitCode(status: ExitStatus): number {
///   if (status.code !== null) return status.code;
///   if (status.signal !== null) return 128 + status.signal;
///   return 1;
/// }
/// ```
fn reported_exit_code(status: ExitStatus) -> i32 {
    // What:     `if let Some(code) = status.code() { return code; }`. A normal exit carries
    //           its own code and is reported unchanged.
    // Why:      Preserve the hosted app's exit status as before.
    if let Some(code) = status.code() {
        return code;
    }
    // What:     `if let Some(signal) = status.signal() { return SIGNAL_EXIT_CODE_OFFSET + signal; }`.
    //           A signal-killed process has no code, only the signal number.
    // Why:      Report a non-zero code in the shell's 128 + signal convention.
    if let Some(signal) = status.signal() {
        return SIGNAL_EXIT_CODE_OFFSET + signal;
    }
    // What:     `return FALLBACK_EXIT_CODE;`. Neither field was available.
    // Why:      Never report success for a status whose fate is unknown.
    return FALLBACK_EXIT_CODE;
}

/// Register the periodic child-exit poll on the event loop.
///
/// The timer callback of the child-exit poll.
///
/// What:
///      `fn on_child_poll_timer(_deadline: Instant, _metadata: &mut (), state: &mut Compositor) -> TimeoutAction`.
///  `poll_child(state)` checks whether the child exited and,
///  if so,
///  stops the loop;
///  `TimeoutAction::ToDuration(POLL_INTERVAL)` tells calloop to reschedule the timer
///  for another `POLL_INTERVAL` from now.
///  The unit-typed `_metadata` is the timer source's metadata slot,
///  which it leaves empty.
/// Why:
///       Keep polling until the loop stops.
///  A named function replaces the closure the timer source took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onChildPollTimer(_deadline, _metadata, state) { pollChild(state); return reschedule(POLL_INTERVAL); }
/// ```
fn on_child_poll_timer(
    _deadline: Instant,
    _metadata: &mut (),
    state: &mut Compositor,
) -> TimeoutAction {
    poll_child(state);
    return TimeoutAction::ToDuration(POLL_INTERVAL);
}

/// What:
///      `pub fn register_exit_poll(loop_handle: &LoopHandle<Compositor>)`.
///  Borrows the loop handle to insert a repeating timer source.
/// Why:
///       Turns "the child exited" into a loop-stopping event without a second thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerExitPoll(loopHandle) { ... }
/// ```
pub fn register_exit_poll(loop_handle: &LoopHandle<Compositor>) {
    // What:     `loop_handle.insert_source(Timer::from_duration(POLL_INTERVAL), |_,
    //           _, state| { ... }).expect(...)`. Registers a timer that first fires after
    //           `POLL_INTERVAL`. The callback receives the fire instant (`_`), metadata
    //           (`_`), and `&mut Compositor` (`state`).
    // Why:      Poll the child on a fixed cadence.
    loop_handle
        .insert_source(Timer::from_duration(POLL_INTERVAL), on_child_poll_timer)
        .expect("failed to register the child-exit poll timer");
}

/// Check whether the hosted child has exited;
///  if so,
///  record its code and stop the loop.
///
/// What:
///      `fn poll_child(state: &mut Compositor)`.
///  Private helper called by the timer.
/// Why:
///       Centralise the try-wait / record-code / stop-loop sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pollChild(state) { ... }
/// ```
fn poll_child(state: &mut Compositor) {
    // What:     `state.a11y.as_ref()` borrows the optional service and locks its mutex so its
    //           helper processes can be checked; `.err()` keeps only the failure.
    // Why:      A helper that exited must end the session with an error naming it.
    let helper_failure = match state.a11y.as_ref() {
        Some(service) => service
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .check_helpers()
            .err(),
        None => None,
    };
    let screen_reader_failure = match state.screen_reader.as_mut() {
        Some(reader) => reader.check_helpers().err().or(helper_failure),
        None => helper_failure,
    };
    if let Some(error) = screen_reader_failure {
        if let Some(child) = state.child.as_mut()
            && let Err(kill_error) = child.kill()
        {
            warn!(%kill_error, "failed to stop the hosted client after a helper exited");
        }
        state.child = None;
        state.fail(error);
        return;
    }
    let force_shutdown = shutdown_expired(state.shutdown_deadline, Instant::now());

    // What:     `let Some(child) = state.child.as_mut() else { return; };`. `as_mut()`
    //           borrows the `Option<Child>` as `Option<&mut Child>`; the `let ... else`
    //           binds the child mutably when present or returns when it is already gone.
    // Why:      Nothing to poll once the child has been cleared.
    let Some(child) = state.child.as_mut() else {
        return;
    };

    // What:     `match child.try_wait() { ... }`. `try_wait()` returns
    //           `io::Result<Option<ExitStatus>>`: `Ok(Some(status))` if exited,
    //           `Ok(None)` if still running, `Err(_)` on a wait error. Pattern-match all
    //           three.
    // Why:      React to each possible state.
    match child.try_wait() {
        Ok(Some(status)) => {
            // What:     `let code = reported_exit_code(status);`. Map the wait status to
            //           a non-zero code when a signal killed the child.
            // Why:      A force-stopped client must not be reported as a successful run.
            let code = reported_exit_code(status);

            // What:     `info!(...)`. Log the exit code, naming the signal when one killed
            //           the child.
            // Why:      Make shutdown visible and explain a 128 + signal status.
            if let Some(signal) = status.signal() {
                info!("hosted client was killed by signal {signal}; reporting exit code {code}");
            } else {
                info!("hosted client exited with code {code}");
            }

            // What:     `state.child_exit_code = Some(code);`. Record it for `main`.
            // Why:      `run` returns this as the program's exit code.
            state.child_exit_code = Some(code);
            state.shutdown_deadline = None;

            // What:     `state.child = None;`. Clear the handle so we stop polling.
            // Why:      The child is reaped; nothing left to wait on.
            state.child = None;

            // What:     `state.loop_signal.stop();`. Ask the event loop to end.
            // Why:      The fixture's job is done when the app exits.
            state.loop_signal.stop();
        }
        Ok(None) => {
            if force_shutdown {
                warn!("hosted client ignored close request; forcing shutdown");
                if let Err(error) = child.kill() {
                    warn!(%error, "failed to force-stop hosted client");
                }
                state.shutdown_deadline = None;
            }
        }
        Err(err) => {
            // What:     `warn!(...)`. Log the wait error.
            // Why:      Surface the unexpected failure.
            warn!("failed to wait on hosted client: {err}");

            // What:     `state.child = None;`. Stop polling a child we cannot wait on.
            // Why:      Avoid looping on a permanent error.
            state.child = None;
            state.shutdown_deadline = None;

            // What:     `state.fail(...)`. Record the wait failure as the session's fatal
            //           error and end the loop; `run` returns it and exits non-zero.
            // Why:      Fail closed with a reported error instead of an unreported success.
            state.fail(
                anyhow::Error::new(err).context("waiting for the hosted client to exit failed"),
            );
        }
    }
}

/// Verifies hosted-child environment isolation.
#[cfg(test)]
#[path = "child_tests.rs"]
mod tests;
