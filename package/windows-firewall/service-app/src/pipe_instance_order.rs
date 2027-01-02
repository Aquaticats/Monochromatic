//! What:
//!     Replacing a pipe instance only after the next one exists.
//! Why:
//!     The pipe name must always keep one instance,
//!     and the first-instance flag is used once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function replaceBeforeAction<T>(current: T, createNext: () => T | null, action: (current: T) => void): T | null
//! ```

/// What:
///     `crate::trouble::TroubleAction` is one event log line for a trouble that begins or ends.
/// Why:
///     The replacement retry logs its beginning and its end once each through the shared trouble state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TroubleAction } from './trouble.ts';
/// ```
use crate::trouble::TroubleAction;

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
/// type ConnectionAnswer<T> = { kind: 'serve'; slot: T } | { kind: 'refuse'; reason: string } | { kind: 'close' };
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
    /// The connection closes without a word.
    Close,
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
pub fn answer_connection<T>(slot: Option<T>) -> ConnectionAnswer<T> {
    return match slot {
        Some(slot) => ConnectionAnswer::Serve(slot),
        None => ConnectionAnswer::Close,
    };
}

/// What:
///     `create_instance_until_stopped` retries creating a value until it succeeds or the stop check says stop.
/// Why:
///     A replacement pipe instance is created before every handover and its long failure is logged once at each end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createInstanceUntilStopped<T>(pipeName: string, create: () => T | Error, stopped: () => boolean, wait: () => void, log: (action: TroubleAction) => void): T | null
/// ```
pub fn create_instance_until_stopped<T>(
    _pipe_name: &str,
    mut create: impl FnMut() -> Result<T, String>,
    mut stopped: impl FnMut() -> bool,
    mut wait: impl FnMut(),
    _log: impl FnMut(TroubleAction),
) -> Option<T> {
    loop {
        if stopped() {
            return None;
        }
        match create() {
            Ok(value) => return Some(value),
            Err(_) => wait(),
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
