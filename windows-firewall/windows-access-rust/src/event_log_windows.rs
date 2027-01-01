//! What:
//!     Reading recent refused connections from the Security log
//!     and watching for new ones without scanning old entries again.
//! Why:
//!     Windows records blocked connections as event 5157 when auditing is on,
//!     and wfwc shows recent ones and reacts to new ones.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function recentRefusedConnections(within: Duration, limit: number): RefusedConnection[]
//! export class RefusedConnectionWatch {
//!   static start(): RefusedConnectionWatch;
//!   nextRefusedConnections(wait: Duration): RefusedConnection[];
//! }
//! ```

/// What:
///     `crate::com::windows_error` turns a Windows error into this crate's error value.
/// Why:
///     Event log calls keep Windows' own message on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsError } from './com.ts';
/// ```
use crate::com::windows_error;
/// What:
///     `crate::drive_mapping_windows::drive_mappings` reads this PC's mounted device paths.
/// Why:
///     Event 5157 names programs by device path and the device list turns that into `C:\...`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { driveMappings } from './drive_mapping_windows.ts';
/// ```
use crate::drive_mapping_windows::drive_mappings;
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     Every event log failure is returned with the operation and Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::event_xml::{ WindowsEvent, parse_event_xml }` reads one rendered event's XML.
/// Why:
///     The event log returns XML text that becomes the named event fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsEvent, parseEventXml } from './event_xml.ts';
/// ```
use crate::event_xml::{
    WindowsEvent,
    parse_event_xml,
};
/// What:
///     `crate::refused_connection::{ REFUSED_CONNECTION_EVENT_ID, RefusedConnection, recent_refused_query, refused_connection_from_event }`
///     build and parse refused connections from event 5157.
/// Why:
///     The query and the field parsing are shared with the Linux tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REFUSED_CONNECTION_EVENT_ID, RefusedConnection, recentRefusedQuery, refusedConnectionFromEvent } from './refused_connection.ts';
/// ```
use crate::refused_connection::{
    RefusedConnection,
    recent_refused_query,
    refused_connection_from_event,
};
/// What:
///     `crate::version_value::string_from_wide_units` decodes the XML text Windows renders as UTF-16.
/// Why:
///     `EvtRender` fills a UTF-16 buffer of event XML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `std::ffi::c_void` is the opaque pointer type the subscription callback context uses.
/// Why:
///     EvtSubscribe passes the watch state to the callback as a raw pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an opaque pointer type.
/// ```
use std::ffi::c_void;
/// What:
///     `std::sync::Mutex` shares the queued event XML between the callback and reader.
/// Why:
///     The event log service runs the callback on another thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a mutex.
/// ```
use std::sync::Mutex;
/// What:
///     `std::time::Duration` names how far back or how long to wait.
/// Why:
///     The recent query takes an age span and the watch takes a wait span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: numbers of milliseconds.
/// ```
use std::time::Duration;
/// What:
///     `windows::Win32::Foundation::{ ERROR_NO_MORE_ITEMS, ERROR_TIMEOUT, HANDLE, WAIT_FAILED, WAIT_OBJECT_0, WIN32_ERROR }`
///     name the wait results and event-log end codes.
/// Why:
///     EvtNext reports the end of a batch as a Win32 error and WaitForSingleObject reports wait states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI constants for Win32 wait and error results.
/// ```
use windows::Win32::Foundation::{
    ERROR_NO_MORE_ITEMS,
    ERROR_TIMEOUT,
    HANDLE,
    WAIT_FAILED,
    WAIT_OBJECT_0,
    WAIT_TIMEOUT,
    WIN32_ERROR,
};
/// What:
///     `windows::Win32::System::EventLog::{ EVT_HANDLE, EvtClose, EvtNext, EvtQuery, EvtQueryChannelPath, EvtQueryReverseDirection, EvtRender, EvtRenderEventXml, EvtSubscribe, EvtSubscribeToFutureEvents }`
///     query,
///     render and subscribe to the Security log.
/// Why:
///     These are the documented Windows event log APIs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows Event Log API.
/// ```
use windows::Win32::System::EventLog::{
    EVT_HANDLE,
    EVT_SUBSCRIBE_NOTIFY_ACTION,
    EvtClose,
    EvtNext,
    EvtQuery,
    EvtQueryChannelPath,
    EvtQueryReverseDirection,
    EvtRender,
    EvtRenderEventXml,
    EvtSubscribe,
    EvtSubscribeActionDeliver,
    EvtSubscribeToFutureEvents,
};
/// What:
///     `windows::Win32::System::Threading::{ CreateEventW, WaitForSingleObject }`
///     create and wait on the signal event an event subscription sets.
/// Why:
///     A subscription signals a Win32 event when new entries arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to Win32 event waiting.
/// ```
use windows::Win32::System::Threading::{
    CreateEventW,
    SetEvent,
    WaitForSingleObject,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend the wide channel and query strings.
/// Why:
///     EvtQuery and EvtSubscribe take UTF-16 channel and XPath strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string types.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `SECURITY_CHANNEL` is the Windows event log channel that records refused connections.
/// Why:
///     Event 5157 is written to the Security log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECURITY_CHANNEL = "Security";
/// ```
const SECURITY_CHANNEL: &str = "Security";
/// What:
///     `NEW_REFUSAL_QUERY` selects event 5157 for future events without a time test.
/// Why:
///     A future-event subscription starts after the query is made,
///     so no time filter is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEW_REFUSAL_QUERY = "*[System[(EventID=5157)]]";
/// ```
const NEW_REFUSAL_QUERY: &str = "*[System[(EventID=5157)]]";
/// What:
///     `BATCH_SIZE` is how many event handles one EvtNext call asks for.
///     `usize` matches array lengths;
///     its sibling `u32` would need a cast at the array boundary.
/// Why:
///     One batch reduces round trips while staying a small fixed stack array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BATCH_SIZE = 64;
/// ```
const BATCH_SIZE: usize = 64;
/// What:
///     `FETCH_TIMEOUT_MS` bounds how long one EvtNext call may wait for events,
///     in milliseconds.
/// Why:
///     A bounded wait keeps a stuck query from blocking the caller forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FETCH_TIMEOUT_MS = 10_000;
/// ```
const FETCH_TIMEOUT_MS: u32 = 10_000;

/// What:
///     `EvtHandle` closes one event log handle when dropped.
/// Why:
///     Query,
///     subscription and event handles must all be closed on every return path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class EvtHandle { close(): void }
/// ```
struct EvtHandle(
    /// The event log handle this value closes on drop.
    EVT_HANDLE,
);

/// The close-on-drop of `EvtHandle`.
impl Drop for EvtHandle {
    /// What:
    ///     `drop` closes the event log handle exactly once.
    /// Why:
    ///     Event log handles leak without this close.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { EvtClose(this.handle); }
    /// ```
    fn drop(&mut self) {
        // SAFETY: the handle came from the event log API and is closed once here.
        let _closed: windows::core::Result<()> = unsafe { EvtClose(self.0) };
    }
}

/// What:
///     `recent_refused_connections` reads refused connections newer than `within`,
///     newest first,
///     at most `limit` of them.
/// Why:
///     `wfwc` shows what Windows refused lately from the Security log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recentRefusedConnections(within: Duration, limit: number): RefusedConnection[]
/// ```
pub fn recent_refused_connections(
    within: Duration,
    limit: usize,
) -> Result<Vec<RefusedConnection>, AccessError> {
    let mappings = drive_mappings()?;
    let query: String = recent_refused_query(within);
    let channel: HSTRING = HSTRING::from(SECURITY_CHANNEL);
    let filter: HSTRING = HSTRING::from(query.as_str());
    let flags: u32 = EvtQueryChannelPath.0 | EvtQueryReverseDirection.0;
    // SAFETY: both wide strings are null-terminated and outlive the call.
    let results: EVT_HANDLE = unsafe {
        EvtQuery(
            None,
            PCWSTR(channel.as_ptr()),
            PCWSTR(filter.as_ptr()),
            flags,
        )
    }
    .map_err(|error| return windows_error("EvtQuery(Security 5157)", &error))?;
    // `EvtHandle` closes the query results handle on every return path.
    let _results: EvtHandle = EvtHandle(results);
    return collect_events(results, limit, &mappings);
}

/// What:
///     `RefusedConnectionWatch` holds one future-event subscription and its signal event.
/// Why:
///     New refusals arrive as Windows signals the subscription instead of rereading the whole log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RefusedConnectionWatch {
///   static start(): RefusedConnectionWatch;
///   nextRefusedConnections(wait: Duration): RefusedConnection[];
/// }
/// ```
pub struct RefusedConnectionWatch {
    /// The event log subscription handle whose callback receives new entries.
    subscription: EVT_HANDLE,
    /// The queue and Win32 signal the callback fills and sets.
    shared: Box<WatchShared>,
}

/// What:
///     `WatchShared` holds the rendered new-event XML queue and the Win32 signal.
/// Why:
///     The event log service calls the subscription callback on its own thread,
///     so the callback hands events over through shared state and a signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchShared = { queue: string[]; signal: HANDLE };
/// ```
struct WatchShared {
    /// Rendered event XML strings not yet read by `next_refused_connections`.
    queue: Mutex<Vec<String>>,
    /// Auto-reset Win32 event set when the queue gains entries.
    signal: HANDLE,
}

/// What:
///     `refusal_event_callback` receives one delivered event,
///     renders it to XML and queues it.
/// Why:
///     The push subscription model calls this function for each new matching event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalEventCallback(action: number, context: WatchShared | null, event: EVT_HANDLE): number
/// ```
unsafe extern "system" fn refusal_event_callback(
    action: EVT_SUBSCRIBE_NOTIFY_ACTION,
    usercontext: *const c_void,
    event: EVT_HANDLE,
) -> u32 {
    if action != EvtSubscribeActionDeliver || usercontext.is_null() {
        return 0;
    }
    // SAFETY: `usercontext` points at the live WatchShared owned by the watch until EvtClose.
    let shared: &WatchShared = unsafe { &*usercontext.cast() };
    // `render_event_xml` copies the event text before the callback returns.
    if let Ok(xml) = render_event_xml(event) {
        // `lock` serialises the callback thread with the reader of the queue.
        let mut queue = shared
            .queue
            .lock()
            .unwrap_or_else(|poisoned| return poisoned.into_inner());
        queue.push(xml);
        // SAFETY: `shared.signal` is a live Win32 event handle owned by the watch.
        let _set: windows::core::Result<()> = unsafe { SetEvent(shared.signal) };
    }
    return 0;
}

/// The constructor,
/// reader and close of `RefusedConnectionWatch`.
impl RefusedConnectionWatch {
    /// What:
    ///     `RefusedConnectionWatch::start` subscribes to future Security event 5157 entries.
    ///     It returns a watch whose next call waits for new entries only.
    /// Why:
    ///     The service needs to be told about new refusals without reading the log again and again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(): RefusedConnectionWatch
    /// ```
    pub fn start() -> Result<Self, AccessError> {
        // `CreateEventW` makes an auto-reset event that starts unsignaled for the callback to set.
        let signal: HANDLE = unsafe { CreateEventW(None, false, false, None) }
            .map_err(|error| return windows_error("CreateEventW(refusal watch)", &error))?;
        let shared: Box<WatchShared> = Box::new(WatchShared {
            queue: Mutex::new(Vec::new()),
            signal,
        });
        let context: *const c_void = (&raw const *shared).cast();
        let channel: HSTRING = HSTRING::from(SECURITY_CHANNEL);
        let filter: HSTRING = HSTRING::from(NEW_REFUSAL_QUERY);
        // SAFETY: the wide strings outlive the call and the context points into `shared`.
        let subscribed = unsafe {
            EvtSubscribe(
                None,
                None,
                PCWSTR(channel.as_ptr()),
                PCWSTR(filter.as_ptr()),
                None,
                Some(context),
                Some(refusal_event_callback),
                EvtSubscribeToFutureEvents.0,
            )
        };
        match subscribed {
            Ok(subscription) => {
                return Ok(Self {
                    subscription,
                    shared,
                });
            }
            Err(error) => {
                crate::com::close_handle(signal);
                return Err(windows_error("EvtSubscribe(Security 5157)", &error));
            }
        }
    }

    /// What:
    ///     `next_refused_connections` waits up to `wait` for new refused connections and returns them.
    ///     It returns an empty list when the wait times out.
    /// Why:
    ///     A caller asks for what arrived since the last call and sleeps only when nothing has.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextRefusedConnections(wait: Duration): RefusedConnection[]
    /// ```
    pub fn next_refused_connections(
        &self,
        wait: Duration,
    ) -> Result<Vec<RefusedConnection>, AccessError> {
        // `try_from` refuses a wait longer than a Win32 millisecond counter can hold.
        let milliseconds: u32 = u32::try_from(wait.as_millis()).unwrap_or(u32::MAX);
        // SAFETY: `signal` is a live Win32 event handle owned by this watch.
        let waited = unsafe { WaitForSingleObject(self.shared.signal, milliseconds) };
        if waited == WAIT_TIMEOUT {
            return Ok(Vec::new());
        }
        if waited == WAIT_FAILED {
            // `from_thread` reads the Win32 error that made the wait fail.
            let error = windows::core::Error::from_thread();
            return Err(windows_error("WaitForSingleObject(refusal watch)", &error));
        }
        if waited != WAIT_OBJECT_0.into() {
            return Err(AccessError::new(
                "waiting for refused connections",
                format!("Windows returned wait value {}", waited.0),
            ));
        }
        // `mem::take` moves the queued XML strings out so the callback can push again.
        let xmls: Vec<String> = {
            let mut queue = self
                .shared
                .queue
                .lock()
                .unwrap_or_else(|poisoned| return poisoned.into_inner());
            std::mem::take(&mut *queue)
        };
        let mappings = drive_mappings()?;
        // `Vec::new()` starts an empty owned list of refused connections.
        let mut found: Vec<RefusedConnection> = Vec::new();
        for xml in xmls {
            let parsed: WindowsEvent = parse_event_xml(xml.as_str());
            if let Some(connection) = refused_connection_from_event(&parsed, &mappings) {
                found.push(connection);
            }
        }
        return Ok(found);
    }
}

/// What:
///     `impl Drop for RefusedConnectionWatch` closes the subscription and its signal event.
/// Why:
///     Both handles must be closed when the watch is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// close(): void { EvtClose(this.subscription); CloseHandle(this.signal); }
/// ```
impl Drop for RefusedConnectionWatch {
    /// What:
    ///     `drop` closes the subscription and the signal event exactly once.
    /// Why:
    ///     Leaked event log subscriptions and event handles stay open in the process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { EvtClose(this.subscription); CloseHandle(this.signal); }
    /// ```
    fn drop(&mut self) {
        // SAFETY: the subscription came from EvtSubscribe and is closed once here.
        let _closed: windows::core::Result<()> = unsafe { EvtClose(self.subscription) };
        crate::com::close_handle(self.shared.signal);
    }
}

/// What:
///     `collect_events` pulls event handles from a query or subscription in batches,
///     renders each to XML and keeps the refused connections up to `limit`.
/// Why:
///     Recent reads and watches both render and parse the events they receive the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectEvents(source: EVT_HANDLE, limit: number, mappings: DeviceMapping[]): RefusedConnection[]
/// ```
fn collect_events(
    source: EVT_HANDLE,
    limit: usize,
    mappings: &[crate::device_map::DeviceMapping],
) -> Result<Vec<RefusedConnection>, AccessError> {
    // `Vec::new()` starts an empty owned list of refused connections.
    let mut found: Vec<RefusedConnection> = Vec::new();
    while found.len() < limit {
        // `[0isize; BATCH_SIZE]` receives the raw event handles EvtNext returns.
        let mut handles: [isize; BATCH_SIZE] = [0isize; BATCH_SIZE];
        let mut returned: u32 = 0;
        // SAFETY: the array's length matches BATCH_SIZE and `returned` receives the count.
        let next = unsafe { EvtNext(source, &mut handles, FETCH_TIMEOUT_MS, 0, &mut returned) };
        if let Err(error) = next {
            if is_event_log_end(&error) {
                break;
            }
            return Err(windows_error("EvtNext(Security 5157)", &error));
        }
        if returned == 0 {
            break;
        }
        // `EvtHandle` closes every event handle in the batch on any return path.
        let events: Vec<EvtHandle> = handles
            .iter()
            .take(returned as usize)
            .map(|raw| return EvtHandle(EVT_HANDLE(*raw)))
            .collect();
        for event in &events {
            if found.len() >= limit {
                break;
            }
            let xml: String = render_event_xml(event.0)?;
            let parsed: WindowsEvent = parse_event_xml(xml.as_str());
            if let Some(connection) = refused_connection_from_event(&parsed, mappings) {
                found.push(connection);
            }
        }
        // A short batch means the source has no more events ready right now.
        if returned < BATCH_SIZE as u32 {
            break;
        }
    }
    return Ok(found);
}

/// What:
///     `is_event_log_end` says whether an EvtNext error means "no more events",
///     either no more items or a wait timeout.
/// Why:
///     EvtNext reports the end of a batch as a Win32 failure code,
///     not an empty result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isEventLogEnd(error: Error): boolean
/// ```
fn is_event_log_end(error: &windows::core::Error) -> bool {
    // `WIN32_ERROR::from_error` recovers the Win32 code from the HRESULT the crate wrapped.
    let Some(code): Option<WIN32_ERROR> = WIN32_ERROR::from_error(error) else {
        return false;
    };
    return code == ERROR_NO_MORE_ITEMS || code == ERROR_TIMEOUT;
}

/// What:
///     `render_event_xml` renders one event handle into its XML text.
/// Why:
///     The event log API gives XML text,
///     which the pure parser turns into event fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderEventXml(event: EVT_HANDLE): string
/// ```
fn render_event_xml(event: EVT_HANDLE) -> Result<String, AccessError> {
    // `0` starts the used byte count and property count EvtRender reports.
    let mut used: u32 = 0;
    let mut properties: u32 = 0;
    // SAFETY: a first call with no buffer only reports the size needed.
    let _probe = unsafe {
        EvtRender(
            None,
            event,
            EvtRenderEventXml.0,
            0,
            None,
            &mut used,
            &mut properties,
        )
    };
    if used == 0 {
        return Err(AccessError::new(
            "rendering an event",
            "Windows reported no event XML bytes".to_string(),
        ));
    }
    // `vec![0u16; ...]` allocates the wide buffer EvtRender fills, rounded up to whole units.
    let mut buffer: Vec<u16> = vec![0u16; (used as usize).div_ceil(2)];
    // SAFETY: the buffer is at least `used` bytes and lives through the call.
    unsafe {
        EvtRender(
            None,
            event,
            EvtRenderEventXml.0,
            used,
            Some(buffer.as_mut_ptr().cast()),
            &mut used,
            &mut properties,
        )
    }
    .map_err(|error| return windows_error("EvtRender(EventXml)", &error))?;
    return Ok(string_from_wide_units(buffer.as_slice()));
}

/// What:
///     `mod tests` declares `src/event_log_windows_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls read and watch a real refusal event on Windows,
///     so they need the Security log and the audit switch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `event_log_windows_tests.rs` beside `event_log_windows.rs`.
/// ```
#[cfg(test)]
#[path = "event_log_windows_tests.rs"]
mod tests;
