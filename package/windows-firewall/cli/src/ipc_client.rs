//! Talking to the service over its named pipe.
//!
//! Every call here is best-effort.
//! The service is an optimisation,
//! not a prerequisite:
//! `wfwc watch sync` reconciles perfectly well in-process when the
//! service is stopped or not installed,
//! so a failure to reach it is information
//! to report,
//! never a reason to refuse the command.

use std::time::Duration;

use wfwc_core::ipc::{
    PIPE_NAME,
    Request,
    Response,
    read_frame,
    write_frame,
};

/// Send one request and read one response.
///
/// Returns `None` when the service cannot be reached — not installed,
/// stopped,
/// or the caller is not an Administrator (the pipe's DACL admits only
/// LocalSystem and Administrators,
/// so an unelevated caller simply cannot open
/// it).
/// The caller decides what to do about that.
pub fn call(request: &Request) -> Option<Response> {
    // A plain File works because the server uses a byte-mode pipe; the framing
    // comes from the explicit length prefix, not from the OS.
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(PIPE_NAME)
        .ok()?;

    write_frame(&mut (&file), request).ok()?;
    return read_frame(&mut (&file)).ok();
}

/// Is the service running and listening?
pub fn ping() -> Option<String> {
    match call(&Request::Ping) {
        Some(Response::Pong {
            version,
        }) => return Some(version),
        _ => return None,
    }
}

/// Ask the service to reconcile now,
/// rather than waiting for its timer.
///
/// This is what makes `wfwc watch sync` cheap when the service is running:
/// the service owns the watch-derived rules,
/// so nudging it avoids two processes
/// computing the same plan and contending for the reconcile lock.
pub fn request_sync() -> bool {
    return matches!(call(&Request::Sync), Some(Response::Synced { .. }));
}

/// Wait briefly for the service to become reachable,
/// e.g. just after starting it.
pub fn wait_for_ready(timeout: Duration) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        if ping().is_some() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    return false;
}
