//! The Event Log source,
//! so the service's lifecycle events read as text.

use wfwc_core::Result;

use crate::cmd_service::SERVICE_NAME;

/// Register the Event Log source so lifecycle events render as readable text.
///
/// `ReportEventW` carries an event ID,
/// not a message;
/// Event Viewer resolves it
/// against a *message file* registered here.
/// Without one,
/// every event renders as
/// "The description for Event ID N cannot be found",
/// which is worse than no
/// events at all.
///
/// `EventCreate.exe` is registered as that message file:
/// it contains a resource
/// whose body is exactly `%1`,
/// so the insertion string is rendered verbatim.
/// This avoids shipping a message-resource DLL for three events,
/// and is the same
/// mechanism `eventcreate.exe` itself relies on.
pub fn register_event_source() -> Result<()> {
    use windows::Win32::System::Registry::{
        HKEY,
        HKEY_LOCAL_MACHINE,
        KEY_SET_VALUE,
        REG_DWORD,
        REG_EXPAND_SZ,
        REG_OPTION_NON_VOLATILE,
        RegCloseKey,
        RegCreateKeyExW,
        RegSetValueExW,
    };
    use windows::core::{
        HSTRING,
        PCWSTR,
    };

    let path = HSTRING::from(format!(
        r"SYSTEM\CurrentControlSet\Services\EventLog\Application\{SERVICE_NAME}"
    ));
    let mut key = HKEY::default();

    // SAFETY: `path` outlives the call; `key` receives a handle closed below.
    let rc = unsafe {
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
    if rc.is_err() {
        // Not fatal. The service falls back to file logging only, and says so.
        outln!("note: could not register the Event Log source ({rc:?}); file logging still works");
        return Ok(());
    }

    // REG_EXPAND_SZ so %SystemRoot% is resolved at read time — hardcoding
    // C:\Windows would break on a machine installed elsewhere.
    let msg_file: Vec<u16> = r"%SystemRoot%\System32\EventCreate.exe"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let msg_bytes =
        unsafe { std::slice::from_raw_parts(msg_file.as_ptr().cast::<u8>(), msg_file.len() * 2) };

    // Error | Warning | Information.
    let types: u32 = 7;

    // SAFETY: both buffers outlive their calls and their declared lengths match.
    unsafe {
        let _ = RegSetValueExW(
            key,
            PCWSTR(HSTRING::from("EventMessageFile").as_ptr()),
            None,
            REG_EXPAND_SZ,
            Some(msg_bytes),
        );
        let _ = RegSetValueExW(
            key,
            PCWSTR(HSTRING::from("TypesSupported").as_ptr()),
            None,
            REG_DWORD,
            Some(&types.to_ne_bytes()),
        );
        let _ = RegCloseKey(key);
    }

    return Ok(());
}

/// Remove the Event Log source registration.
///
/// Leaving it behind would mean an uninstalled service still had a registry key
/// claiming to describe its events.
pub fn unregister_event_source() {
    use windows::Win32::System::Registry::{
        HKEY_LOCAL_MACHINE,
        RegDeleteTreeW,
    };
    use windows::core::{
        HSTRING,
        PCWSTR,
    };

    let path = HSTRING::from(format!(
        r"SYSTEM\CurrentControlSet\Services\EventLog\Application\{SERVICE_NAME}"
    ));
    // SAFETY: `path` outlives the call. Failure is ignored: a leftover key is
    // untidy, not harmful, and must not make uninstall look like it failed.
    unsafe {
        let _ = RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(path.as_ptr()));
    }
}
