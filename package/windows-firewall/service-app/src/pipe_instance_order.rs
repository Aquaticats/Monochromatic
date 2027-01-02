//! What:
//!     The pipe listener's decisions that compile without Windows:
//!     replacing an instance only after the next one exists,
//!     refusing a client at the connection cap,
//!     and logging a replacement failure once at each end.
//! Why:
//!     The pure rules can be pinned by Linux tests without a Windows machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function replaceBeforeAction<T>(current: T, createNext: () => T | null, action: (current: T) => void): T | null
//! ```

/// What:
///     `crate::trouble::{ TroubleAction, Troubles }` are one event log line for a trouble
///     and the shared state that remembers which troubles are active.
/// Why:
///     The replacement retry logs its beginning and its end once each through the shared trouble state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TroubleAction, Troubles } from './trouble.ts';
/// ```
use crate::trouble::{
    TroubleAction,
    Troubles,
};
/// What:
///     `AtomicU8` holds the one state a queued request has:
///     queued,
///     taken or withdrawn.
/// Why:
///     The runtime and its worker decide without a lock whether a request may still run or is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Atomics on a shared byte.
/// ```
use std::sync::atomic::{
    AtomicU8,
    Ordering,
};

/// What:
///     `REQUEST_QUEUED` is a request waiting for the runtime loop to take it.
/// Why:
///     A request withdrawn before it is taken can never run later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REQUEST_QUEUED = 0;
/// ```
pub const REQUEST_QUEUED: u8 = 0;
/// What:
///     `REQUEST_TAKEN` is a request the runtime loop has started to handle.
/// Why:
///     A taken request runs to its end although its client has gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REQUEST_TAKEN = 1;
/// ```
pub const REQUEST_TAKEN: u8 = 1;
/// What:
///     `REQUEST_WITHDRAWN` is a request the worker refused before the loop took it.
/// Why:
///     The runtime skips a withdrawn request,
///     so nothing happens behind the client's back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REQUEST_WITHDRAWN = 2;
/// ```
pub const REQUEST_WITHDRAWN: u8 = 2;

/// What:
///     `TAKING_REQUEST_LIMIT_SECONDS` is how long the worker waits for the runtime loop to take a request.
/// Why:
///     The measured service answers within 0.8 s after start and applies a folder block or its undo in 1.2 to 1.7 s,
///     while a client reads each reply within 10 s,
///     so 5 s leaves room for the loop and the client's own bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKING_REQUEST_LIMIT_SECONDS = 5;
/// ```
pub const TAKING_REQUEST_LIMIT_SECONDS: u64 = 5;
/// What:
///     `STILL_WORKING_QUIET_SECONDS` is how long a taken request stays quiet before the worker says it is still worked on again.
/// Why:
///     The raised copy sends heartbeats every 2 s and a client reads each reply within 10 s,
///     so a still-working word every 2 s keeps the real answer coming however long the work takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STILL_WORKING_QUIET_SECONDS = 2;
/// ```
pub const STILL_WORKING_QUIET_SECONDS: u64 = 2;

/// What:
///     `take_request` marks a queued request taken by the runtime loop.
/// Why:
///     Only one side moves a request out of queued,
///     so a withdrawn request never runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeRequest(state: AtomicU8): boolean
/// ```
pub fn take_request(state: &AtomicU8) -> bool {
    return state
        .compare_exchange(
            REQUEST_QUEUED,
            REQUEST_TAKEN,
            Ordering::SeqCst,
            Ordering::SeqCst,
        )
        .is_ok();
}

/// What:
///     `withdraw_request` marks a queued request withdrawn before the runtime loop took it.
/// Why:
///     A refusal for a request never taken must stand:
///     the runtime later skips it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withdrawRequest(state: AtomicU8): boolean
/// ```
pub fn withdraw_request(state: &AtomicU8) -> bool {
    return state
        .compare_exchange(
            REQUEST_QUEUED,
            REQUEST_WITHDRAWN,
            Ordering::SeqCst,
            Ordering::SeqCst,
        )
        .is_ok();
}

/// What:
///     `request_is_taken` tells whether the runtime loop took the request.
/// Why:
///     The worker chooses between saying it was not taken and saying it is still being worked on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestIsTaken(state: AtomicU8): boolean
/// ```
pub fn request_is_taken(state: &AtomicU8) -> bool {
    return state.load(Ordering::SeqCst) == REQUEST_TAKEN;
}

/// What:
///     `request_not_taken_refusal` is the plain sentence a client hears when the loop never took its request.
/// Why:
///     The request was withdrawn,
///     so the client learns that nothing was done and how to mend a stuck service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestNotTakenRefusal(): string
/// ```
pub fn request_not_taken_refusal() -> String {
    return format!(
        "the service did not take your request within {TAKING_REQUEST_LIMIT_SECONDS} seconds, so nothing was done and the request was withdrawn; type wfwc to repair a stuck service"
    );
}

/// What:
///     `replace_before_action` creates the next value before handing the current one over or closing it.
/// Why:
///     Every path keeps a waiting instance and never leaves a gap in the pipe name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceBeforeAction<T>(current: T, createNext: () => T | null, action: (current: T) => void): T | null
/// ```
pub fn replace_before_action<T>(
    current: T,
    create_next: impl FnOnce() -> Option<T>,
    action: impl FnOnce(T),
) -> Option<T> {
    let next: Option<T> = create_next();
    action(current);
    return next;
}

/// What:
///     `BUSY_REFUSAL` is the plain sentence a client gets when every connection place is taken.
/// Why:
///     One sentence names the busy service in every refusal frame and matches `ClientError::Busy`'s words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUSY_REFUSAL = 'the service is busy';
/// ```
pub const BUSY_REFUSAL: &str = "the service is busy";

/// What:
///     `ConnectionAnswer` is what the listener does with one client's place request:
///     serve it with the acquired place,
///     or answer it with a refusal.
///     Its sibling is a bare `Option`,
///     which could not carry the refusal text.
/// Why:
///     The busy refusal is decided apart from Windows so a Linux control can pin it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectionAnswer<T> = { kind: 'serve'; slot: T } | { kind: 'refuse'; reason: string };
/// ```
pub enum ConnectionAnswer<T> {
    /// The client holds a place and gets a worker.
    Serve(
        /// The acquired connection place.
        T,
    ),
    /// The client hears why the service cannot take it.
    Refuse(
        /// The plain refusal sentence.
        &'static str,
    ),
}

/// What:
///     `answer_connection` decides whether a client with or without a place is served or refused.
/// Why:
///     A client at the global or per-user cap gets a busy refusal instead of a silent close.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerConnection<T>(slot: T | null): ConnectionAnswer<T>
/// ```
pub fn answer_connection<T>(place: Option<T>) -> ConnectionAnswer<T> {
    return match place {
        Some(acquired) => ConnectionAnswer::Serve(acquired),
        None => ConnectionAnswer::Refuse(BUSY_REFUSAL),
    };
}

/// What:
///     `create_instance_until_stopped` retries creating a value until it succeeds or the stop check says stop.
/// Why:
///     A replacement pipe instance is created before every handover,
///     and its long failure is logged once at each end through the trouble state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createInstanceUntilStopped<T>(pipeName: string, create: () => T | Error, stopped: () => boolean, wait: () => void, log: (action: TroubleAction) => void): T | null
/// ```
pub fn create_instance_until_stopped<T>(
    pipe_name: &str,
    mut create: impl FnMut() -> Result<T, String>,
    mut stopped: impl FnMut() -> bool,
    mut wait: impl FnMut(),
    mut log: impl FnMut(TroubleAction),
) -> Option<T> {
    // What: `Troubles::default()` creates the empty active-trouble map.
    // Why: Repeated refusals must log once at their start and once at their end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const troubles = new Troubles();
    // ```
    let mut troubles: Troubles = Troubles::default();
    // What: `format!` builds this channel's trouble key from the pipe name.
    // Why: The two pipe channels log separately and a recovery names its own channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = `pipe instance ${pipeName}`;
    // ```
    let key: String = format!("pipe instance {pipe_name}");
    loop {
        if stopped() {
            return None;
        }
        match create() {
            Ok(value) => {
                for action in troubles.observe(key.as_str(), None) {
                    log(action);
                }
                return Some(value);
            }
            Err(error) => {
                for action in troubles.observe(key.as_str(), Some(error.as_str())) {
                    log(action);
                }
                wait();
            }
        }
    }
}

/// What:
///     `mod tests` declares the sidecar pipe replacement controls.
/// Why:
///     The ordering rule is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `pipe_instance_order_tests.rs` beside `pipe_instance_order.rs`.
/// ```
#[cfg(test)]
#[path = "pipe_instance_order_tests.rs"]
mod tests;
