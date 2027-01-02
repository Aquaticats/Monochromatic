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
