//! What:
//!     Asking Windows' own permission window to decide one pop-up answer,
//!     by starting `wfwc.exe` in the person's session with raised rights asked for and the question number only.
//! Why:
//!     A click that came from remote control software is not a person's hand,
//!     so Windows' permission window must decide before anything changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function startPermissionLauncher(request: StartPermissionRequest, sender: Sender): PermissionLauncher
//! ```

/// What:
///     `std::sync::mpsc::Sender` sends the launcher's end back to the runtime thread.
/// Why:
///     The runtime decides whether an answer arrived or nothing was decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Message channel sender to the main event loop.
/// ```
use std::sync::mpsc::Sender;
/// What:
///     `std::thread` waits for the launcher off the runtime thread.
/// Why:
///     The runtime keeps processing expiries and other requests while Windows' window stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` close the session token and process handle.
/// Why:
///     Every handle created for the launcher is released once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle type.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `windows::Win32::System::SystemInformation::GetSystemDirectoryW` finds the system PowerShell path.
/// Why:
///     The launcher runs a system program by full path, never through a folder others can write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 system-directory call.
/// ```
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
/// What:
///     `windows::Win32::System::Threading::{ GetExitCodeProcess, WaitForSingleObject }` wait for the launcher's exit code.
/// Why:
///     A closed or refused permission window ends the launcher without applying anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process wait calls.
/// ```
use windows::Win32::System::Threading::{
    GetExitCodeProcess,
    WaitForSingleObject,
};

/// What:
///     `crate::win::popup_launch::{ close_process_handle, duplicate_process_for_worker, start_process_in_session }`
///     start the launcher with an explicit handle list and clean environment.
/// Why:
///     Windows' permission prompt needs a process in the person's session with that person's limited token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { duplicateProcessForWorker, startProcessInSession } from './popup_launch';
/// ```
use crate::win::popup_launch::{
    close_process_handle,
    duplicate_process_for_worker,
    start_process_in_session,
};
/// What:
///     `crate::win::popup_token::user_primary_token` returns the signed-in person's primary token.
/// Why:
///     ShellExecute's runas verb shows Windows' permission window only from a limited process in that session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { userPrimaryToken } from './popup_token';
/// ```
use crate::win::popup_token::user_primary_token;
/// What:
///     `crate::win::runtime::{ PermissionLauncher, RuntimeEvent }` are the runtime's launcher state and event values.
/// Why:
///     The runtime stores the launcher and receives its end on the same loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PermissionLauncher, RuntimeEvent } from './runtime';
/// ```
use crate::win::runtime::{
    PermissionLauncher,
    RuntimeEvent,
};

/// What:
///     `StartPermissionRequest` holds the plain values needed to ask Windows' permission window.
/// Why:
///     The runtime passes the question number and the sessions and program paths in one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartPermissionRequest = { number: number; sessionId: number; wfwcPath: string;
///   workingDirectory: string; deadlineUnixSeconds: number };
/// ```
pub(crate) struct StartPermissionRequest {
    /// The question number the command receives as its only argument.
    pub number: u64,
    /// The session of the person who clicked in the window.
    pub session_id: u32,
    /// The full path of `wfwc.exe` in the service's own program folder.
    pub wfwc_path: String,
    /// The service's program folder used as the working directory.
    pub working_directory: String,
    /// The Unix time in seconds after which the launcher is ended.
    pub deadline_unix_seconds: i64,
}

/// What:
///     `powershell_path` returns the full path of Windows PowerShell in the system folder.
/// Why:
///     One system binary asks Windows for raised rights for `wfwc.exe` from inside the person's session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function powershellPath(): string
/// ```
fn powershell_path() -> Result<String, String> {
    let mut buffer: [u16; 520] = [0u16; 520];
    // SAFETY: the buffer and its length are passed together and Windows writes within it.
    let length: u32 = unsafe { GetSystemDirectoryW(Some(&mut buffer)) };
    if length == 0 || length as usize >= buffer.len() {
        return Err("cannot read the Windows system folder path".to_string());
    }
    let system_dir: String = String::from_utf16_lossy(&buffer[..length as usize]);
    return Ok(format!(
        "{}\\WindowsPowerShell\\v1.0\\powershell.exe",
        system_dir.trim_end_matches('\\')
    ));
}

/// What:
///     `escape_single_quotes` doubles single quotes for a PowerShell single-quoted string.
/// Why:
///     The program path crosses into a PowerShell command and must not break out of its quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapeSingleQuotes(text: string): string { return text.replace(/'/g, \"''\"); }
/// ```
fn escape_single_quotes(text: &str) -> String {
    return text.replace('\'', "''");
}

/// What:
///     `permission_command_line` builds the PowerShell command that asks runas for wfwc.exe with the number only.
/// Why:
///     Windows' own permission window is the only decider and the command receives only the question number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function permissionCommandLine(powershell: string, wfwcPath: string, number: number): string
/// ```
fn permission_command_line(
    powershell: &str,
    wfwc_path: &str,
    number: u64,
) -> String {
    let escaped_path: String = escape_single_quotes(wfwc_path);
    return format!(
        "\"{powershell}\" -NoProfile -NonInteractive -WindowStyle Hidden -Command \"Start-Process -FilePath '{escaped_path}' -ArgumentList '{number}' -Verb RunAs -WindowStyle Hidden -Wait\""
    );
}

/// What:
///     `wait_for_launcher` waits for the launcher process and reports its exit code.
/// Why:
///     The runtime learns that Windows' permission window was closed without an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForLauncher(number: number, process: HANDLE, sender: Sender): void
/// ```
fn wait_for_launcher(
    number: u64,
    process_raw: usize,
    sender: Sender<RuntimeEvent>,
) {
    // SAFETY: the worker's duplicated process handle is stored as a number to cross the thread boundary.
    let process: HANDLE = HANDLE(process_raw as *mut std::ffi::c_void);
    // SAFETY: the duplicated process handle is valid and waited on once.
    let _ = unsafe { WaitForSingleObject(process, u32::MAX) };
    let mut exit_code: u32 = 0;
    // SAFETY: the process handle is valid and the exit code buffer is writable.
    let read = unsafe { GetExitCodeProcess(process, &raw mut exit_code) };
    // SAFETY: the duplicated process handle is closed once.
    let _ = unsafe { CloseHandle(process) };
    let result: Result<(), String> = if read.is_ok() && exit_code == 0 {
        Ok(())
    } else {
        Err(format!(
            "the permission launcher ended with exit code {exit_code}"
        ))
    };
    let _ = sender.send(RuntimeEvent::PermissionFinished {
        number,
        result,
    });
}

/// What:
///     `start_permission_launcher` starts the one launcher that asks Windows for raised rights.
/// Why:
///     The runtime calls this after a pop-up answer is marked as needing permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPermissionLauncher(request: StartPermissionRequest, sender: Sender): PermissionLauncher
/// ```
pub(crate) fn start_permission_launcher(
    request: StartPermissionRequest,
    sender: Sender<RuntimeEvent>,
) -> Result<PermissionLauncher, String> {
    let powershell: String = powershell_path()?;
    let command_line: String = permission_command_line(
        powershell.as_str(),
        request.wfwc_path.as_str(),
        request.number,
    );
    let token: HANDLE = user_primary_token(request.session_id)?;
    let created = start_process_in_session(
        token,
        powershell.as_str(),
        command_line.as_str(),
        request.working_directory.as_str(),
        None,
    );
    // SAFETY: the user token was created for this one start and is closed once.
    let _ = unsafe { CloseHandle(token) };
    let info = created?;
    let raw_process: usize = info.hProcess.0 as usize;
    let worker_process: HANDLE = match duplicate_process_for_worker(info.hProcess) {
        Ok(handle) => handle,
        Err(message) => {
            close_process_handle(raw_process);
            return Err(message);
        }
    };
    let number: u64 = request.number;
    let worker_value: usize = worker_process.0 as usize;
    let _worker = thread::spawn(move || {
        wait_for_launcher(number, worker_value, sender);
    });
    return Ok(PermissionLauncher {
        number,
        process: raw_process,
        deadline_unix_seconds: request.deadline_unix_seconds,
    });
}
