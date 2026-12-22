//! Windows Event Log,
//! for the handful of events an administrator looks for.
//!
//! What:
//!     This module writes the service's few lifecycle and failure records to the Windows Event Log.
//!     It wraps `RegisterEventSourceW`,
//!     `ReportEventW` and `DeregisterEventSource` from the `windows` crate.
//! Why:
//!     An administrator looks in Event Viewer first,
//!     and the Event Log keeps working when the rolling log directory cannot be written.
//!
//! The rolling file under `%ProgramData%\wfwc\logs\` is the detailed log
//! and stays the primary sink.
//! This carries only lifecycle and failure events,
//! for two reasons:
//! it is where a Windows administrator looks first,
//! and it survives the log directory being unwritable — which is one of the things worth reporting.
//!
//! # The message-file trick
//!
//! `ReportEventW` does not carry text.
//! It carries an event ID
//! that Event Viewer resolves against a *message file* registered for the source,
//! plus insertion strings substituted into it.
//! A source with no message file renders as "The description for Event ID N cannot be found",
//! which is worse than nothing.
//!
//! Rather than ship a message-resource DLL for three events,
//! wfwc registers `EventCreate.exe` as its message file.
//! That system binary contains a resource
//! whose message body is exactly `%1`,
//! so the insertion string is rendered verbatim.
//! This is the same trick `eventcreate.exe` itself relies on,
//! and it is why event IDs must stay in the 1–1000 range it covers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // report(level, id, message): call ReportEventW and keep going when it fails.
//! ```

/// Import the two atomic primitives used for the one-warning flag.
/// What:
///     `std::sync::atomic` holds lock-free values that several threads can read and write safely.
///     `AtomicBool` is the atomically updated boolean,
///     and `Ordering` selects how strictly reads and writes are ordered relative to other memory.
///     The sibling integer atomics `AtomicUsize`,
/// `AtomicU32` and `AtomicU64` hold counts instead,
///     while a plain `bool` cannot be shared across threads without a lock.
/// Why:
///     Every failed report checks the same process-wide flag,
///     and `AtomicBool::swap` tells exactly one caller it was the first to flip it.
///     `Ordering::Relaxed` is enough because the flag guards no other data,
///     only whether the one warning was already written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no built-in atomic boolean; a SharedArrayBuffer Int32Array or a Mutex would stand in.
/// const warned = { value: false };
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// Import the Win32 Event Log functions,
/// event-level constants and level type.
/// What:
///     `windows::Win32::System::EventLog` is the raw Win32 Event Log API binding.
///     `RegisterEventSourceW` returns a handle for a named source on a machine,
///     `DeregisterEventSource` releases that handle,
///     and `ReportEventW` writes one record with insertion strings.
///     `EVENTLOG_INFORMATION_TYPE`,
/// `EVENTLOG_WARNING_TYPE` and `EVENTLOG_ERROR_TYPE` are the three levels this crate reports,
///     while `REPORT_EVENT_TYPE` is the type of the level argument they fit.
/// Why:
///     The Win32 API is the only way to add an Event Viewer entry without shipping a message DLL,
///     and the `windows` crate supplies these bindings already checked against the Windows headers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in equivalent: Node can spawn `eventcreate.exe` or call a native addon.
/// ```
use windows::Win32::System::EventLog::{
    DeregisterEventSource,
    EVENTLOG_ERROR_TYPE,
    EVENTLOG_INFORMATION_TYPE,
    EVENTLOG_WARNING_TYPE,
    REPORT_EVENT_TYPE,
    RegisterEventSourceW,
    ReportEventW,
};

/// Import the owned and borrowed Windows UTF-16 string types.
/// What:
///     `HSTRING` is the `windows` crate's owned,
/// reference-counted UTF-16 string.
///     Its sibling `PCWSTR` is a borrowed pointer to a null-terminated UTF-16 buffer.
///     They are needed because Win32 takes wide C strings rather than Rust `str` or `String` values.
/// Why:
///     `HSTRING::from` copies each Rust text value into UTF-16 storage that outlives the API call,
///     and `PCWSTR(source.as_ptr())` lends that buffer to Win32 without transferring ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's TextEncoder with 'utf-16le' produces bytes; Win32 wants a pointer into them plus a terminator.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `SOURCE_NAME` is the Event Log source name,
///     a borrowed `&str` literal `"wfwc"`.
///     Its sibling `String` is an owned growable text buffer,
///     while `&str` is a read-only slice baked into the executable.
/// Why:
///     The name is passed to `RegisterEventSourceW` on every report,
///     and a compiled-in literal needs no allocation or lifetime management.
///     It must match the name the installer registers,
///     because Event Viewer groups entries by this source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_NAME = "wfwc";
/// ```
pub const SOURCE_NAME: &str = "wfwc";

/// What:
///     `EVENT_STARTED` is the unsigned 32-bit event ID `1` for a normal service start.
///     Its siblings are `u64` and `usize` for wider values and `i32` for signed Win32 integers,
///     while `u32` is the width `ReportEventW` accepts for its event ID.
///     It also serves as the header for the event-ID block:
///     `EVENT_STOPPED` is `2` and `EVENT_FAILED` is `3`.
///     All of them must stay within EventCreate.exe's message range (1–1000).
/// Why:
///     Event Viewer looks up the message text by this number,
///     so the three lifecycle events need stable,
///     distinct IDs inside the range the chosen message file covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_STARTED = 1;
/// ```
pub const EVENT_STARTED: u32 = 1;

/// What:
///     `EVENT_STOPPED` is the unsigned 32-bit event ID `2` for a clean service stop.
///     The siblings `u64`,
///     `usize` and `i32` are wider or signed,
///     while `u32` matches the Win32 `ReportEventW` event-ID parameter.
/// Why:
///     A stop record needs its own stable ID inside EventCreate.exe's 1–1000 message range,
///     so Event Viewer can tell it apart from a start or a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_STOPPED = 2;
/// ```
pub const EVENT_STOPPED: u32 = 2;

/// What:
///     `EVENT_FAILED` is the unsigned 32-bit event ID `3` for a refusal or failed startup.
///     The siblings `u64`,
///     `usize` and `i32` are wider or signed,
///     while `u32` matches the Win32 `ReportEventW` event-ID parameter.
/// Why:
///     The failure record needs its own value in the 1–1000 message range,
///     so an administrator can search for the exact reason the service refused to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_FAILED = 3;
/// ```
pub const EVENT_FAILED: u32 = 3;

/// What:
///     `WARNED` is a process-wide `AtomicBool` that starts `false` and becomes `true` after the first warning.
///     `AtomicBool` is used instead of a plain `bool` or `Mutex<bool>` because many threads may report at once without a lock.
///     `AtomicBool::new(false)` is the constructor that fills the atomic with its initial value.
/// Why:
///     Set once the source turns out to be unregistered,
///     so a machine where `service install` predates this feature logs one complaint
///     rather than one per event forever.
///     `Ordering::Relaxed` is enough because the flag protects no other data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let warned = false;
/// ```
static WARNED: AtomicBool = AtomicBool::new(false);

/// What:
///     `info` reports an informational record at `id` with the plain text `message`.
///     It takes `message: &str`,
///     a borrowed string slice,
///     rather than `String`,
///     because it only reads the text during the call and never keeps it.
///     `u32` is used for the event ID instead of `u64`,
///     `usize` or `i32` because Win32 expects that width.
/// Why:
///     The runtime calls this for start and stop entries,
///     and wrapping `report` keeps the level constant with its call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function info(id: number, message: string): void {
///   report(EVENTLOG_INFORMATION_TYPE, id, message);
/// }
/// ```
pub fn info(
    id: u32,
    message: &str,
) {
    // Forward the information level and the caller's message to the shared reporter.
    report(EVENTLOG_INFORMATION_TYPE, id, message);
}

/// What:
///     `error` reports a failure record at `id` with the plain text `message`.
///     It takes `message: &str`,
///     a borrowed slice rather than an owned `String`,
///     since the text is only read here.
///     `u32` matches the event-ID width Win32 expects instead of `u64`,
///     `usize` or `i32`.
/// Why:
///     The runtime calls this when startup is refused or the firewall cannot be reached,
///     so the failure stays visible even if the log file cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function error(id: number, message: string): void {
///   report(EVENTLOG_ERROR_TYPE, id, message);
/// }
/// ```
pub fn error(
    id: u32,
    message: &str,
) {
    // Forward the error level and the caller's message to the shared reporter.
    report(EVENTLOG_ERROR_TYPE, id, message);
}

/// What:
///     `warn` reports a warning record at `id` with the plain text `message`.
///     Its `message: &str` is borrowed rather than an owned `String` for the same read-only call.
///     `u32` is the Win32 event-ID width instead of `u64`,
///     `usize` or `i32`.
/// Why:
///     It keeps the warning level available beside `info` and `error`,
///     and `allow(dead_code)` stays because the current service has no warning-level call yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function warn(id: number, message: string): void {
///   report(EVENTLOG_WARNING_TYPE, id, message);
/// }
/// ```
#[allow(dead_code)]
pub fn warn(
    id: u32,
    message: &str,
) {
    // Forward the warning level and the caller's message to the shared reporter.
    report(EVENTLOG_WARNING_TYPE, id, message);
}

/// What:
///     `report` registers the local `wfwc` event source,
///     writes one record and releases the source again.
///     It takes `level` as the Win32 `REPORT_EVENT_TYPE`,
///     `id` as `u32` and `message` as a borrowed `&str`.
///     It returns nothing;
///     a failed write is deliberately swallowed so logging can never stop the firewall sweeps.
/// Why:
///     Every public helper shares this one FFI sequence,
///     so the source registration,
///     wide-string conversion and cleanup live in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function report(level: number, id: number, message: string): void {
///   // Register the source, write the record, ignore any failure.
/// }
/// ```
fn report(
    level: REPORT_EVENT_TYPE,
    id: u32,
    message: &str,
) {
    // What:     `HSTRING::from(SOURCE_NAME)` copies the Rust `&str` literal into an owned UTF-16 `HSTRING`.
    //           `HSTRING` is the `windows` crate's string wrapper, while its sibling `PCWSTR` only borrows a buffer.
    // Why:      `RegisterEventSourceW` needs a null-terminated UTF-16 string and only reads it during the call,
    //           so this owned buffer can be created once here and borrowed by `PCWSTR`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = new TextEncoder().encode(SOURCE_NAME + "\0");
    // ```
    let source = HSTRING::from(SOURCE_NAME);

    // What:     The `match` below runs `RegisterEventSourceW` inside `unsafe` and reads its `Result`.
    //           `unsafe` says the caller takes responsibility for the raw Win32 contract.
    //           `PCWSTR(source.as_ptr())` borrows the wide buffer as a pointer.
    //           `Ok(h) if !h.is_invalid()` is the success pattern with a guard rejecting a null handle.
    //           The `_` arm catches every other error; `if !WARNED.swap(true, Ordering::Relaxed)` logs only once.
    // Why:      The call is FFI, so it must be `unsafe`.
    //           The source may not be registered on a machine installed before event logging existed,
    //           and `match` turns that ordinary failure into one debug line and an early return.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let handle: number;
    // try { handle = registerEventSource(null, source); }
    // catch { if (!warned) { console.debug("event source is not registered"); warned = true; } return; }
    // ```
    // SAFETY: `source` outlives the call. A null server name means the local
    // machine. Returns a null handle if the source is not registered.
    let handle = match unsafe { RegisterEventSourceW(None, PCWSTR(source.as_ptr())) } {
        // A valid handle means the source exists and the record can be written below.
        Ok(h) if !h.is_invalid() => h,
        // Any registration failure takes this arm; warn once and stop.
        _ => {
            // `swap(true, ...)` flips the flag and returns the previous value,
            // so only the caller that saw `false` writes the one debug message.
            if !WARNED.swap(true, Ordering::Relaxed) {
                // `tracing::debug!` writes the warning to the file log,
                // because the Event Log itself is the thing that is unavailable.
                tracing::debug!(
                    "event source `{SOURCE_NAME}` is not registered; \
                     re-run `wfwc service install` to add it"
                );
            }
            // Early return keeps the failed registration from reaching `ReportEventW`.
            return;
        }
    };

    // What:     `HSTRING::from(message)` converts the caller's borrowed text into the owned UTF-16 form Win32 wants.
    // Why:      `ReportEventW` reads a wide string, and `text` must stay alive until the call finishes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextEncoder().encode(message + "\0");
    // ```
    let text = HSTRING::from(message);
    // What:     `[PCWSTR(text.as_ptr())]` builds a one-element array of borrowed wide-string pointers.
    // Why:      Win32 expects an array of insertion-string pointers plus a count;
    //           our single `%1` message body has exactly one string to substitute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const strings = [pointerTo(text)];
    // ```
    let strings = [PCWSTR(text.as_ptr())];

    // What:     The `unsafe` block calls `ReportEventW` and `DeregisterEventSource` directly.
    //           `Some(&strings)` passes the array as a pointer and `None` says there are no raw data bytes.
    //           `let _ =` discards the `Result` values instead of branching on them.
    // Why:      Both calls are FFI, and both `text` and `strings` outlive them.
    //           A service that cannot write to the Event Log must still reconcile the firewall,
    //           and there is nowhere better to report a logging failure to.
    // Gotcha:   `Some(&strings)` uses the borrow `&`, not a move;
    //           `winapi` wins when it is read before `strings` is dropped at the end of this scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { reportEvent(handle, level, 0, id, null, 0, strings, null); }
    // catch { /* ignore: logging must not stop the sweep */ }
    // finally { deregisterEventSource(handle); }
    // ```
    // SAFETY: `text` outlives the call, and `strings` has exactly the length
    // declared by the count argument. Failure is ignored deliberately — a service
    // that cannot write to the Event Log must still reconcile the firewall, and
    // there is nowhere better to report the failure to.
    unsafe {
        // Write the record; the discarded `Result` means a failed write is ignored.
        let _ = ReportEventW(handle, level, 0, id, None, 0, Some(&strings), None);
        // Release the source handle on every path so the registration does not leak.
        let _ = DeregisterEventSource(handle);
    }
}
