//! What:
//!     Running the raised part of a change:
//!     one permission window,
//!     the confirmed change handed over as data in a file we made,
//!     the raised part checking it again,
//!     and its answer returned as data.
//!     After setup the same raised part waits for the change confirmed next.
//! Why:
//!     A change opens Windows' permission window once for that change and nothing else,
//!     and no text the person typed becomes a command line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function isElevated(): boolean
//! export function launchElevated(action: ElevatedAction): Result<ElevatedResult, string>
//! export function launchSetupSession(steps: SetupStep[]): SetupSessionStart
//! export class RaisedSetup { sendChange(change: ConfirmedChange): Result<ElevatedResult, string>; stop(): void }
//! export function launchForChange(change: ConfirmedChange): ChangeAnswer
//! ```

/// What:
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, decode_elevated_result, encode_elevated_action }`
///     are the data file shapes and rechecks.
/// Why:
///     The raised part receives and validates only these structured values.
use crate::confirmed_check::{
    ElevatedAction,
    ElevatedResult,
    decode_elevated_result,
    encode_elevated_action,
};
/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange }` are the command-side change values.
/// Why:
///     The raised part converts the confirmed change into service requests and back.
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     `crate::win::elevation_apply::apply_confirmed_change` turns a change into service requests.
/// Why:
///     The raised part and an already raised prompt share one request sender.
pub use crate::win::elevation_apply::apply_confirmed_change;
/// What:
///     `crate::win::pending_data::{ fresh_data_path, pending_folder }` name the confirmed change data file.
/// Why:
///     The launch writes the confirmed change into that one new file.
use crate::win::pending_data::{
    create_locked_file,
    fresh_data_path,
    pending_folder,
    write_locked_text,
};
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, ERROR_CANCELLED, HANDLE, WAIT_TIMEOUT }`
///     release handles and name the cancelled permission window.
/// Why:
///     The parent waits for the raised process and turns cancellation into permission denied.
use windows::Win32::Foundation::{
    CloseHandle,
    ERROR_CANCELLED,
    HANDLE,
    WAIT_TIMEOUT,
};
/// What:
///     `windows::Win32::Security::{ GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation }`
///     read whether this process already has raised rights.
/// Why:
///     In a prompt that is already raised no permission window opens.
use windows::Win32::Security::{
    GetTokenInformation,
    TOKEN_ELEVATION,
    TOKEN_QUERY,
    TokenElevation,
};
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentProcess, INFINITE, OpenProcessToken, WaitForSingleObject }`
///     open this process token and wait for the raised process.
/// Why:
///     Elevation is checked from the token and the parent waits for the raised answer.
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    INFINITE,
    OpenProcessToken,
    WaitForSingleObject,
};
/// What:
///     `windows::Win32::UI::Shell::{ SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW }`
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
///     `is_elevated` reports whether this process token has raised administrator rights.
/// Why:
///     A prompt already raised sends changes straight to the service without another window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isElevated(): boolean
/// ```
pub fn is_elevated() -> bool {
    let mut token: HANDLE = HANDLE::default();
    // SAFETY: Opens this process's token with query rights and closes it below.
    let opened = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    if opened.is_err() {
        return false;
    }
    let mut elevation: TOKEN_ELEVATION = TOKEN_ELEVATION::default();
    let mut returned: u32 = 0;
    // SAFETY: The buffer is one TOKEN_ELEVATION and the token is valid.
    let read = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        )
    };
    // SAFETY: The token came from OpenProcessToken and is closed once.
    unsafe {
        let _ = CloseHandle(token);
    }
    return read.is_ok() && elevation.TokenIsElevated != 0;
}

/// What:
///     `RaisedSetup` is the raised part still running after setup,
///     waiting for the change the person confirms next.
/// Why:
///     The first command on a new PC opens one window for setup and its own change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RaisedSetup { dataPath: string; process: HANDLE }
/// ```
pub struct RaisedSetup {
    /// The data file this raised part reads its next request from.
    data_path: std::path::PathBuf,
    /// The raised process handle,
    /// waited on when the session ends.
    process: HANDLE,
    /// The locked file this console writes the next confirmed action into.
    next_file: Option<std::fs::File>,
}

/// What:
///     `send_change` hands one confirmed change to the waiting raised part and waits for its answer.
/// Why:
///     The person confirmed this change in the console,
///     and the raised part checks it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async sendChange(change: ConfirmedChange): Promise<Result<ElevatedResult, string>>
/// ```
pub fn send_change(
    session: RaisedSetup,
    change: &ConfirmedChange,
) -> Result<ElevatedResult, String> {
    let action: ElevatedAction = ElevatedAction::Change {
        change: Box::new(change.clone()),
    };
    let next_path: String = format!("{}.next", session.data_path.to_string_lossy());
    let change_result_path: String =
        format!("{}.change-result", session.data_path.to_string_lossy());
    let text: String = encode_elevated_action(&action)?;
    std::fs::write(next_path.as_str(), text)
        .map_err(|error| return format!("cannot hand the change to the raised part: {error}"))?;
    let answer: Result<ElevatedResult, String> =
        wait_for_answer(change_result_path.as_str(), session.process);
    finish_session(session);
    return answer;
}

/// What:
///     `stop` closes a waiting raised part with no further change.
/// Why:
///     A command that ends without a change leaves no raised process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stop(session: RaisedSetup): void
/// ```
pub fn stop(mut session: RaisedSetup) {
    let action: ElevatedAction = ElevatedAction::Stop;
    let text: String = encode_elevated_action(&action).unwrap_or_default();
    if let Some(file) = session.next_file.as_mut() {
        let _ = write_locked_text(file, text.as_str());
    }
    if !session.process.is_invalid() {
        // SAFETY: The process handle came from ShellExecuteEx and is waited on once.
        unsafe {
            let _ = WaitForSingleObject(session.process, INFINITE);
        }
    }
    finish_session(session);
}

/// What:
///     `finish_session` closes the process handle and removes the session's data files.
/// Why:
///     No raised handle or pending file stays after the command ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishSession(session: RaisedSetup): void
/// ```
fn finish_session(mut session: RaisedSetup) {
    if !session.process.is_invalid() {
        // SAFETY: The process handle came from ShellExecuteEx and is closed once.
        unsafe {
            let _ = CloseHandle(session.process);
        }
    }
    let base: String = session.data_path.to_string_lossy().to_string();
    session.next_file = None;
    let _ = std::fs::remove_file(base.as_str());
    let _ = std::fs::remove_file(format!("{base}.result"));
    let _ = std::fs::remove_file(format!("{base}.next"));
    let _ = std::fs::remove_file(format!("{base}.change-result"));
}

/// What:
///     `wait_for_answer` reads one raised result file and checks it,
///     or reports a missing answer when the raised process ended first.
/// Why:
///     Every raised step answers through one result file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForAnswer(path: string, process: HANDLE): Result<ElevatedResult, string>
/// ```
fn wait_for_answer(
    path: &str,
    process: HANDLE,
) -> Result<ElevatedResult, String> {
    loop {
        if let Ok(text) = std::fs::read_to_string(path) {
            // `match` turns the read answer into the result or a readability error.
            match decode_elevated_result(text.as_str()) {
                Some(value) => return Ok(value),
                None => {
                    return Err(
                        "the raised part sent an answer this command cannot read".to_string()
                    );
                }
            }
        }
        let ended =
            !process.is_invalid() && unsafe { WaitForSingleObject(process, 0) } != WAIT_TIMEOUT;
        if ended {
            return Err("the raised part did not answer".to_string());
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

/// What:
///     `shell_launch` writes the confirmed data and opens one permission window for it.
/// Why:
///     Every raised start shares the one launch call and its cancellation meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellLaunch(action: ElevatedAction): Result<{ dataPath: string; process: HANDLE }, string>
/// ```
fn shell_launch(
    action: &ElevatedAction
) -> Result<(std::path::PathBuf, HANDLE, std::fs::File), String> {
    let folder: std::path::PathBuf = pending_folder()?;
    std::fs::create_dir_all(folder.as_path())
        .map_err(|error| return format!("cannot create the pending folder: {error}"))?;
    let data_path: std::path::PathBuf = fresh_data_path(folder.as_path());
    let data_text: String = encode_elevated_action(action)?;
    let mut locked: std::fs::File = create_locked_file(data_path.as_path())?;
    if let Err(message) = write_locked_text(&mut locked, data_text.as_str()) {
        let _ = std::fs::remove_file(data_path.as_path());
        return Err(message);
    }
    let exe: std::path::PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    let verb: HSTRING = HSTRING::from("runas");
    let file: HSTRING = HSTRING::from(exe.to_string_lossy().as_ref());
    let parameters: HSTRING = HSTRING::from(format!(
        "{} \"{}\" {}",
        crate::win::APPLY_CONFIRMED_FLAG,
        data_path.to_string_lossy(),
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
    // SAFETY: Every string and field lives through the call; the process handle closes below.
    let launched = unsafe { ShellExecuteExW(&mut info) };
    if let Err(error) = launched {
        let code: i32 = error.code().0;
        drop(locked);
        let _ = std::fs::remove_file(data_path.as_path());
        if code == ERROR_CANCELLED.0 as i32 || (code & 0xFFFF) == ERROR_CANCELLED.0 as i32 {
            return Err("cancelled".to_string());
        }
        return Err(format!(
            "Windows did not open its permission window: {error}"
        ));
    }
    return Ok((data_path, info.hProcess, locked));
}

/// What:
///     `launch_elevated` starts one raised part for a change,
///     waits for its whole answer and removes its files.
/// Why:
///     Changes after setup open one permission window for that change alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchElevated(action: ElevatedAction): Result<ElevatedResult, string>
/// ```
pub fn launch_elevated(action: &ElevatedAction) -> Result<ElevatedResult, String> {
    let (data_path, process, locked) = shell_launch(action)?;
    let result_path: String = format!("{}.result", data_path.to_string_lossy());
    let answer: Result<ElevatedResult, String> = wait_for_answer(result_path.as_str(), process);
    if !process.is_invalid() {
        // SAFETY: The process handle came from ShellExecuteEx and is waited on and closed once.
        unsafe {
            let _ = WaitForSingleObject(process, INFINITE);
            let _ = CloseHandle(process);
        }
    }
    let base: String = data_path.to_string_lossy().to_string();
    drop(locked);
    let _ = std::fs::remove_file(base.as_str());
    let _ = std::fs::remove_file(result_path.as_str());
    return answer;
}

/// What:
///     `SetupSessionStart` is what starting setup through the permission window produced:
///     the raised part waiting after setup,
///     the permission window answered No,
///     or a plain launch error.
/// Why:
///     Setup reports a refused window separately from a step that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupSessionStart =
///   | { kind: 'started'; session: RaisedSetup; result: ElevatedResult }
///   | { kind: 'cancelled' } | { kind: 'failed'; message: string };
/// ```
pub enum SetupSessionStart {
    /// The raised part ran setup and waits for the next confirmed change.
    Started {
        /// The raised part waiting after setup.
        session: RaisedSetup,
        /// What setup reported.
        result: ElevatedResult,
    },
    /// Windows' permission window was answered No.
    Cancelled,
    /// Windows did not open the window or the raised part did not answer.
    Failed(
        /// What failed.
        String,
    ),
}

/// What:
///     `launch_setup_session` opens the one window for the confirmed setup steps,
///     reads what setup reported and keeps the raised part for the next change.
/// Why:
///     A first command on a new PC sets up and then changes in one raised part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchSetupSession(steps: SetupStep[]): SetupSessionStart
/// ```
pub fn launch_setup_session(steps: &[wfwc_rule_core::screen::SetupStep]) -> SetupSessionStart {
    let action: ElevatedAction = ElevatedAction::Setup {
        steps: steps.to_vec(),
    };
    let (data_path, process, locked) = match shell_launch(&action) {
        Ok((path, handle, file)) => (path, handle, file),
        Err(message) => {
            if message == "cancelled" {
                return SetupSessionStart::Cancelled;
            }
            return SetupSessionStart::Failed(message);
        }
    };
    let result_path: String = format!("{}.result", data_path.to_string_lossy());
    let answer: Result<ElevatedResult, String> = wait_for_answer(result_path.as_str(), process);
    // `match` turns the read answer into the live session or a failed start.
    match answer {
        Ok(result) => {
            let next_path: std::path::PathBuf =
                std::path::PathBuf::from(format!("{}.next", data_path.to_string_lossy()));
            let next_file: std::fs::File = match create_locked_file(next_path.as_path()) {
                Ok(file) => file,
                Err(message) => {
                    if !process.is_invalid() {
                        // SAFETY: The raised process handle is closed once.
                        unsafe {
                            let _ = CloseHandle(process);
                        }
                    }
                    drop(locked);
                    let _ = std::fs::remove_file(data_path.as_path());
                    let _ = std::fs::remove_file(result_path.as_str());
                    return SetupSessionStart::Failed(message);
                }
            };
            drop(locked);
            return SetupSessionStart::Started {
                session: RaisedSetup {
                    data_path,
                    process,
                    next_file: Some(next_file),
                },
                result,
            };
        }
        Err(message) => {
            if !process.is_invalid() {
                // SAFETY: The process handle came from ShellExecuteEx and is closed once.
                unsafe {
                    let _ = CloseHandle(process);
                }
            }
            drop(locked);
            let _ = std::fs::remove_file(data_path.as_path());
            let _ = std::fs::remove_file(result_path.as_str());
            return SetupSessionStart::Failed(message);
        }
    }
}

/// What:
///     `launch_for_change` maps a launch outcome to one change answer.
/// Why:
///     Cancellation becomes permission denied and a missing answer becomes no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchForChange(change: ConfirmedChange): ChangeAnswer
/// ```
pub fn launch_for_change(change: &ConfirmedChange) -> ChangeAnswer {
    let action: ElevatedAction = ElevatedAction::Change {
        change: Box::new(change.clone()),
    };
    // `match` turns launch success or failure into a change answer.
    match launch_elevated(&action) {
        Ok(ElevatedResult::Change {
            answer,
        }) => return answer,
        Ok(_) => {
            return ChangeAnswer::Refused {
                reason: "the raised part gave an answer for another action".to_string(),
            };
        }
        Err(message) => {
            if message == "cancelled" {
                return ChangeAnswer::PermissionDenied;
            }
            if message.contains("did not answer") {
                return ChangeAnswer::NoAnswer;
            }
            return ChangeAnswer::Refused {
                reason: message,
            };
        }
    }
}
