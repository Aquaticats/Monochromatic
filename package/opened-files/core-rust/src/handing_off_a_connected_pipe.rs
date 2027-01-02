//! What:
//!     Deciding what happens to one connected pipe instance once its next waiting instance is needed.
//! Why:
//!     The Windows pipe server is a thin caller here,
//!     so the ordering and refusal rules are plain Rust tested on every system.

/// What:
///     `hand_off_connected` creates the next waiting pipe instance before it hands `connected` to a worker.
///     `connected` is the pipe that has a later start on it;
///     `create_next` returns the next waiting instance or nothing when its attempt failed;
///     `stop_requested` says whether the running program has given its name up;
///     `spawn_worker` takes the connected instance and answers a refusal by giving it back;
///     `refuse_busy` answers that refused instance and closes it.
/// Why:
///     A waiting instance always exists before the current one is served,
///     a refused thread or instance never ends the service,
///     and a later start gets the busy answer instead of waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOffConnected<T>(
///   connected: T,
///   createNext: () => T | undefined,
///   stopRequested: () => boolean,
///   spawnWorker: (connection: T) => { ok: true } | { ok: false; connection: T },
///   refuseBusy: (connection: T) => void,
/// ): T | undefined
/// ```
pub(crate) fn hand_off_connected<T>(
    connected: T,
    mut create_next: impl FnMut() -> Option<T>,
    stop_requested: impl Fn() -> bool,
    spawn_worker: impl FnOnce(T) -> Result<(), T>,
    refuse_busy: impl FnOnce(T),
) -> Option<T> {
    // What:     `old_code` is a stand-in for today's order: it serves before creating the next instance.
    // Why:      The red tests must compile and fail on the behavior they name before the fix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawnWorker(connected); return createNext(); // wrong order
    // ```
    let _ = stop_requested;
    let _ = refuse_busy;
    let _ = spawn_worker(connected);
    return create_next();
}

/// What:
///     `mod tests` declares the controls for the connected-pipe hand-off rules.
/// Why:
///     The ordering and refusal decisions are plain functions tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `handing_off_a_connected_pipe_tests.rs` beside this file.
/// ```
#[cfg(test)]
#[path = "handing_off_a_connected_pipe_tests.rs"]
mod tests;
