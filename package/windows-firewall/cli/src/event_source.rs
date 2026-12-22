//! What:
//! the Event Log source that makes the service's lifecycle events read as text.
//! Why:
//! without a registered message file,
//! Event Viewer shows every event as `The description for Event ID N cannot be found`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function registerEventSource(): void;
//! function unregisterEventSource(): void;
//! ```

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// registration can fail and its caller needs the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;

/// What:
/// imports `SERVICE_NAME` from the service command module.
/// Why:
/// the Event Log source key is named after the same service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_NAME } from './cmd_service';
/// ```
use crate::cmd_service::SERVICE_NAME;

/// What:
/// `fn register_event_source` registers the Event Log source so lifecycle events render as readable text.
/// Why:
/// `ReportEventW` carries an event ID and not a message;
/// Event Viewer resolves it against a message file registered here.
///
/// `EventCreate.exe` is registered as that message file:
/// it contains a resource whose body is exactly `%1`,
/// so the insertion string is rendered verbatim.
/// This avoids shipping a message-resource DLL for three events and is the same mechanism `eventcreate.exe` itself relies on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerEventSource(): void;
/// ```
pub fn register_event_source() -> Result<()> {
    /// What:
    /// `use windows::Win32::System::Registry::{ ... }` imports the registry handle,
    /// key,
    /// access,
    /// value-type and set/create function names.
    /// Why:
    /// registering the source writes two values into the Event Log application key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // native registry calls would be wrapped by an addon.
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
        RegSetValueExW,
    };
    /// What:
    /// `use windows::core::{ HSTRING, PCWSTR }` imports the owned wide string
    /// and borrowed wide-string pointer types.
    /// Why:
    /// the registry API takes UTF-16 pointers and the values are formatted from `SERVICE_NAME`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // strings cross into the OS as UTF-16 buffers.
    /// ```
    use windows::core::{
        HSTRING,
        PCWSTR,
    };

    // `HSTRING::from(format!(...))` builds the wide registry key path; `HKEY::default()` initializes the handle output.
    let path = HSTRING::from(format!(
        r"SYSTEM\CurrentControlSet\Services\EventLog\Application\{SERVICE_NAME}"
    ));
    let mut key = HKEY::default();

    // SAFETY: `path` outlives the call; `key` receives a handle closed below.
    // What: `unsafe { RegCreateKeyExW(...) }` creates or opens the Event Log key with a mutable handle output; `PCWSTR(path.as_ptr())` borrows the wide path pointer.
    // Why: the two values below must be written under this key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { key, rc } = createRegistryKey(HKEY_LOCAL_MACHINE, path);
    // ```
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
    // What: `.encode_utf16().chain(std::iter::once(0)).collect()` turns the message path into UTF-16 code units and appends a null terminator in one growable vector.
    // Why: Windows registry string values end in a null wide character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const msgFile = [...utf16('%SystemRoot%\\System32\\EventCreate.exe'), 0];
    // ```
    let msg_file: Vec<u16> = r"%SystemRoot%\System32\EventCreate.exe"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // What: `unsafe { std::slice::from_raw_parts(msg_file.as_ptr().cast::<u8>(), msg_file.len() * 2) }` views the UTF-16 buffer as raw bytes for the registry call.
    // Why: `RegSetValueExW` takes a byte buffer and byte length for every value type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const msgBytes = Buffer.from(msgFile.buffer);
    // ```
    let msg_bytes =
        unsafe { std::slice::from_raw_parts(msg_file.as_ptr().cast::<u8>(), msg_file.len() * 2) };

    // Error | Warning | Information.
    // `7` is the bitmask for those three event types and `u32` is the 32-bit unsigned integer type whose siblings are `u16` and `u64`.
    let types: u32 = 7;

    // SAFETY: both buffers outlive their calls and their declared lengths match.
    // What: two `unsafe { RegSetValueExW(...) }` calls write the message file path and supported type mask; `Some(msg_bytes)` and `Some(&types.to_ne_bytes())` lend byte slices and `RegCloseKey(key)` releases the handle.
    // Why: Event Viewer needs both values to render the three service event types.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setRegistryValue(key, 'EventMessageFile', msgBytes);
    // setRegistryValue(key, 'TypesSupported', types);
    // closeRegistryKey(key);
    // ```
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

/// What:
/// `fn unregister_event_source` removes the Event Log source registration.
/// Why:
/// leaving it behind would mean an uninstalled service still had a registry key claiming to describe its events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unregisterEventSource(): void;
/// ```
pub fn unregister_event_source() {
    /// What:
    /// `use windows::Win32::System::Registry::{ HKEY_LOCAL_MACHINE, RegDeleteTreeW }`
    /// imports the registry root and recursive key-delete function.
    /// Why:
    /// the source key and its values can be deleted together in one call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // deleteRegistryTree(HKEY_LOCAL_MACHINE, path);
    /// ```
    use windows::Win32::System::Registry::{
        HKEY_LOCAL_MACHINE,
        RegDeleteTreeW,
    };
    /// What:
    /// `use windows::core::{ HSTRING, PCWSTR }` imports the wide string
    /// and pointer types used by the delete call.
    /// Why:
    /// the delete call takes a borrowed wide path pointer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // strings cross into the OS as UTF-16 buffers.
    /// ```
    use windows::core::{
        HSTRING,
        PCWSTR,
    };

    // `HSTRING::from(format!(...))` builds the same registry key path as registration.
    let path = HSTRING::from(format!(
        r"SYSTEM\CurrentControlSet\Services\EventLog\Application\{SERVICE_NAME}"
    ));
    // SAFETY: `path` outlives the call. Failure is ignored: a leftover key is
    // untidy, not harmful, and must not make uninstall look like it failed.
    // What: `unsafe { let _ = RegDeleteTreeW(...); }` calls the recursive delete with a borrowed wide path pointer and discards the status.
    // Why: uninstall should continue even when the key was already absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tryDeleteRegistryTree(HKEY_LOCAL_MACHINE, path);
    // ```
    unsafe {
        let _ = RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(path.as_ptr()));
    }
}
