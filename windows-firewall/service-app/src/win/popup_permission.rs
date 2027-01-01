//! What:
//!     Asking Windows' own permission window to decide one pop-up answer,
//!     by starting `wfwc.exe` in the person's session with the hidden word and the question number.
//! Why:
//!     A click that came from remote control software is not a person's hand,
//!     so `wfwc.exe` raises the permission window and confirms the question through the changing pipe.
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
///     `crate::popup_flow::{ CONFIRM_POPUP_QUESTION_FLAG, PermissionLauncherEnd, permission_launcher_end }` name the hidden word and exit meanings.
/// Why:
///     The service starts `wfwc.exe` with the hidden word and turns its exit code into answer,
///     refusal or failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONFIRM_POPUP_QUESTION_FLAG, PermissionLauncherEnd, permission_launcher_end } from '../popup_flow';
/// ```
use crate::popup_flow::{
    CONFIRM_POPUP_QUESTION_FLAG,
    PermissionLauncherEnd,
    permission_launcher_end,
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
    /// The question number passed after the hidden word.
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
///     `permission_command_line` builds the command line that starts `wfwc.exe` with the hidden word and number.
/// Why:
///     `wfwc.exe` itself raises the permission window with `ShellExecuteExW` and runas,
///     and receives only the question number after the hidden word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function permissionCommandLine(wfwcPath: string, number: number): string
/// ```
fn permission_command_line(
    wfwc_path: &str,
    number: u64,
) -> String {
    return format!("\"{wfwc_path}\" {} {number}", CONFIRM_POPUP_QUESTION_FLAG);
}

/// What:
///     `wait_for_launcher` waits for the launcher process and reports its exit code meaning.
/// Why:
///     Answered and declined end quietly while a real failure is reported as trouble once.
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
    let result: Result<(), String> = if read.is_err() {
        Err("cannot read the permission launcher exit code".to_string())
    } else {
        match permission_launcher_end(exit_code) {
            PermissionLauncherEnd::Answered | PermissionLauncherEnd::Declined => Ok(()),
            PermissionLauncherEnd::Failed {
                message,
            } => Err(message),
        }
    };
    let _ = sender.send(RuntimeEvent::PermissionFinished {
        number,
        result,
    });
}

/// What:
///     `start_permission_launcher` starts `wfwc.exe` so it can raise Windows' permission window itself.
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
    if !std::path::Path::new(request.wfwc_path.as_str()).is_file() {
        return Err(format!(
            "the command program {} is missing from the service folder",
            request.wfwc_path
        ));
    }
    let command_line: String = permission_command_line(request.wfwc_path.as_str(), request.number);
    let token: HANDLE = user_primary_token(request.session_id)?;
    let created = start_process_in_session(
        token,
        request.wfwc_path.as_str(),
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
        session_id: request.session_id,
    });
}
