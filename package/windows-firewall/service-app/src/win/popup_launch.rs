//! What:
//!     Starting one program under a chosen token in the person's desktop session,
//!     with an explicit clean environment block and only named inheritable handles.
//! Why:
//!     The service starts the window and the permission command without handing either
//!     anything another local user controls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function startProcess(token: HANDLE, applicationPath: string, commandLine: string,
//!   workingDirectory: string, stdHandles: [HANDLE, HANDLE, HANDLE] | null): ProcessInformation
//! ```

/// What:
///     `std::mem::size_of` returns the byte size of Win32 startup structures.
/// Why:
///     `STARTUPINFOW.cb` and the attribute list size must be exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Buffer.byteLength` of a fixed C struct.
/// ```
use std::mem::size_of;

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, DUPLICATE_HANDLE_OPTIONS, DuplicateHandle, HANDLE }` duplicate and close process handles.
/// Why:
///     Both worker threads and the runtime own handles to the process they watch or end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle calls.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    DUPLICATE_HANDLE_OPTIONS,
    DuplicateHandle,
    HANDLE,
};
/// What:
///     `windows::Win32::Security::SECURITY_ATTRIBUTES` describes an inheritable pipe end.
/// Why:
///     Only the three standard handles the window inherits carry the inherit flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security attributes.
/// ```
use windows::Win32::Security::SECURITY_ATTRIBUTES;
/// What:
///     `windows::Win32::System::Threading::{ CreateProcessAsUserW, DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, STARTF_USESTDHANDLES, STARTUPINFOEXW, STARTUPINFOW, STARTUPINFOW_FLAGS, UpdateProcThreadAttribute }`
///     are the Win32 calls that start a process with an exact inherited-handle list.
/// Why:
///     The window inherits its three pipes and nothing else of the service's handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process-creation calls.
/// ```
use windows::Win32::System::Threading::{
    CreateProcessAsUserW,
    DeleteProcThreadAttributeList,
    EXTENDED_STARTUPINFO_PRESENT,
    InitializeProcThreadAttributeList,
    LPPROC_THREAD_ATTRIBUTE_LIST,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
    PROCESS_INFORMATION,
    STARTF_USESTDHANDLES,
    STARTUPINFOEXW,
    STARTUPINFOW,
    STARTUPINFOW_FLAGS,
    UpdateProcThreadAttribute,
};
/// What:
///     `windows::core::{ PCWSTR, PWSTR }` lend UTF-16 text and a mutable command line.
/// Why:
///     The process creation call takes wide paths and may edit its command-line buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string pointers for Win32 calls.
/// ```
use windows::core::{
    PCWSTR,
    PWSTR,
};

/// What:
///     `crate::win::popup_token::{ clean_environment_block, wide_null }` build the clean environment and wide strings.
/// Why:
///     Every path and variable passed to the new process comes from system paths only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanEnvironmentBlock, wideNull } from './popup_token';
/// ```
use crate::win::popup_token::{
    clean_environment_block,
    wide_null,
};
/// What:
///     `CreateProcessAsUserW` accepts `CREATE_NO_WINDOW` and `CREATE_UNICODE_ENVIRONMENT` from this module.
/// Why:
///     Neither started program gets a console window and both read the UTF-16 environment block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process creation flags.
/// ```
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW,
    CREATE_UNICODE_ENVIRONMENT,
    GetCurrentProcess,
    PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE,
    TerminateProcess,
};

/// What:
///     `make_inheritable_pipe_attributes` describes a pipe end a child process may inherit.
/// Why:
///     Only handles marked inheritable can pass through the named-handle list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inheritableAttributes(): SECURITY_ATTRIBUTES { return { nLength: ..., bInheritHandle: true }; }
/// ```
pub(crate) fn inheritable_pipe_attributes() -> SECURITY_ATTRIBUTES {
    return SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: std::ptr::null_mut(),
        bInheritHandle: true.into(),
    };
}

/// What:
///     `attribute_list_memory` allocates one aligned attribute-list buffer.
/// Why:
///     `InitializeProcThreadAttributeList` needs memory aligned for pointer-sized words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attributeListMemory(size: number): Uint32Array { return new Uint32Array(Math.ceil(size / 4)); }
/// ```
fn attribute_list_memory(size: usize) -> Vec<usize> {
    let words: usize = size.div_ceil(size_of::<usize>());
    return vec![0usize; words.max(1)];
}

/// What:
///     `start_process_in_session` starts `application_path` under `token` on the default desktop of its session.
/// Why:
///     Both the window and the permission command use the one safe creation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startProcessInSession(token, applicationPath, commandLine, workingDirectory,
///   stdHandles: [HANDLE, HANDLE, HANDLE] | null): PROCESS_INFORMATION
/// ```
pub(crate) fn start_process_in_session(
    token: HANDLE,
    application_path: &str,
    command_line: &str,
    working_directory: &str,
    std_handles: Option<[HANDLE; 3]>,
) -> Result<PROCESS_INFORMATION, String> {
    let application: Vec<u16> = wide_null(application_path);
    let mut command: Vec<u16> = wide_null(command_line);
    let directory: Vec<u16> = wide_null(working_directory);
    let mut desktop: Vec<u16> = wide_null("winsta0\\default");
    let mut environment: Vec<u16> = clean_environment_block()?;
    let mut startup: STARTUPINFOEXW = STARTUPINFOEXW::default();
    startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    startup.StartupInfo.lpDesktop = PWSTR(desktop.as_mut_ptr());
    let mut creation_flags =
        CREATE_UNICODE_ENVIRONMENT | CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT;
    let handles: [HANDLE; 3] = std_handles.unwrap_or_default();
    let inherits: bool = std_handles.is_some();
    let mut attribute_memory: Option<Vec<usize>> = None;
    let mut attribute_list: LPPROC_THREAD_ATTRIBUTE_LIST =
        LPPROC_THREAD_ATTRIBUTE_LIST(std::ptr::null_mut());
    let mut attributes_initialized: bool = false;
    if std_handles.is_some() {
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = handles[0];
        startup.StartupInfo.hStdOutput = handles[1];
        startup.StartupInfo.hStdError = handles[2];
        let mut size: usize = 0;
        // SAFETY: the first size query with no list returns the needed byte count in `size`.
        let _ = unsafe { InitializeProcThreadAttributeList(None, 1, None, &raw mut size) };
        if size == 0 {
            return Err("cannot size the inherited-handle attribute list".to_string());
        }
        let mut memory: Vec<usize> = attribute_list_memory(size);
        // SAFETY: the aligned buffer is big enough for the list and freed when this option drops.
        attribute_list =
            LPPROC_THREAD_ATTRIBUTE_LIST(memory.as_mut_ptr().cast::<std::ffi::c_void>());
        attribute_memory = Some(memory);
        // SAFETY: the buffer and size outlive this call.
        unsafe { InitializeProcThreadAttributeList(Some(attribute_list), 1, None, &raw mut size) }
            .map_err(|error| {
                return format!("cannot initialize the inherited-handle attribute list: {error}");
            })?;
        attributes_initialized = true;
        // SAFETY: the handle array lives through CreateProcessAsUserW and holds three handles.
        let updated = unsafe {
            UpdateProcThreadAttribute(
                attribute_list,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                Some(handles.as_ptr().cast()),
                size_of::<HANDLE>() * handles.len(),
                None,
                None,
            )
        };
        if let Err(error) = updated {
            // SAFETY: the list was initialized above and is deleted once.
            unsafe { DeleteProcThreadAttributeList(attribute_list) };
            return Err(format!(
                "cannot name the inherited handles for the new process: {error}"
            ));
        }
        startup.lpAttributeList = attribute_list;
    } else {
        creation_flags =
            CREATE_UNICODE_ENVIRONMENT | CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT;
        startup.StartupInfo.dwFlags = STARTUPINFOW_FLAGS(0);
    }
    let mut process_info: PROCESS_INFORMATION = PROCESS_INFORMATION::default();
    let startup_pointer: *const STARTUPINFOW = (&raw const startup).cast::<STARTUPINFOW>();
    // SAFETY: every pointer lives until after this call; no attributes are required without handles.
    let created = unsafe {
        CreateProcessAsUserW(
            Some(token),
            PCWSTR(application.as_ptr()),
            Some(PWSTR(command.as_mut_ptr())),
            None,
            None,
            inherits,
            creation_flags,
            Some(environment.as_mut_ptr().cast()),
            PCWSTR(directory.as_ptr()),
            startup_pointer,
            &raw mut process_info,
        )
    };
    if attributes_initialized {
        // SAFETY: the list was initialized above and is deleted once after creation.
        unsafe { DeleteProcThreadAttributeList(attribute_list) };
    }
    drop(attribute_memory);
    environment.clear();
    created.map_err(|error| return format!("cannot start {application_path}: {error}"))?;
    // SAFETY: the created thread handle is not needed after creation and is closed once.
    let _ = unsafe { CloseHandle(process_info.hThread) };
    return Ok(process_info);
}

/// What:
///     `process_handle_from_raw` rebuilds a Win32 handle from the runtime's stored number.
/// Why:
///     The runtime stores handle values as plain numbers so its state crosses no handle type boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processHandleFromRaw(value: number): HANDLE { return handleFromNumber(value); }
/// ```
pub(crate) fn process_handle_from_raw(raw: usize) -> HANDLE {
    return HANDLE(raw as *mut std::ffi::c_void);
}

/// What:
///     `duplicate_process_for_worker` returns a handle a worker thread can wait on.
/// Why:
///     The runtime and worker each own and close one handle independently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function duplicateProcessForWorker(process: HANDLE): HANDLE
/// ```
pub(crate) fn duplicate_process_for_worker(process: HANDLE) -> Result<HANDLE, String> {
    let mut duplicate: HANDLE = HANDLE::default();
    // SAFETY: the source handle is valid and the new handle is closed by the worker.
    unsafe {
        DuplicateHandle(
            GetCurrentProcess(),
            process,
            GetCurrentProcess(),
            &raw mut duplicate,
            PROCESS_QUERY_LIMITED_INFORMATION.0 | PROCESS_SYNCHRONIZE.0,
            false,
            DUPLICATE_HANDLE_OPTIONS(0),
        )
    }
    .map_err(|error| return format!("cannot duplicate the process handle: {error}"))?;
    return Ok(duplicate);
}

/// What:
///     `end_process_handle` ends one started child and closes the runtime's handle to it.
/// Why:
///     A window or launcher outliving its question is ended at once and leaves no handle open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endProcessHandle(raw: number): void { terminate(raw); close(raw); }
/// ```
pub(crate) fn end_process_handle(raw: usize) {
    if raw == 0 {
        return;
    }
    let handle: HANDLE = process_handle_from_raw(raw);
    // SAFETY: the handle belongs to a child this service started and is ended once.
    let _ = unsafe { TerminateProcess(handle, 1) };
    // SAFETY: the handle was stored by the service and is closed once.
    let _ = unsafe { CloseHandle(handle) };
}

/// What:
///     `close_process_handle` closes the runtime's handle after the child exited by itself.
/// Why:
///     Every cleanly finished popup and launcher releases its process handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closeProcessHandle(raw: number): void { close(raw); }
/// ```
pub(crate) fn close_process_handle(raw: usize) {
    if raw == 0 {
        return;
    }
    // SAFETY: the handle was stored by the service and is closed once.
    let _ = unsafe { CloseHandle(process_handle_from_raw(raw)) };
}

/// What:
///     `close_six` closes up to six pipe handles on a failed start.
/// Why:
///     Every failure path leaves no pipe handle open in the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closeSix(handles: HANDLE[]): void { handles.forEach(h => closeHandle(h)); }
/// ```
pub(crate) fn close_six(handles: [HANDLE; 6]) {
    for handle in handles {
        if !handle.0.is_null() {
            // SAFETY: each handle came from CreatePipe in the caller and is closed once.
            let _ = unsafe { CloseHandle(handle) };
        }
    }
}
