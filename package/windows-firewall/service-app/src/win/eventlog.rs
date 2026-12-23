//! What:
//!     Plain failure records in the Windows event log,
//!     and registering or removing the event source on install and remove.
//! Why:
//!     The service says plainly in the event log when it cannot do its work,
//!     keeps quiet otherwise,
//!     and never logs what programs do.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function error(message: string): void
//! export function registerSource(): void
//! export function unregisterSource(): void
//! ```

/// What:
///     `windows::Win32::System::EventLog::{ DeregisterEventSource, EVENTLOG_ERROR_TYPE, RegisterEventSourceW, ReportEventW }`
///     write one failure record to the Application log.
/// Why:
///     An administrator looks in Event Viewer first when the service will not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 event log calls.
/// ```
use windows::Win32::System::EventLog::{
    DeregisterEventSource,
    EVENTLOG_ERROR_TYPE,
    EVENTLOG_INFORMATION_TYPE,
    RegisterEventSourceW,
    ReportEventW,
};
/// What:
///     `windows::Win32::System::Registry::{ HKEY, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, REG_DWORD, REG_EXPAND_SZ, REG_OPTION_NON_VOLATILE, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW }`
///     register the event source's message file and delete that key on removal.
/// Why:
///     Without a message file Event Viewer cannot show the inserted text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 registry calls for the event source key.
/// ```
use windows::Win32::System::Registry::{
    HKEY,
    HKEY_LOCAL_MACHINE,
    KEY_SET_VALUE,
    REG_DWORD,
    REG_EXPAND_SZ,
    REG_OPTION_NON_VOLATILE,
    RegCloseKey,
    RegCreateKeyExW,
    RegDeleteTreeW,
    RegSetValueExW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings.
/// Why:
///     Event log and registry calls take wide text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `SOURCE_NAME` is the event log source the service reports under.
/// Why:
///     One source name groups the service's failure records in Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_NAME = "wfwc";
/// ```
const SOURCE_NAME: &str = "wfwc";
/// What:
///     `EVENT_FAILED` is the event ID for a failure record inside EventCreate.exe's message range.
/// Why:
///     Event Viewer resolves the insertion string through that one ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_FAILED = 3;
/// ```
const EVENT_FAILED: u32 = 3;

/// What:
///     `error` writes one failure record with the plain message as an insertion string.
/// Why:
///     The service calls it only when it cannot do its work,
///     keeping the log otherwise quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function error(message: string): void
/// ```
pub fn error(message: &str) {
    write_event(EVENTLOG_ERROR_TYPE, message);
}

/// What:
///     `notice` writes one plain information record saying a trouble ended.
/// Why:
///     Every trouble gets one line when it begins and one when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notice(message: string): void
/// ```
pub fn notice(message: &str) {
    write_event(EVENTLOG_INFORMATION_TYPE, message);
}

/// What:
///     `write_event` writes one event log record with the plain message as an insertion string.
/// Why:
///     Failures and recoveries share the same source and formatting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeEvent(kind: number, message: string): void
/// ```
fn write_event(
    kind: windows::Win32::System::EventLog::REPORT_EVENT_TYPE,
    message: &str,
) {
    let source: HSTRING = HSTRING::from(SOURCE_NAME);
    // SAFETY: the source string outlives the call; a failed registration skips the write.
    let handle = match unsafe { RegisterEventSourceW(None, PCWSTR(source.as_ptr())) } {
        Ok(handle) if !handle.is_invalid() => handle,
        _ => return,
    };
    let text: HSTRING = HSTRING::from(message);
    let strings: [PCWSTR; 1] = [PCWSTR(text.as_ptr())];
    // SAFETY: the message and pointer array outlive the call and failures are ignored.
    unsafe {
        let _ = ReportEventW(handle, kind, 0, EVENT_FAILED, None, 0, Some(&strings), None);
        let _ = DeregisterEventSource(handle);
    }
}

/// What:
///     `register_source` writes the event source registry key with EventCreate.exe as its message file.
/// Why:
///     Installing the service registers how Event Viewer renders its failure text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerSource(): void
/// ```
pub fn register_source() {
    let path: HSTRING = HSTRING::from(format!(
        r"SYSTEM\CurrentControlSet\Services\EventLog\Application\{SOURCE_NAME}"
    ));
    let mut key: HKEY = HKEY::default();
    // SAFETY: the path outlives the call and the key handle is closed below.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(path.as_ptr()),
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        )
    };
    if status != windows::Win32::Foundation::ERROR_SUCCESS {
        return;
    }
    let message_file: Vec<u16> = r"%SystemRoot%\System32\EventCreate.exe"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: the UTF-16 buffer stays alive for the byte view and length below.
    let message_bytes = unsafe {
        std::slice::from_raw_parts(message_file.as_ptr().cast::<u8>(), message_file.len() * 2)
    };
    let types: u32 = 7;
    let message_name: HSTRING = HSTRING::from("EventMessageFile");
    let types_name: HSTRING = HSTRING::from("TypesSupported");
    // SAFETY: both value buffers match their declared lengths and the key is valid.
    unsafe {
        let _ = RegSetValueExW(
            key,
            PCWSTR(message_name.as_ptr()),
            None,
            REG_EXPAND_SZ,
            Some(message_bytes),
        );
        let _ = RegSetValueExW(
            key,
            PCWSTR(types_name.as_ptr()),
            None,
            REG_DWORD,
            Some(&types.to_ne_bytes()),
        );
        let _ = RegCloseKey(key);
    }
}

/// What:
///     `unregister_source` deletes the event source key when the service is removed.
/// Why:
///     A removed service leaves no source registration behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unregisterSource(): void
/// ```
pub fn unregister_source() {
    let path: HSTRING = HSTRING::from(format!(
        r"SYSTEM\CurrentControlSet\Services\EventLog\Application\{SOURCE_NAME}"
    ));
    // SAFETY: the path outlives the call and failure only leaves an unused key.
    unsafe {
        let _ = RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(path.as_ptr()));
    }
}
