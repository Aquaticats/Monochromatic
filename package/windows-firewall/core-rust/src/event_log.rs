//! Asking the Windows event log for events,
//! without Event Viewer.

/// What:
///     `use windows::Win32::System::EventLog::{ EVT_HANDLE, EvtClose, EvtNext, EvtQuery, EvtQueryChannelPath, EvtQueryReverseDirection, EvtRender, EvtRenderEventXml, };` imports `EVT_HANDLE`,
///     `EvtClose`,
///     `EvtNext`,
///     `EvtQuery`,
///     `EvtQueryChannelPath`,
///     `EvtQueryReverseDirection`,
///     `EvtRender`,
///     `EvtRenderEventXml` from Microsoft's official `windows` crate binding for `windows::Win32::System::EventLog`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `EVT_HANDLE`,
///     `EvtClose`,
///     `EvtNext`,
///     `EvtQuery`,
///     `EvtQueryChannelPath`,
///     `EvtQueryReverseDirection`,
///     `EvtRender`,
///     `EvtRenderEventXml` for its job:
///     Asking the Windows event log for events,
///     without Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::System::EventLog::{
    EVT_HANDLE,
    EvtClose,
    EvtNext,
    EvtQuery,
    EvtQueryChannelPath,
    EvtQueryReverseDirection,
    EvtRender,
    EvtRenderEventXml,
};
/// What:
///     `use windows::core::{ HSTRING, PCWSTR, };` imports `HSTRING`,
///     `PCWSTR` from Microsoft's official `windows` crate binding for `windows::core`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `HSTRING`,
///     `PCWSTR` for its job:
///     Asking the Windows event log for events,
///     without Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     Asking the Windows event log for events,
///     without Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};
/// What:
///     `use crate::event_xml::{ WindowsEvent, parse, };` imports `WindowsEvent`,
///     `parse` from the sibling module `crate::event_xml` inside this crate.
/// Why:
///     This file needs `WindowsEvent`,
///     `parse` for its job:
///     Asking the Windows event log for events,
///     without Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsEvent, parse } from './event_xml';
/// ```
use crate::event_xml::{
    WindowsEvent,
    parse,
};

/// Events fetched from Windows per call.
const BATCH: usize = 64;
/// How long one fetch may take,
/// in milliseconds.
const FETCH_TIMEOUT_MS: u32 = 10_000;

/// An event log handle that closes itself.
struct Handle(/** event log handle */ EVT_HANDLE);

/// What:
///     `impl Drop for Handle` provides the `Drop` behavior for `Handle`.
/// Why:
///     It releases the resources `Handle` holds when a value of that type goes out of scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Handle implements Drop { /* methods */ }
/// ```
impl Drop for Handle {
    /// What:
    ///     `fn drop(&mut self)` computes `drop` as part of this file.
    /// Why:
    ///     This file needs `drop` to drop as part of its job:
    ///     Asking the Windows event log for events,
    ///     without Event Viewer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function drop(this): void;
    /// ```
    fn drop(&mut self) {
        // SAFETY: the handle came from the event log API and is closed once.
        // A failed close leaves nothing for this process to do.
        let _closed = unsafe { EvtClose(self.0) };
    }
}

/// The newest events in `channel` that match the XPath `query`,
/// newest first,
/// at most `limit`.
pub fn newest(
    channel: &str,
    query: &str,
    limit: usize,
) -> Result<Vec<WindowsEvent>> {
    let path = HSTRING::from(channel);
    let filter = HSTRING::from(query);
    let flags = EvtQueryChannelPath.0 | EvtQueryReverseDirection.0;
    // SAFETY: both strings are null terminated and outlive the call.
    let results = unsafe { EvtQuery(None, PCWSTR(path.as_ptr()), PCWSTR(filter.as_ptr()), flags) }
        .map(Handle)
        .map_err(|error| {
            return WfwcError::Invalid(format!(
                "cannot read the {channel} event log: {}\nhint: reading it needs an administrator terminal",
                error.message()
            ))
        })?;
    let mut events = Vec::new();
    while events.len() < limit {
        let mut handles = [0isize; BATCH];
        let mut returned = 0u32;
        // SAFETY: the array's length travels with it and `returned` receives the count.
        // An error here means there are no more events.
        if unsafe { EvtNext(results.0, &mut handles, FETCH_TIMEOUT_MS, 0, &mut returned) }.is_err()
        {
            break;
        }
        for raw in handles.iter().take(returned as usize) {
            let event = Handle(EVT_HANDLE(*raw));
            if events.len() < limit
                && let Some(xml) = render(&event)
            {
                events.push(parse(&xml));
            }
        }
    }
    return Ok(events);
}

/// One event as XML,
/// or nothing when Windows cannot render it.
fn render(event: &Handle) -> Option<String> {
    let mut used = 0u32;
    let mut properties = 0u32;
    // SAFETY: a first call with no buffer only reports the size needed.
    let _size_probe = unsafe {
        EvtRender(
            None,
            event.0,
            EvtRenderEventXml.0,
            0,
            None,
            &mut used,
            &mut properties,
        )
    };
    let mut buffer = vec![0u16; (used as usize).div_ceil(2)];
    if buffer.is_empty() {
        return None;
    }
    // SAFETY: the buffer is at least `used` bytes, the size just reported.
    unsafe {
        EvtRender(
            None,
            event.0,
            EvtRenderEventXml.0,
            used,
            Some(buffer.as_mut_ptr().cast()),
            &mut used,
            &mut properties,
        )
    }
    .ok()?;
    let end = buffer
        .iter()
        .position(|unit| return *unit == 0)
        .unwrap_or(buffer.len());
    return Some(String::from_utf16_lossy(&buffer[..end]));
}
