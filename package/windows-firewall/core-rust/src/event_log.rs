//! Asking the Windows event log for events,
//! without Event Viewer.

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
use windows::core::{
    HSTRING,
    PCWSTR,
};

use crate::error::{
    Result,
    WfwcError,
};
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
struct Handle(EVT_HANDLE);

impl Drop for Handle {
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
