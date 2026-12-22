//! Windows Event Log,
//! for the handful of events an administrator looks for.
//!
//! The rolling file under `%ProgramData%\wfwc\logs\` is the detailed log and
//! stays the primary sink.
//! This carries only lifecycle and failure events,
//! for two reasons:
//! it is where a Windows administrator looks first,
//! and it survives
//! the log directory being unwritable — which is one of the things worth
//! reporting.
//!
//! # The message-file trick
//!
//! `ReportEventW` does not carry text.
//! It carries an event ID that Event Viewer
//! resolves against a *message file* registered for the source,
//! plus insertion strings substituted into it.
//! A source with no message file renders as
//! "The description for Event ID N cannot be found",
//! which is worse than nothing.
//!
//! Rather than ship a message-resource DLL for three events,
//! wfwc registers `EventCreate.exe` as its message file.
//! That system binary contains a resource
//! whose message body is exactly `%1`,
//! so the insertion string is rendered
//! verbatim.
//! This is the same trick `eventcreate.exe` itself relies on,
//! and it is
//! why event IDs must stay in the 1–1000 range it covers.

use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

use windows::Win32::System::EventLog::{
    DeregisterEventSource,
    EVENTLOG_ERROR_TYPE,
    EVENTLOG_INFORMATION_TYPE,
    EVENTLOG_WARNING_TYPE,
    REPORT_EVENT_TYPE,
    RegisterEventSourceW,
    ReportEventW,
};
use windows::core::{
    HSTRING,
    PCWSTR,
};

pub const SOURCE_NAME: &str = "wfwc";

/// Event IDs.
/// Must stay within EventCreate.exe's message range (1–1000).
pub const EVENT_STARTED: u32 = 1;
pub const EVENT_STOPPED: u32 = 2;
pub const EVENT_FAILED: u32 = 3;

/// Set once the source turns out to be unregistered,
/// so a machine where
/// `service install` predates this feature logs one complaint rather than one
/// per event forever.
static WARNED: AtomicBool = AtomicBool::new(false);

pub fn info(
    id: u32,
    message: &str,
) {
    report(EVENTLOG_INFORMATION_TYPE, id, message);
}

pub fn error(
    id: u32,
    message: &str,
) {
    report(EVENTLOG_ERROR_TYPE, id, message);
}

#[allow(dead_code)]
pub fn warn(
    id: u32,
    message: &str,
) {
    report(EVENTLOG_WARNING_TYPE, id, message);
}

fn report(
    level: REPORT_EVENT_TYPE,
    id: u32,
    message: &str,
) {
    let source = HSTRING::from(SOURCE_NAME);

    // SAFETY: `source` outlives the call. A null server name means the local
    // machine. Returns a null handle if the source is not registered.
    let handle = match unsafe { RegisterEventSourceW(None, PCWSTR(source.as_ptr())) } {
        Ok(h) if !h.is_invalid() => h,
        _ => {
            if !WARNED.swap(true, Ordering::Relaxed) {
                tracing::debug!(
                    "event source `{SOURCE_NAME}` is not registered; \
                     re-run `wfwc service install` to add it"
                );
            }
            return;
        }
    };

    let text = HSTRING::from(message);
    let strings = [PCWSTR(text.as_ptr())];

    // SAFETY: `text` outlives the call, and `strings` has exactly the length
    // declared by the count argument. Failure is ignored deliberately — a service
    // that cannot write to the Event Log must still reconcile the firewall, and
    // there is nowhere better to report the failure to.
    unsafe {
        let _ = ReportEventW(handle, level, 0, id, None, 0, Some(&strings), None);
        let _ = DeregisterEventSource(handle);
    }
}
