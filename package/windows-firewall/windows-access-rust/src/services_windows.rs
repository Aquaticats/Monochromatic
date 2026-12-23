//! What:
//!     Which Windows services run inside each process,
//!     read from the service control manager.
//! Why:
//!     A shared host such as `svchost.exe` names no service by its file name,
//!     while Windows can say which services its process runs.

/// What:
///     `std::collections::HashMap` maps each process number to the names of its running services.
///     Its sibling `BTreeMap` would add ordering the per-list sort already gives.
/// Why:
///     One lookup gives the services of every listening process at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<number, string[]>()`.
/// ```
use std::collections::HashMap;
/// What:
///     `windows::Win32::System::Services::{ CloseServiceHandle, ENUM_SERVICE_STATUS_PROCESSW, EnumServicesStatusExW, OpenSCManagerW, SC_ENUM_PROCESS_INFO, SC_MANAGER_CONNECT, SC_MANAGER_ENUMERATE_SERVICE, SERVICE_ACTIVE, SERVICE_WIN32 }`
///     open the service database and list active Win32 services with their process numbers.
/// Why:
///     Windows reports service names and process ids through this one enumeration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the service control manager.
/// ```
use windows::Win32::System::Services::{
    CloseServiceHandle,
    ENUM_SERVICE_STATUS_PROCESSW,
    EnumServicesStatusExW,
    OpenSCManagerW,
    SC_ENUM_PROCESS_INFO,
    SC_MANAGER_CONNECT,
    SC_MANAGER_ENUMERATE_SERVICE,
    SERVICE_ACTIVE,
    SERVICE_WIN32,
};
/// What:
///     `windows::core::PCWSTR` passes null wide-string pointers for the local machine and database.
/// Why:
///     Null names ask the service control manager for this computer's active database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string pointer.
/// ```
use windows::core::PCWSTR;

/// What:
///     `EXTRA_SERVICE_BUFFER_BYTES` is room added after the size probe for services that start meanwhile.
/// Why:
///     A service starting between the two enumeration calls would otherwise make the second fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXTRA_SERVICE_BUFFER_BYTES = 4096;
/// ```
const EXTRA_SERVICE_BUFFER_BYTES: u32 = 4096;

/// What:
///     `services_by_process` returns the running Windows services of each process number
///     by the name Windows shows for them,
///     sorted and without repeats,
///     or an empty map when Windows does not tell.
///     A service without such a name is given by its short one.
/// Why:
///     `listening_ports` passes these names on for a shared host,
///     where "RPC Endpoint Mapper" says more to a person than "RpcEptMapper".
///     No failure here may stop the port list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function servicesByProcess(): Map<number, string[]>
/// ```
pub(crate) fn services_by_process() -> HashMap<u32, Vec<String>> {
    // `HashMap::new()` starts an empty map when Windows refuses the enumeration.
    let mut found: HashMap<u32, Vec<String>> = HashMap::new();
    // SAFETY: null machine and database names mean this computer's active service database.
    let access = SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE;
    // `match` keeps the empty map when an ordinary person cannot enumerate services.
    let manager = match unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), access) } {
        Ok(handle) => handle,
        Err(_) => return found,
    };
    // `0` starts the byte count the size probe reports.
    let mut needed: u32 = 0;
    // `0` starts the service count the probe reports.
    let mut count: u32 = 0;
    // SAFETY: a first call with no buffer only reports the size needed.
    let _probe = unsafe {
        EnumServicesStatusExW(
            manager,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_ACTIVE,
            None,
            &mut needed,
            &mut count,
            None,
            PCWSTR::null(),
        )
    };
    // `u64` words keep the records aligned while the byte count is what Windows fills.
    let capacity: u32 = needed.saturating_add(EXTRA_SERVICE_BUFFER_BYTES);
    let words: usize = usize::try_from(capacity).unwrap_or(0).div_ceil(8);
    // `vec![0u64; ...]` allocates zeroed storage the enumeration fills with records and strings.
    let mut storage: Vec<u64> = vec![0u64; words];
    // SAFETY: the byte view covers exactly the storage allocation.
    let bytes: &mut [u8] = unsafe {
        std::slice::from_raw_parts_mut(storage.as_mut_ptr().cast::<u8>(), words.saturating_mul(8))
    };
    // SAFETY: the buffer's length travels with the slice.
    let listed = unsafe {
        EnumServicesStatusExW(
            manager,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_ACTIVE,
            Some(bytes),
            &mut needed,
            &mut count,
            None,
            PCWSTR::null(),
        )
    };
    if listed.is_ok() {
        // SAFETY: on success the buffer starts with `count` records whose names point inside it.
        let records: &[ENUM_SERVICE_STATUS_PROCESSW] = unsafe {
            std::slice::from_raw_parts(
                storage.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(),
                count as usize,
            )
        };
        for record in records {
            // SAFETY: both names are null-terminated strings inside the buffer.
            let display: String = unsafe { record.lpDisplayName.to_string() }.unwrap_or_default();
            let text: String = if display.trim().is_empty() {
                // SAFETY: as for the name Windows shows.
                let Ok(short) = (unsafe { record.lpServiceName.to_string() }) else {
                    continue;
                };
                short
            } else {
                display
            };
            let process_id: u32 = record.ServiceStatusProcess.dwProcessId;
            // `entry(...).or_default().push(...)` adds the name under its process number.
            found.entry(process_id).or_default().push(text);
        }
    }
    // SAFETY: closes the handle opened above once; a failed close needs no action.
    let _closed = unsafe { CloseServiceHandle(manager) };
    for names in found.values_mut() {
        names.sort();
        names.dedup();
    }
    return found;
}

/// What:
///     `mod tests` declares `src/services_windows_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls enumerate the real Windows services of running processes on a Windows machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `services_windows_tests.rs` beside `services_windows.rs`.
/// ```
#[cfg(test)]
#[path = "services_windows_tests.rs"]
mod tests;
