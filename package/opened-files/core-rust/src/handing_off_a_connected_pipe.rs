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
    // What:     `next` is the waiting instance that must exist before the connected one is served.
    // Why:      Every refusal of an instance is tried again while the program still serves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let next: T;
    // while (true) { const created = createNext(); if (created) { next = created; break; } if (stopRequested()) { refuseBusy(connected); return undefined; } }
    // ```
    let next: T = loop {
        // What:     `if let Some(created) = create_next()` takes one created waiting instance.
        // Why:      The loop only leaves once a waiting instance exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (created) break created;
        // ```
        if let Some(created) = create_next() {
            break created;
        }
        // What:     `if stop_requested()` checks whether the running program gave its name up.
        // Why:      Retrying must end when the holder quits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stopRequested()) { refuseBusy(connected); return undefined; }
        // ```
        if stop_requested() {
            // What:     `refuse_busy(connected)` answers the waiting client busy before ending.
            // Why:      No start is left waiting at a closed door.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // refuseBusy(connected); return undefined;
            // ```
            refuse_busy(connected);
            return None;
        }
    };
    // What:     `match spawn_worker(connected)` starts the worker or gets the connection back on refusal.
    // Why:      A refused thread answers busy and the next waiting instance stays for the next start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spawned = spawnWorker(connected);
    // if (!spawned.ok) refuseBusy(spawned.connection);
    // return next;
    // ```
    match spawn_worker(connected) {
        Ok(()) => {}
        Err(busy) => refuse_busy(busy),
    }
    // What:     `Some(next)` hands the waiting instance back to the server loop.
    // Why:      The next later start connects to it while the worker serves this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return next;
    // ```
    return Some(next);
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
