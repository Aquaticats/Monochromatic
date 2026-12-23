//! What:
//!     The raised copy of wfwc:
//!     it reads one confirmed data file,
//!     checks it again,
//!     does that work,
//!     and after setup waits for at most one more confirmed change.
//! Why:
//!     One permission window covers the first setup and the change the person confirms next,
//!     and the raised part acts on nothing that was not confirmed in the console.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runElevatedFile(path: string, parentPid: number | undefined): number;
//! ```

/// What:
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, decode_elevated_action, decode_elevated_result, encode_elevated_result, validate_elevated_action }`
///     are the data file shapes and rechecks.
/// Why:
///     The raised part receives and validates only these structured values.
use crate::confirmed_check::{
    ElevatedAction,
    ElevatedResult,
    decode_elevated_action,
    encode_elevated_result,
    validate_elevated_action,
};
/// What:
///     `crate::environment::{ ChangeAnswer }` is the command-side change answer.
/// Why:
///     The raised part reports a refused change as data.
use crate::environment::ChangeAnswer;
/// What:
///     `crate::win::elevation_apply::apply_confirmed_change` sends one confirmed change to the service.
/// Why:
///     The raised part applies the change through the one sender.
use crate::win::elevation_apply::apply_confirmed_change;
/// What:
///     `wfwc_rule_core::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     Validation checks setup steps against the fixed install folder.
use wfwc_rule_core::WindowsPath;
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, WAIT_TIMEOUT }` close the parent handle and test its state.
/// Why:
///     The raised part exits when the console process that started it is gone.
use windows::Win32::Foundation::{
    CloseHandle,
    WAIT_TIMEOUT,
};
/// What:
///     `windows::Win32::System::Threading::{ OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject }`
///     open the console process and wait briefly for it to end.
/// Why:
///     A waiting raised part never outlives the console that asked the next question.
use windows::Win32::System::Threading::{
    OpenProcess,
    PROCESS_SYNCHRONIZE,
    WaitForSingleObject,
};

/// What:
///     `run_elevated_file` reads one data file,
///     checks it again,
///     performs it and writes the result beside it.
///     After a setup that worked it waits for one more confirmed change or a stop.
/// Why:
///     The raised copy has no command line built from text and checks the data itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runElevatedFile(path: string, parentPid: Number | undefined): number
/// ```
pub fn run_elevated_file(
    path: &str,
    parent_pid: Option<u32>,
) -> i32 {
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
            None => return run_checked_action(path, parsed, parent_pid),
        },
    };
    write_result(path, &result);
    return 0;
}

/// What:
///     `run_checked_action` performs the already validated action.
/// Why:
///     Change,
///     stop and setup each end differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCheckedAction(path: string, action: ElevatedAction, parentPid: Number | undefined): number
/// ```
fn run_checked_action(
    path: &str,
    action: ElevatedAction,
    parent_pid: Option<u32>,
) -> i32 {
    // `match` handles the stop, the change and the setup that may wait.
    match action {
        ElevatedAction::Stop => return 0,
        ElevatedAction::Change {
            change,
        } => {
            let result: ElevatedResult = apply_change_result(&change);
            write_result(path, &result);
            return 0;
        }
        ElevatedAction::Setup {
            steps,
        } => {
            let outcome: Result<wfwc_rule_core::screen::SetupHolds, String> =
                crate::win::setup::perform_setup_steps(steps.as_slice());
            let result: ElevatedResult = match outcome {
                Ok(holds) => ElevatedResult::Setup {
                    holds: Some(holds),
                    error: None,
                },
                Err(message) => ElevatedResult::Setup {
                    holds: None,
                    error: Some(message),
                },
            };
            write_result(path, &result);
            if matches!(
                result,
                ElevatedResult::Setup {
                    error: Some(_),
                    ..
                }
            ) {
                return 0;
            }
            return wait_for_next(path, parent_pid);
        }
    }
}

/// What:
///     `apply_change_result` sends one confirmed change and wraps its answer.
/// Why:
///     The change result shape carries the service answer unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyChangeResult(change: ConfirmedChange): ElevatedResult
/// ```
fn apply_change_result(change: &crate::environment::ConfirmedChange) -> ElevatedResult {
    return ElevatedResult::Change {
        answer: apply_confirmed_change(change, &mut |found| {
            if crate::win::console::is_terminal() {
                crate::win::console::write_progress(found);
            }
        }),
    };
}

/// What:
///     `write_result` saves one result data file beside the request file.
/// Why:
///     The console process reads the raised answer from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeResult(path: string, result: ElevatedResult): void
/// ```
fn write_result(
    path: &str,
    result: &ElevatedResult,
) {
    let result_text: String = encode_elevated_result(result).unwrap_or_default();
    let result_path: String = format!("{path}.result");
    let _ = std::fs::write(result_path, result_text);
}

/// What:
///     `wait_for_next` waits for the console to hand over one more confirmed change or a stop,
///     or exits when that console is gone.
/// Why:
///     The person answers the change's own question in the console while the raised part waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForNext(path: string, parentPid: Number | undefined): number
/// ```
fn wait_for_next(
    path: &str,
    parent_pid: Option<u32>,
) -> i32 {
    let Some(pid) = parent_pid else {
        return 0;
    };
    let parent = match unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        Ok(handle) => handle,
        Err(_) => return 0,
    };
    let next_path: String = format!("{path}.next");
    let mut answer_code: i32 = 0;
    loop {
        if let Ok(text) = std::fs::read_to_string(next_path.as_str())
            && !text.trim().is_empty()
        {
            let _ = std::fs::remove_file(next_path.as_str());
            answer_code = run_follow_up(path, text.as_str());
            break;
        }
        if unsafe { WaitForSingleObject(parent, 40) } != WAIT_TIMEOUT {
            break;
        }
    }
    // SAFETY: The parent handle came from OpenProcess and is closed once.
    let _ = unsafe { CloseHandle(parent) };
    return answer_code;
}

/// What:
///     `run_follow_up` checks one follow-up change again and applies it,
///     or exits on a stop.
/// Why:
///     A follow-up goes through the same recheck as the first confirmed data file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runFollowUp(path: string, text: string): number
/// ```
fn run_follow_up(
    path: &str,
    text: &str,
) -> i32 {
    let folder: WindowsPath = WindowsPath::new(crate::win::INSTALL_FOLDER);
    let parsed: ElevatedAction = match decode_elevated_action(text) {
        Some(action) => action,
        None => {
            write_change_result(
                path,
                &refused_result("the confirmed change could not be read"),
            );
            return 0;
        }
    };
    if let Some(reason) = validate_elevated_action(&parsed, &folder) {
        write_change_result(path, &refused_result(reason.as_str()));
        return 0;
    }
    // `match` applies only a confirmed change; a stop or another setup ends the wait.
    match parsed {
        ElevatedAction::Change {
            change,
        } => write_change_result(path, &apply_change_result(&change)),
        ElevatedAction::Stop
        | ElevatedAction::Setup {
            ..
        } => {}
    }
    return 0;
}

/// What:
///     `refused_result` wraps one recheck refusal as a change result.
/// Why:
///     The console shows the same failure screen as any refused change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedResult(reason: string): ElevatedResult
/// ```
fn refused_result(reason: &str) -> ElevatedResult {
    return ElevatedResult::Change {
        answer: ChangeAnswer::Refused {
            reason: reason.to_string(),
        },
    };
}

/// What:
///     `write_change_result` saves the answer to the follow-up change.
/// Why:
///     The console reads it after sending the change to the waiting raised part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeChangeResult(path: string, result: ElevatedResult): void
/// ```
fn write_change_result(
    path: &str,
    result: &ElevatedResult,
) {
    let result_text: String = encode_elevated_result(result).unwrap_or_default();
    let result_path: String = format!("{path}.change-result");
    let _ = std::fs::write(result_path, result_text);
}
