//! What:
//!     The low-level Windows work of setup:
//!     service probe and control,
//!     the install folder's permissions,
//!     and copying the programs.
//! Why:
//!     Setup's decisions stay in pure code while this file holds the Windows calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function serviceState(): ServiceProbe
//! export function setFolderPermissions(folder: string): Result<void, string>
//! ```

/// What:
///     `std::path::{ Path, PathBuf }` are borrowed and owned folder paths.
/// Why:
///     Setup copies programs and checks the install folder through these paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, ERROR_SUCCESS, HANDLE, HLOCAL, LocalFree }`
///     release handles and check success values.
/// Why:
///     SCM handles close,
///     descriptors free and registry results compare against success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and error helpers.
/// ```
use windows::Win32::Foundation::{
    ERROR_SUCCESS,
    HLOCAL,
    LocalFree,
};
/// What:
///     `windows::Win32::Security::Authorization::{ ConvertStringSecurityDescriptorToSecurityDescriptorW,
///     SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW }` set the install folder's protected permissions.
/// Why:
///     Ordinary users must not be able to replace the programs the service runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security descriptor calls.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
    SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};
/// What:
///     `windows::Win32::Security::{ GetSecurityDescriptorDacl, PSECURITY_DESCRIPTOR }` read the DACL from a descriptor.
/// Why:
///     Setting named permissions takes a DACL pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 DACL accessors.
/// ```
use windows::Win32::Security::{
    GetSecurityDescriptorDacl,
    PSECURITY_DESCRIPTOR,
};
/// What:
///     `windows::Win32::System::Services::{ CloseServiceHandle, ControlService, OpenSCManagerW, OpenServiceW,
///     QUERY_SERVICE_CONFIGW, QueryServiceConfigW, QueryServiceStatus, SC_HANDLE, SC_MANAGER_CONNECT,
///     SERVICE_CONTROL_STOP, SERVICE_QUERY_CONFIG, SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START,
///     SERVICE_STATUS, SERVICE_STOP, StartServiceW }` probe and control the wfwc service,
///     with the config block and the stop control code among them.
/// Why:
///     Setup knows whether the service is installed and running and repairs or starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 service control manager calls.
/// ```
use windows::Win32::System::Services::{
    CloseServiceHandle,
    ControlService,
    OpenSCManagerW,
    OpenServiceW,
    QUERY_SERVICE_CONFIGW,
    QueryServiceConfigW,
    QueryServiceStatus,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SERVICE_CONTROL_STOP,
    SERVICE_QUERY_CONFIG,
    SERVICE_QUERY_STATUS,
    SERVICE_RUNNING,
    SERVICE_START,
    SERVICE_STATUS,
    SERVICE_STOP,
    StartServiceW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend wide strings for Windows calls.
/// Why:
///     SCM,
///     registry and permission calls take UTF-16 strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native UTF-16 string helpers.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `SERVICE_NAME` is the service control manager name of the wfwc service.
/// Why:
///     Setup inspects and starts the same service the service-app installs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_NAME = 'wfwc';
/// ```
pub const SERVICE_NAME: &str = "wfwc";
/// What:
///     `FOLDER_SDDL` grants the system account and administrators full control and ordinary users read and run,
///     with inheritance from Program Files blocked.
/// Why:
///     A folder ordinary users cannot write to keeps the service program safe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_SDDL = 'D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)';
/// ```
const FOLDER_SDDL: &str = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)";

/// What:
///     `ServiceProbe` is what the service control manager reports.
/// Why:
///     Setup decides from these plain values whether service items are wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceProbe = { installed: boolean; running: boolean; binary_path: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ServiceProbe {
    /// Whether the service exists.
    pub installed: bool,
    /// Whether the service is running.
    pub running: bool,
    /// The configured binary path text,
    /// when it could be read.
    pub binary_path: String,
}

/// What:
///     `service_probe` opens the service control manager and reads the service state and path.
/// Why:
///     Setup needs to know whether the service is absent,
///     stopped or pointing elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceProbe(): ServiceProbe
/// ```
pub fn service_probe() -> ServiceProbe {
    // SAFETY: A null machine name means the local service control manager.
    let manager_result =
        unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) };
    let Ok(manager) = manager_result else {
        return ServiceProbe::default();
    };
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: The manager handle is valid and the name outlives the call.
    let service_result = unsafe {
        OpenServiceW(
            manager,
            PCWSTR(name.as_ptr()),
            SERVICE_QUERY_STATUS | SERVICE_QUERY_CONFIG,
        )
    };
    // SAFETY: The manager handle opened above is closed once.
    let service: SC_HANDLE = match service_result {
        Ok(value) => value,
        Err(_) => {
            unsafe {
                let _ = CloseServiceHandle(manager);
            }
            return ServiceProbe::default();
        }
    };
    let mut status: SERVICE_STATUS = SERVICE_STATUS::default();
    // SAFETY: The status buffer is valid and the service handle is open.
    let queried = unsafe { QueryServiceStatus(service, &mut status) };
    let running: bool = queried.is_ok() && status.dwCurrentState == SERVICE_RUNNING;
    let mut needed: u32 = 0;
    // SAFETY: The call asks only for the buffer size with no output pointer.
    let size_call = unsafe { QueryServiceConfigW(service, None, 0, &mut needed) };
    let mut binary_path: String = String::new();
    let _ = size_call;
    if needed > 0 {
        // `vec![0u8; needed as usize]` allocates the aligned-enough byte buffer Windows fills.
        let mut buffer: Vec<u8> = vec![0u8; needed as usize];
        let pointer: *mut QUERY_SERVICE_CONFIGW = buffer.as_mut_ptr().cast();
        let mut needed_again: u32 = 0;
        // SAFETY: The buffer is sized by the previous call and the service handle is open.
        let config_result =
            unsafe { QueryServiceConfigW(service, Some(pointer), needed, &mut needed_again) };
        if config_result.is_ok() {
            // SAFETY: The filled structure lives in buffer until the end of this block.
            let config: &QUERY_SERVICE_CONFIGW = unsafe { &*pointer };
            // SAFETY: The pointer is a null-terminated wide string Windows wrote into buffer.
            if let Ok(text) = unsafe { config.lpBinaryPathName.to_string() } {
                binary_path = text;
            }
        }
    }
    // SAFETY: Both handles opened above are closed once.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    return ServiceProbe {
        installed: true,
        running,
        binary_path,
    };
}

/// What:
///     `stop_service_and_wait` asks a running service to stop and waits up to twenty seconds.
/// Why:
///     Replacing the service program needs the old process to release its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopServiceAndWait(): Result<void, string>
/// ```
pub fn stop_service_and_wait() -> Result<(), String> {
    // SAFETY: A null machine name means the local service control manager.
    let manager = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
        .map_err(|error| return format!("cannot open the service manager: {error}"))?;
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: The manager handle is valid and the name outlives the call.
    let service_result = unsafe {
        OpenServiceW(
            manager,
            PCWSTR(name.as_ptr()),
            SERVICE_QUERY_STATUS | SERVICE_STOP,
        )
    };
    let service: SC_HANDLE = match service_result {
        Ok(value) => value,
        Err(error) => {
            // SAFETY: The manager handle opened above is closed once.
            unsafe {
                let _ = CloseServiceHandle(manager);
            }
            return Err(format!("cannot open the wfwc service: {error}"));
        }
    };
    let mut status: SERVICE_STATUS = SERVICE_STATUS::default();
    // SAFETY: The status buffer is valid and the service handle is open.
    let _ = unsafe { ControlService(service, SERVICE_CONTROL_STOP, &mut status) };
    let mut stopped: bool = false;
    for _ in 0..100 {
        let mut current: SERVICE_STATUS = SERVICE_STATUS::default();
        // SAFETY: The status buffer is valid and the service handle is open.
        if unsafe { QueryServiceStatus(service, &mut current) }.is_err() {
            stopped = true;
            break;
        }
        if current.dwCurrentState.0 == 1 {
            stopped = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    // SAFETY: Both handles opened above are closed once.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    if stopping_ok(&stopped) {
        return Ok(());
    }
    return Err(
        "the background service did not stop within 20 seconds. Run wfwc again; if it still fails, restart the PC."
            .to_string(),
    );
}

/// What:
///     `stopping_ok` returns the stop flag as a result for the wait above.
/// Why:
///     The wait result reads plainly at the call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stoppingOk(stopped: boolean): boolean { return stopped; }
/// ```
fn stopping_ok(stopped: &bool) -> bool {
    return *stopped;
}

/// What:
///     `start_service_and_wait` starts the service and waits until it runs.
/// Why:
///     Setup finishes with the background service actually running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startServiceAndWait(): Result<void, string>
/// ```
pub fn start_service_and_wait() -> Result<(), String> {
    // SAFETY: A null machine name means the local service control manager.
    let manager = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
        .map_err(|error| return format!("cannot open the service manager: {error}"))?;
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: The manager handle is valid and the name outlives the call.
    let service_result = unsafe {
        OpenServiceW(
            manager,
            PCWSTR(name.as_ptr()),
            SERVICE_QUERY_STATUS | SERVICE_START,
        )
    };
    let service: SC_HANDLE = match service_result {
        Ok(value) => value,
        Err(error) => {
            // SAFETY: The manager handle opened above is closed once.
            unsafe {
                let _ = CloseServiceHandle(manager);
            }
            return Err(format!("cannot open the wfwc service: {error}"));
        }
    };
    // SAFETY: The service handle is valid and no start arguments are passed.
    let started = unsafe { StartServiceW(service, None) };
    if let Err(error) = started
        && error.code().0 != 0x8007_0420u32 as i32
    {
        // SAFETY: Both handles opened above are closed once.
        unsafe {
            let _ = CloseServiceHandle(service);
            let _ = CloseServiceHandle(manager);
        }
        return Err(format!("cannot start the wfwc service: {error}"));
    }
    let mut running: bool = false;
    for _ in 0..100 {
        let mut current: SERVICE_STATUS = SERVICE_STATUS::default();
        // SAFETY: The status buffer is valid and the service handle is open.
        if unsafe { QueryServiceStatus(service, &mut current) }.is_err() {
            break;
        }
        if current.dwCurrentState == SERVICE_RUNNING {
            running = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    // SAFETY: Both handles opened above are closed once.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    if running {
        return Ok(());
    }
    let reason: Option<String> = crate::win::setup_registry::read_start_failure_reason();
    return match reason {
        Some(text) if !text.trim().is_empty() => Err(format!(
            "the background service did not start: {text}. Run wfwc again; if it still fails, restart the PC."
        )),
        _ => Err(
            "the background service did not start and saved no reason. Run wfwc again; if it still fails, restart the PC."
                .to_string(),
        ),
    };
}

/// What:
///     `set_folder_permissions` applies the protected administrator-write-only DACL to the install folder.
/// Why:
///     Ordinary users must not be able to replace the programs the service runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setFolderPermissions(folder: string): Result<void, string>
/// ```
pub fn set_folder_permissions(folder: &Path) -> Result<(), String> {
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let sddl: HSTRING = HSTRING::from(FOLDER_SDDL);
    // SAFETY: The SDDL text outlives the call and the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    };
    if let Err(error) = converted {
        return Err(format!("cannot build the folder permissions: {error}"));
    }
    let mut dacl_present: windows::core::BOOL = windows::core::BOOL(0);
    let mut dacl: *mut windows::Win32::Security::ACL = std::ptr::null_mut();
    let mut defaulted: windows::core::BOOL = windows::core::BOOL(0);
    // SAFETY: The descriptor came from the conversion and lives until LocalFree below.
    let read = unsafe {
        GetSecurityDescriptorDacl(descriptor, &mut dacl_present, &mut dacl, &mut defaulted)
    };
    if read.is_err() || dacl.is_null() {
        // SAFETY: The descriptor is freed once before returning the failure.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        }
        return Err("cannot read the folder permissions".to_string());
    }
    let path_text: HSTRING = HSTRING::from(folder.to_string_lossy().as_ref());
    // SAFETY: The path and DACL pointers live through the call; the descriptor frees below.
    let applied = unsafe {
        SetNamedSecurityInfoW(
            PCWSTR(path_text.as_ptr()),
            SE_FILE_OBJECT,
            windows::Win32::Security::DACL_SECURITY_INFORMATION
                | windows::Win32::Security::PROTECTED_DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(dacl),
            None,
        )
    };
    // SAFETY: The descriptor came from the conversion and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    if applied != ERROR_SUCCESS {
        return Err(format!("cannot set the folder permissions: {applied:?}"));
    }
    return Ok(());
}

/// What:
///     `copy_file_if_needed` copies one program to the install folder unless both files are already equal.
/// Why:
///     A second setup repairs missing or wrong programs without copying a running file onto itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyFileIfNeeded(source: string, destination: string): Result<void, string>
/// ```
pub fn copy_file_if_needed(
    source: &Path,
    destination: &Path,
) -> Result<(), String> {
    if source == destination {
        return Ok(());
    }
    let source_bytes: Vec<u8> = match std::fs::read(source) {
        Ok(bytes) => bytes,
        Err(error) => return Err(format!("cannot read {}: {error}", source.display())),
    };
    let already: bool = match std::fs::read(destination) {
        Ok(existing) => existing == source_bytes,
        Err(_) => false,
    };
    if already {
        return Ok(());
    }
    if let Err(error) = std::fs::copy(source, destination) {
        return Err(format!(
            "cannot copy the program to {}: {error}",
            destination.display()
        ));
    }
    return Ok(());
}

/// What:
///     `source_program_folder` returns the folder holding the running wfwc programs.
/// Why:
///     Setup copies wfwc and the service beside it from that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceProgramFolder(): Result<string, string>
/// ```
pub fn source_program_folder() -> Result<PathBuf, String> {
    let exe: PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    let folder: Option<&Path> = exe.parent();
    return match folder {
        Some(parent) => Ok(parent.to_path_buf()),
        None => Err("cannot find the folder holding wfwc".to_string()),
    };
}
