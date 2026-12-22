//! What:
//! talking to the background service over its named pipe.
//! Why:
//! every call here is best-effort because the service is an optimisation and not a prerequisite.
//!
//! `wfwc sync` reconciles perfectly well in-process when the service is stopped or not installed,
//! so a failure to reach it is information to report,
//! never a reason to refuse the command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // call(request): Response | null; ping(): string | null;
//! ```

/// What:
/// imports `Duration`,
/// an owned span of time used for the wait deadline.
/// Why:
/// `wait_for_ready` needs a timeout and a poll interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout/Date arithmetic replaces Duration.
/// ```
use std::time::Duration;

/// What:
/// imports the IPC pieces `PIPE_NAME`,
/// `Request`,
/// `Response`,
/// `read_frame` and `write_frame` from `wfwc_core::ipc`.
/// Why:
/// this client opens the shared pipe name and frames one request and one response with the engine's own codec.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PIPE_NAME, readFrame, writeFrame } from './ipc';
/// ```
use wfwc_core::ipc::{
    PIPE_NAME,
    Request,
    Response,
    read_frame,
    write_frame,
};

/// What:
/// `fn call` sends one request to the service and reads one response,
/// returning `None` when the pipe cannot be used.
/// Why:
/// the caller decides whether a missing service means falling back or reporting information.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function call(request: Request): Response | null;
/// ```
pub fn call(request: &Request) -> Option<Response> {
    // A plain File works because the server uses a byte-mode pipe; the framing comes from the explicit length prefix, not from the OS.
    // What: `std::fs::OpenOptions::new().read(true).write(true).open(PIPE_NAME).ok()?` opens the pipe for both directions; `.ok()` converts `Result` to `Option` and `?` returns `None` on failure.
    // Why: a missing, stopped or denied pipe simply means no reply is available.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = tryOpen(PIPE_NAME); if (!file) return null;
    // ```
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(PIPE_NAME)
        .ok()?;

    // What: `write_frame(&mut (&file), request).ok()?` passes a mutable borrow of a reference wrapper to the writer and returns `None` on failure.
    // Why: writing the request is best-effort, so a broken pipe just means the service is unavailable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!tryWriteFrame(file, request)) return null;
    // ```
    write_frame(&mut (&file), request).ok()?;
    // `read_frame(&mut (&file)).ok()` converts the read result to `Option<Response>` and returns it as the tail expression.
    return read_frame(&mut (&file)).ok();
}

/// What:
/// `fn ping` asks the service for its version and returns it only when the reply is the expected `Pong` variant.
/// Why:
/// the version is a cheap sign that the service is alive and serving.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ping(): string | null;
/// ```
pub fn ping() -> Option<String> {
    // `match call(&Request::Ping)` borrows a request value; `Some(Response::Pong { version })` extracts the version, `_` covers every other reply.
    match call(&Request::Ping) {
        Some(Response::Pong {
            version,
        }) => return Some(version),
        _ => return None,
    }
}

/// What:
/// `fn request_sync` asks the service to reconcile now and reports whether it accepted the request.
/// Why:
/// this is what makes `wfwc sync` cheap when the service is running,
/// because the service owns the watch-derived rules and nudging it avoids two processes computing the same plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestSync(): boolean { return call({ kind: 'Sync' })?.kind === 'Synced'; }
/// ```
pub fn request_sync() -> bool {
    // `matches!(call(&Request::Sync), Some(Response::Synced { .. }))` tests the reply pattern without binding its fields.
    return matches!(call(&Request::Sync), Some(Response::Synced { .. }));
}

/// What:
/// `fn wait_for_ready` polls `ping` until the service answers or the timeout passes.
/// Why:
/// a just-started service may need a moment before its pipe accepts requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForReady(timeout: Duration): boolean;
/// ```
pub fn wait_for_ready(timeout: Duration) -> bool {
    // `Instant::now() + timeout` computes the deadline; the loop compares the current instant against it.
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        if ping().is_some() {
            return true;
        }
        // `std::thread::sleep(Duration::from_millis(200))` pauses this thread between probes.
        std::thread::sleep(Duration::from_millis(200));
    }
    return false;
}
