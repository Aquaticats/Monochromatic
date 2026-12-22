//! Which Windows services run inside each process.
//! Many rules name a service rather than a program.

use std::collections::HashMap;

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
use windows::core::PCWSTR;

/// Names of the running services,
/// by process id.
/// Empty when Windows will not say.
pub fn by_process() -> HashMap<u32, Vec<String>> {
    let mut found: HashMap<u32, Vec<String>> = HashMap::new();
    // SAFETY: null machine and database names mean this computer's active database.
    let access = SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE;
    let Ok(manager) = (unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), access) }) else {
        return found;
    };
    let mut needed = 0u32;
    let mut count = 0u32;
    // SAFETY: a first call with no buffer only reports the size needed.
    let _size_probe = unsafe {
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
    // Services can start between the calls, so leave room; u64 keeps the records aligned.
    let mut storage = vec![0u64; (needed as usize + 4096).div_ceil(8)];
    // SAFETY: the byte view covers exactly the storage allocation.
    let bytes = unsafe {
        std::slice::from_raw_parts_mut(storage.as_mut_ptr().cast::<u8>(), storage.len() * 8)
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
        // SAFETY: on success the buffer starts with `count` records whose strings point into it.
        let records = unsafe {
            std::slice::from_raw_parts(
                storage.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(),
                count as usize,
            )
        };
        for record in records {
            // SAFETY: a null terminated string inside the buffer.
            if let Ok(name) = unsafe { record.lpServiceName.to_string() } {
                found
                    .entry(record.ServiceStatusProcess.dwProcessId)
                    .or_default()
                    .push(name);
            }
        }
    }
    // SAFETY: closes the handle opened above, once. A failed close needs no action.
    let _closed = unsafe { CloseServiceHandle(manager) };
    return found;
}
