//! What:
//!     Opening Windows' permission window for the raised copy of wfwc.
//! Why:
//!     The launch call and its strings live in one sibling file under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function launchProcess(pipeName: string, server: HANDLE): Result<HANDLE, string>
//! ```

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, ERROR_CANCELLED, HANDLE }` own handles and name the cancelled window.
/// Why:
///     The launch closes the server pipe on failure and turns cancellation into one message.
use windows::Win32::Foundation::{
    CloseHandle,
    ERROR_CANCELLED,
    HANDLE,
};
/// What:
///     `windows::Win32::UI::Shell::{ SEE_MASK_FLAG_NO_UI, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW }`
///     start the raised copy of wfwc through Windows' own permission window.
/// Why:
///     This opens the UAC window once for the confirmed work.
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
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `launch_process` opens Windows' permission window for the raised copy with the pipe name and parent id.
/// Why:
///     The pipe exists before the window and the raised copy knows its parent process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchProcess(pipeName: string, server: HANDLE): Result<HANDLE, string>
/// ```
pub fn launch_process(
    pipe_name: &str,
    server: HANDLE,
) -> Result<HANDLE, String> {
    let exe: std::path::PathBuf = match std::env::current_exe() {
        Ok(value) => value,
        Err(error) => {
            // SAFETY: the server handle is owned here and closed once on this error path.
            let _ = unsafe { CloseHandle(server) };
            return Err(format!("cannot find the program path: {error}"));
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
            return Err("cancelled".to_string());
        }
        return Err(format!(
            "Windows did not open its permission window: {error}"
        ));
    }
    if info.hProcess.is_invalid() {
        // SAFETY: the server handle is owned here and closed once on this error path.
        let _ = unsafe { CloseHandle(server) };
        return Err("the raised part did not start".to_string());
    }
    return Ok(info.hProcess);
}
