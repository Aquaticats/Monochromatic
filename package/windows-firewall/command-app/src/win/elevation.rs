//! What:
//!     Running the raised part of a change:
//!     one permission window,
//!     the confirmed change handed over as data in a file we made,
//!     the raised part checking it again,
//!     and its answer returned as data.
//! Why:
//!     A change opens Windows' permission window once for that change and nothing else,
//!     and no text the person typed becomes a command line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function isElevated(): boolean
//! export function launchElevated(action: ElevatedAction): ElevatedResult | { cancelled: true } | { failed: string }
//! export function runElevatedFile(path: string): number
//! ```

/// What:
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, decode_elevated_action, decode_elevated_result, encode_elevated_action, encode_elevated_result, validate_elevated_action }`
///     are the data file shapes and rechecks.
/// Why:
///     The raised part receives and validates only these structured values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from '../confirmed_check.ts';
/// ```
use crate::confirmed_check::{
    ElevatedAction,
    ElevatedResult,
    decode_elevated_action,
    decode_elevated_result,
    encode_elevated_action,
    encode_elevated_result,
    validate_elevated_action,
};
/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange }` are the command-side change values.
/// Why:
///     The raised part converts the confirmed change into service requests and back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange } from '../environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     `crate::win::pending_data::{ fresh_data_path, pending_folder }` name the confirmed change data file.
/// Why:
///     The launch writes the confirmed change into that one new file.
use crate::win::pending_data::{
    fresh_data_path,
    pending_folder,
};
/// What:
///     `wfwc_rule_core::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     Validation checks setup steps against the fixed install folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_service_messages::{ Reply, Request }` are the changing-channel request and reply values.
/// Why:
///     The raised part turns the confirmed change into the service's own request values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::Request;

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, ERROR_CANCELLED, HANDLE }` release the raised process handle
///     and name the cancelled permission window.
/// Why:
///     The parent waits for the raised process and turns cancellation into permission denied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and error constants.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    ERROR_CANCELLED,
    HANDLE,
};
/// What:
///     `windows::Win32::Security::{ GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation }`
///     read whether this process already has raised rights.
/// Why:
///     In a prompt that is already raised no permission window opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 token calls.
/// ```
use windows::Win32::Security::{
    GetTokenInformation,
    TOKEN_ELEVATION,
    TOKEN_QUERY,
    TokenElevation,
};
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentProcess, OpenProcessToken, WaitForSingleObject, INFINITE }`
///     open this process token and wait for the raised process to end.
/// Why:
///     Elevation is checked from the token and the parent waits for the data file result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process and wait calls.
/// ```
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
///     This opens the UAC window once for the confirmed change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 ShellExecuteEx with the runas verb.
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
/// // Native UTF-16 string helpers.
/// ```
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
///     `confirmed_changes` turns one confirmed change into the service requests it needs.
/// Why:
///     The raised part sends exactly the confirmed values,
///     with the open-port blocking rule deleted beside the port answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmedChanges(change: ConfirmedChange): Request[]
/// ```
fn confirmed_changes(
    change: &ConfirmedChange,
    changed: &mut Vec<Request>,
) {
    // `match` builds the ordered request list for each change kind.
    match change {
        ConfirmedChange::PutAnswer {
            seen,
            answer,
        } => {
            changed.push(Request::PutAnswer {
                seen: seen.clone(),
                answer: answer.clone(),
            });
        }
        ConfirmedChange::DeleteAnswer {
            seen,
        } => {
            changed.push(Request::DeleteAnswer {
                seen: seen.clone(),
            });
        }
        ConfirmedChange::ChangeAnswer {
            seen,
            replacement,
        } => {
            changed.push(Request::ChangeAnswer {
                seen: seen.clone(),
                replacement: replacement.clone(),
            });
        }
        ConfirmedChange::OpenPort {
            seen,
            answer,
            blocking_rule,
        } => {
            if let Some(blocking) = blocking_rule {
                changed.push(Request::DeleteOtherRule {
                    seen: Box::new(blocking.as_ref().clone()),
                });
            }
            changed.push(Request::OpenPort {
                seen: seen.clone(),
                answer: answer.clone(),
            });
        }
        ConfirmedChange::DeleteOtherRule {
            seen,
        } => {
            changed.push(Request::DeleteOtherRule {
                seen: Box::new(seen.clone()),
            });
        }
        ConfirmedChange::ChangeOtherRule {
            seen,
            replacement,
        } => {
            changed.push(Request::ChangeOtherRule {
                seen: Box::new(seen.clone()),
                replacement: Box::new(replacement.as_ref().clone()),
            });
        }
        ConfirmedChange::Undo => {
            changed.push(Request::Undo);
        }
    }
}

/// What:
///     `apply_confirmed_change` sends the confirmed change to the changing pipe in the right order.
/// Why:
///     The raised part and an already raised prompt both use this one request sender.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyConfirmedChange(change: ConfirmedChange): ChangeAnswer
/// ```
pub fn apply_confirmed_change(
    change: &ConfirmedChange,
    on_progress: &mut dyn FnMut(u32),
) -> ChangeAnswer {
    // `Vec::new()` starts the ordered service request list empty.
    let mut requests: Vec<Request> = Vec::new();
    confirmed_changes(change, &mut requests);
    // `Vec::new()` starts the per-request replies empty.
    let mut answers: Vec<ChangeAnswer> = Vec::new();
    let folder_change: bool = matches!(
        change,
        ConfirmedChange::PutAnswer {
            answer,
            ..
        } if matches!(answer.target, wfwc_rule_core::Target::Folder { .. })
    );
    let started = std::time::Instant::now();
    for request in &requests {
        let mut progress = |found: u32| {
            if folder_change && started.elapsed() >= std::time::Duration::from_secs(1) {
                on_progress(found);
            }
        };
        let answer: ChangeAnswer =
            crate::win::pipe_client::send_change_with_progress(request, &mut progress);
        if !matches!(answer, ChangeAnswer::Changed { .. } | ChangeAnswer::Undone) {
            return answer;
        }
        answers.push(answer);
    }
    // `answers.pop()` takes the last reply the service gave, which is the change's own answer.
    return match answers.pop() {
        Some(answer) => answer,
        None => ChangeAnswer::NoAnswer,
    };
}

/// What:
///     `run_elevated_file` reads one data file,
///     checks it again,
///     performs it and writes the result beside it.
/// Why:
///     The raised copy has no command line built from text and checks the data itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runElevatedFile(path: string): number
/// ```
pub fn run_elevated_file(path: &str) -> i32 {
    let folder: WindowsPath = WindowsPath::new(crate::win::INSTALL_FOLDER);
    let text: String = std::fs::read_to_string(path).unwrap_or_default();
    let action: Option<ElevatedAction> = decode_elevated_action(text.as_str());
    let result: ElevatedResult = match action {
        None => ElevatedResult::Change {
            answer: ChangeAnswer::Refused {
                reason: "the confirmed change could not be read".to_string(),
            },
        },
        Some(parsed) => match validate_elevated_action(&parsed, &folder) {
            Some(reason) => ElevatedResult::Change {
                answer: ChangeAnswer::Refused {
                    reason,
                },
            },
            None => {
                // `match` runs the confirmed change or the confirmed setup steps.
                match parsed {
                    ElevatedAction::Change {
                        change,
                    } => ElevatedResult::Change {
                        answer: apply_confirmed_change(change.as_ref(), &mut |found| {
                            if crate::win::console::is_terminal() {
                                crate::win::console::write_progress(found);
                            }
                        }),
                    },
                    ElevatedAction::Setup {
                        steps,
                    } => {
                        let outcome: Result<wfwc_rule_core::screen::SetupHolds, String> =
                            crate::win::setup::perform_setup_steps(steps.as_slice());
                        match outcome {
                            Ok(holds) => ElevatedResult::Setup {
                                holds: Some(holds),
                                error: None,
                            },
                            Err(message) => ElevatedResult::Setup {
                                holds: None,
                                error: Some(message),
                            },
                        }
                    }
                }
            }
        },
    };
    let result_text: String = encode_elevated_result(&result).unwrap_or_default();
    let result_path: String = format!("{path}.result");
    let _ = std::fs::write(result_path, result_text);
    return 0;
}

/// What:
///     `launch_elevated` writes the confirmed data file and opens one permission window.
///     Its result is the raised answer,
///     cancellation,
///     or a plain launch error.
/// Why:
///     Every change from an ordinary prompt goes through this one launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LaunchOutcome = { kind: 'result'; result: ElevatedResult } | { kind: 'cancelled' } | { kind: 'failed'; message: string };
/// function launchElevated(action: ElevatedAction): LaunchOutcome
/// ```
pub fn launch_elevated(action: &ElevatedAction) -> Result<ElevatedResult, String> {
    let folder: std::path::PathBuf = pending_folder()?;
    std::fs::create_dir_all(folder.as_path())
        .map_err(|error| return format!("cannot create the pending folder: {error}"))?;
    let data_path: std::path::PathBuf = fresh_data_path(folder.as_path());
    let data_text: String = encode_elevated_action(action)?;
    std::fs::write(data_path.as_path(), data_text)
        .map_err(|error| return format!("cannot write the confirmed change: {error}"))?;
    let result_path: std::path::PathBuf = data_path.with_extension("json.result");
    let data_result_path: String = format!("{}.result", data_path.to_string_lossy());
    let exe: std::path::PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    let verb: HSTRING = HSTRING::from("runas");
    let file: HSTRING = HSTRING::from(exe.to_string_lossy().as_ref());
    let parameters: HSTRING = HSTRING::from(format!(
        "{} \"{}\"",
        crate::win::APPLY_CONFIRMED_FLAG,
        data_path.to_string_lossy()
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
    // SAFETY: Every string and field lives through the call; the process handle is closed below.
    let launched = unsafe { ShellExecuteExW(&mut info) };
    if let Err(error) = launched {
        let code: i32 = error.code().0;
        let _ = std::fs::remove_file(data_path.as_path());
        if code == ERROR_CANCELLED.0 as i32 || (code & 0xFFFF) == ERROR_CANCELLED.0 as i32 {
            return Err("cancelled".to_string());
        }
        return Err(format!(
            "Windows did not open its permission window: {error}"
        ));
    }
    if !info.hProcess.is_invalid() {
        // SAFETY: The process handle came from ShellExecuteEx and is waited on and closed once.
        unsafe {
            let _ = WaitForSingleObject(info.hProcess, INFINITE);
            let _ = CloseHandle(info.hProcess);
        }
    }
    let text_result = std::fs::read_to_string(data_result_path.as_str());
    let _ = std::fs::remove_file(data_path.as_path());
    let _ = std::fs::remove_file(data_result_path.as_str());
    let _ = std::fs::remove_file(result_path.as_path());
    // `match` returns the parsed result or a plain missing-answer error.
    match text_result {
        Ok(text) => {
            // `match` parses the result JSON or reports it as unreadable.
            match decode_elevated_result(text.as_str()) {
                Some(value) => return Ok(value),
                None => {
                    return Err(
                        "the raised part sent an answer this command cannot read".to_string()
                    );
                }
            }
        }
        Err(_) => return Err("the raised part did not answer".to_string()),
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
