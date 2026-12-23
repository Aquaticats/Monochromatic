//! What:
//!     The raised copy of wfwc:
//!     it connects to the console's private pipe,
//!     reads one confirmed action at a time,
//!     checks each again,
//!     does that work,
//!     and after setup reads at most one more confirmed change or a stop.
//! Why:
//!     One permission window covers the first setup and the change the person confirms next,
//!     and the raised part acts on nothing that was not confirmed in the console.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runElevatedFile(pipeName: string, parentPid: number | undefined): number;
//! ```

/// What:
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, decode_elevated_action, encode_elevated_result, validate_elevated_action }`
///     are the action shapes and rechecks.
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
///     `crate::environment::ChangeAnswer` is the command-side change answer.
/// Why:
///     The raised part reports a refused change as data.
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     `crate::uninstall_types::UninstallOutcome` is what the Windows removal returned.
/// Why:
///     The raised copy reports the removal summary or failure as structured data.
use crate::uninstall_types::UninstallOutcome;
/// What:
///     `crate::win::elevation_apply::apply_confirmed_change` sends one confirmed change to the service.
/// Why:
///     The raised part applies the change through the one sender.
use crate::win::elevation_apply::apply_confirmed_change;
/// What:
///     `crate::win::elevation_pipe::open_client_pipe` connects with identification-only security.
/// Why:
///     The raised copy checks its server is the console process that started it.
use crate::win::elevation_pipe::open_client_pipe;
/// What:
///     `crate::win::elevation_pipe_io::PipeStream` is the connected stream to the console.
/// Why:
///     Both sides exchange framed messages over this one stream.
use crate::win::elevation_pipe_io::PipeStream;
/// What:
///     `wfwc_rule_core::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     Validation checks setup steps against the fixed install folder.
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_service_messages::{ read_frame, write_frame }` are the shared framed message helpers.
/// Why:
///     A half-written message waits for the rest and an oversized one is refused.
use wfwc_service_messages::{
    read_frame,
    write_frame,
};

/// What:
///     `run_elevated_file` connects to the console's pipe,
///     reads one action at a time,
///     checks each again and does that work.
///     After a setup that worked it reads one more confirmed change or a stop.
/// Why:
///     The raised copy has no command line built from text and checks every message itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runElevatedFile(pipeName: string, parentPid: number | undefined): number
/// ```
pub fn run_elevated_file(
    pipe_name: &str,
    parent_pid: Option<u32>,
) -> i32 {
    let Some(parent) = parent_pid else {
        return 1;
    };
    let mut stream: PipeStream = match open_client_pipe(pipe_name, parent) {
        Ok(value) => value,
        Err(_) => return 1,
    };
    let folder: WindowsPath = WindowsPath::new(crate::win::INSTALL_FOLDER);
    loop {
        let bytes: Vec<u8> = match read_frame(&mut stream) {
            Ok(value) => value,
            Err(_) => return 0,
        };
        let text: String = match String::from_utf8(bytes) {
            Ok(value) => value,
            Err(_) => return refuse(&mut stream, "the confirmed change could not be read"),
        };
        let parsed: ElevatedAction = match decode_elevated_action(text.as_str()) {
            Some(value) => value,
            None => return refuse(&mut stream, "the confirmed change could not be read"),
        };
        if let Some(reason) = validate_elevated_action(&parsed, &folder) {
            return refuse(&mut stream, reason.as_str());
        }
        // `match` runs one checked action and keeps reading only after a good setup.
        match parsed {
            ElevatedAction::Stop => return 0,
            ElevatedAction::Change {
                change,
            } => {
                let result: ElevatedResult = apply_change_result(change.as_ref());
                write_result(&mut stream, &result);
                return 0;
            }
            ElevatedAction::Setup {
                steps,
            } => {
                let result: ElevatedResult = setup_result(steps.as_slice());
                write_result(&mut stream, &result);
                if matches!(
                    result,
                    ElevatedResult::Setup {
                        error: Some(_),
                        ..
                    }
                ) {
                    return 0;
                }
            }
            ElevatedAction::Uninstall {
                keep_decisions,
                person_folder,
            } => {
                let result: ElevatedResult = uninstall_result(keep_decisions);
                write_result(&mut stream, &result);
                if let Some(saved_lists) = person_folder {
                    crate::win::uninstall_files::remove_person_folder_at(saved_lists.as_str());
                }
                return 0;
            }
        }
    }
}

/// What:
///     `setup_result` performs the confirmed setup steps and wraps what they reported.
/// Why:
///     The console reads what holds or the plain setup error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupResult(steps: SetupStep[]): ElevatedResult
/// ```
fn setup_result(steps: &[wfwc_rule_core::screen::SetupStep]) -> ElevatedResult {
    let outcome: Result<wfwc_rule_core::screen::SetupHolds, String> =
        crate::win::setup::perform_setup_steps(steps);
    // `match` wraps the setup holds or its error as a setup result.
    return match outcome {
        Ok(holds) => ElevatedResult::Setup {
            holds: Some(holds),
            error: None,
        },
        Err(message) => ElevatedResult::Setup {
            holds: None,
            error: Some(message),
        },
    };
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
fn apply_change_result(change: &ConfirmedChange) -> ElevatedResult {
    return ElevatedResult::Change {
        answer: apply_confirmed_change(change, &mut |found| {
            if crate::win::console::is_terminal() {
                crate::win::console::write_progress(found);
            }
        }),
    };
}

/// What:
///     `uninstall_result` performs the removal and wraps its outcome as an elevated result.
/// Why:
///     The console reads what stayed and went from the waiting raised copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallResult(keepDecisions: boolean): ElevatedResult
/// ```
fn uninstall_result(keep_decisions: bool) -> ElevatedResult {
    // `match` wraps a done summary or the failure text as the uninstall result.
    match crate::win::uninstall::perform_uninstall(keep_decisions) {
        UninstallOutcome::Done(summary) => {
            return ElevatedResult::Uninstall {
                summary: Some(summary),
                error: None,
            };
        }
        UninstallOutcome::Failed(message) => {
            return ElevatedResult::Uninstall {
                summary: None,
                error: Some(message),
            };
        }
        UninstallOutcome::PermissionDenied => {
            return ElevatedResult::Uninstall {
                summary: None,
                error: Some("Windows did not give permission".to_string()),
            };
        }
    }
}

/// What:
///     `write_result` sends one framed result message to the console.
/// Why:
///     The console reads the raised answer from the same pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeResult(stream: PipeStream, result: ElevatedResult): void
/// ```
fn write_result(
    stream: &mut PipeStream,
    result: &ElevatedResult,
) {
    let text: String = encode_elevated_result(result).unwrap_or_default();
    let _ = write_frame(stream, text.as_bytes());
}

/// What:
///     `refuse` sends one refused change answer and ends the raised copy.
/// Why:
///     The console shows the same failure screen as any refused change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuse(stream: PipeStream, reason: string): number
/// ```
fn refuse(
    stream: &mut PipeStream,
    reason: &str,
) -> i32 {
    let result: ElevatedResult = ElevatedResult::Change {
        answer: ChangeAnswer::Refused {
            reason: reason.to_string(),
        },
    };
    write_result(stream, &result);
    return 0;
}
