//! What:
//!     Opening Windows' permission window for the raised copy of wfwc.
//! Why:
//!     The launch call and its strings live in one sibling file under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function launchProcess(pipeName: string, server: HANDLE): Result<HANDLE, LaunchProcessFailure>
//! ```

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, ERROR_CANCELLED, HANDLE }` own handles and name the cancelled window.
/// Why:
///     The launch closes the server pipe on failure and turns cancellation into one message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 Win32 Foundation.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    ERROR_CANCELLED,
    HANDLE,
};
/// What:
///     `windows::Win32::System::Threading::{ GetExitCodeProcess, WaitForSingleObject, INFINITE }`
///     wait for the raised copy and read its exit code.
/// Why:
///     The outer hidden command returns the raised copy's answer to the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 Win32 System Threading.
/// ```
use windows::Win32::System::Threading::{
    GetExitCodeProcess,
    INFINITE,
    WaitForSingleObject,
};
/// What:
///     `windows::Win32::UI::Shell::{ SEE_MASK_FLAG_NO_UI, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW }`
///     start the raised copy of wfwc through Windows' own permission window.
/// Why:
///     This opens the UAC window once for the confirmed work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 Win32 UI Shell.
/// ```
use windows::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI,
    SEE_MASK_NOCLOSEPROCESS,
    SHELLEXECUTEINFOW,
    ShellExecuteExW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend wide strings for the launch call.
/// Why:
///     ShellExecuteEx takes wide verb,
///     file and parameter text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 core.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `LaunchProcessFailure` is why opening the raised copy stopped:
///     the person answered No or Windows refused or failed to start it.
/// Why:
///     Callers choose the cancelled screen from this value instead of reading error words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LaunchProcessFailure =
///   | { kind: 'cancelled' }
///   | { kind: 'failed'; message: string };
/// ```
pub enum LaunchProcessFailure {
    /// Windows' permission window was answered No.
    Cancelled,
    /// Windows failed to open the window or start the raised copy.
    Failed(
        /// What failed.
        String,
    ),
}

/// What:
///     `launch_process` opens Windows' permission window for the raised copy with the pipe name and parent id.
/// Why:
///     The pipe exists before the window and the raised copy knows its parent process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchProcess(pipeName: string, server: HANDLE): Result<HANDLE, LaunchProcessFailure>
/// ```
pub fn launch_process(
    pipe_name: &str,
    server: HANDLE,
) -> Result<HANDLE, LaunchProcessFailure> {
    let exe: std::path::PathBuf = match std::env::current_exe() {
        Ok(value) => value,
        Err(error) => {
            // SAFETY: the server handle is owned here and closed once on this error path.
            let _ = unsafe { CloseHandle(server) };
            return Err(LaunchProcessFailure::Failed(format!(
                "cannot find the program path: {error}"
            )));
        }
    };
    let verb: HSTRING = HSTRING::from("runas");
    let file: HSTRING = HSTRING::from(exe.to_string_lossy().as_ref());
    let parameters: HSTRING = HSTRING::from(format!(
        "{} \"{}\" {}",
        crate::win::APPLY_CONFIRMED_FLAG,
        pipe_name,
        std::process::id()
    ));
    let mut info: SHELLEXECUTEINFOW = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(parameters.as_ptr()),
        nShow: 0,
        ..Default::default()
    };
    // SAFETY: Every string and field lives through the call; the process handle closes on failure.
    let launched = unsafe { ShellExecuteExW(&mut info) };
    if let Err(error) = launched {
        // SAFETY: the server handle is owned here and closed once on this error path.
        let _ = unsafe { CloseHandle(server) };
        let code: i32 = error.code().0;
        if code == ERROR_CANCELLED.0 as i32 || (code & 0xFFFF) == ERROR_CANCELLED.0 as i32 {
            return Err(LaunchProcessFailure::Cancelled);
        }
        return Err(LaunchProcessFailure::Failed(format!(
            "Windows did not open its permission window: {error}"
        )));
    }
    if info.hProcess.is_invalid() {
        // SAFETY: the server handle is owned here and closed once on this error path.
        let _ = unsafe { CloseHandle(server) };
        return Err(LaunchProcessFailure::Failed(
            "the raised part did not start".to_string(),
        ));
    }
    return Ok(info.hProcess);
}

/// What:
///     `launch_confirm_question` raises `wfwc.exe` with the same hidden word and question number,
///     waits for that raised copy and returns the documented exit code.
/// Why:
///     Without raised rights the hidden command asks Windows' permission window first
///     and the service reads only zero,
///     two or three from the outer process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchConfirmQuestion(number: number): number
/// ```
pub fn launch_confirm_question(number: u64) -> i32 {
    let exe: std::path::PathBuf = match std::env::current_exe() {
        Ok(value) => value,
        Err(_) => return crate::confirm_question::confirm_question_child_exit(9),
    };
    let verb: HSTRING = HSTRING::from("runas");
    let file: HSTRING = HSTRING::from(exe.to_string_lossy().as_ref());
    let parameters: HSTRING = HSTRING::from(format!(
        "{} {number}",
        wfwc_service_messages::CONFIRM_POPUP_QUESTION_FLAG
    ));
    let mut info: SHELLEXECUTEINFOW = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(parameters.as_ptr()),
        nShow: 0,
        ..Default::default()
    };
    // SAFETY: Every string and field lives through the call.
    let launched = unsafe { ShellExecuteExW(&mut info) };
    if let Err(error) = launched {
        let code: i32 = error.code().0;
        if code == ERROR_CANCELLED.0 as i32 || (code & 0xFFFF) == ERROR_CANCELLED.0 as i32 {
            return crate::confirm_question::confirm_question_child_exit(
                wfwc_service_messages::PERMISSION_EXIT_DECLINED,
            );
        }
        return crate::confirm_question::confirm_question_child_exit(9);
    }
    if info.hProcess.is_invalid() {
        return crate::confirm_question::confirm_question_child_exit(9);
    }
    // SAFETY: the process handle came from ShellExecuteEx and is waited on once.
    let _ = unsafe { WaitForSingleObject(info.hProcess, INFINITE) };
    let mut exit_code: u32 = 0;
    // SAFETY: the process handle is valid and the exit code buffer is writable.
    let read = unsafe { GetExitCodeProcess(info.hProcess, &raw mut exit_code) };
    // SAFETY: the process handle is owned here and closed once.
    let _ = unsafe { CloseHandle(info.hProcess) };
    if read.is_err() {
        return crate::confirm_question::confirm_question_child_exit(9);
    }
    return crate::confirm_question::confirm_question_child_exit(exit_code);
}
