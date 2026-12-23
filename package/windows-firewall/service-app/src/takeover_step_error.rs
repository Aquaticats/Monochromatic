//! What:
//!     The readable failure text and structured why of one failed take-over step,
//!     including a file held open by another program and the programs Windows names.
//! Why:
//!     The console needs the step and its reason as data so the screen can name the file or service to fix.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type TakeoverStepError = { message: string; reason: TakeoverFailureReason };
//! export function isFileInUseError(rawOsError: number | undefined, message: string): boolean
//! ```

/// What:
///     `Path` is the standard library's borrowed file-system path.
/// Why:
///     File errors name the exact file that could not be read,
///     replaced or removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::Path;
/// What:
///     `TakeoverFailureReason` is the structured why rule-core turns into plain words.
/// Why:
///     The service sends the kind,
///     file path and program names instead of prose the screen would parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailureReason } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::TakeoverFailureReason;

/// What:
///     `SHARING_VIOLATION_OS_ERROR` and `LOCK_VIOLATION_OS_ERROR` are Windows errors 32 and 33.
/// Why:
///     A rename or remove that Windows refuses because another program holds the file carries one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARING_VIOLATION_OS_ERROR = 32;
/// const LOCK_VIOLATION_OS_ERROR = 33;
/// ```
const SHARING_VIOLATION_OS_ERROR: i32 = 32;
/// Windows error 33,
/// a lock violation on the file.
const LOCK_VIOLATION_OS_ERROR: i32 = 33;

/// What:
///     `TakeoverStepError` carries the command's readable message and the reason a screen shows.
///     Its sibling is a bare `String`,
///     which would make the screen guess whether a file is open or Windows failed another way.
/// Why:
///     The service records the reason in the ending line and prints the message to stderr as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverStepError = { message: string; reason: TakeoverFailureReason };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TakeoverStepError {
    /// The error text the service command prints on standard error.
    pub message: String,
    /// The structured why the console screen prints under `Why:`.
    pub reason: TakeoverFailureReason,
}

/// What:
///     `is_file_in_use_error` says whether one Windows error means another program holds the file.
/// Why:
///     Both Windows error codes and their message text decide whether to ask the restart manager and show the close advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFileInUseError(rawOsError: number | undefined, message: string): boolean {
///   if (rawOsError === 32 || rawOsError === 33) return true;
///   const lower = message.toLowerCase();
///   return lower.includes('being used by another process') || lower.includes('used by another process') || lower.includes('sharing violation') || lower.includes('lock violation');
/// }
/// ```
pub fn is_file_in_use_error(
    raw_os_error: Option<i32>,
    message: &str,
) -> bool {
    if raw_os_error == Some(SHARING_VIOLATION_OS_ERROR)
        || raw_os_error == Some(LOCK_VIOLATION_OS_ERROR)
    {
        // `true` says Windows itself reported the file held open.
        return true;
    }
    // `lower` compares the English Windows message text without letter case.
    let lower: String = message.to_ascii_lowercase();
    return lower.contains("being used by another process")
        || lower.contains("used by another process")
        || lower.contains("sharing violation")
        || lower.contains("lock violation");
}

/// What:
///     `holder_programs` asks the restart manager which programs hold one file on Windows.
/// Why:
///     Windows names the program cheaply and the screen can say which one to close.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holderPrograms(path: string): string[] { return restartedManagerPrograms(path); }
/// ```
#[cfg(windows)]
fn holder_programs(path: &Path) -> Vec<String> {
    return crate::win::restart_manager::programs_holding_file(path);
}

/// What:
///     `holder_programs` returns no names on Linux tests and checks that do not run Windows.
/// Why:
///     The pure classification and message rules stay testable without Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holderPrograms(path: string): string[] { return []; }
/// ```
#[cfg(not(windows))]
fn holder_programs(_path: &Path) -> Vec<String> {
    // `Vec::new()` is the empty list of program names.
    return Vec::new();
}

/// What:
///     `TakeoverStepError` constructors build each reason kind once.
/// Why:
///     Every file call and service start reports the same structured shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TakeoverStepError {
///   static other(message: string): TakeoverStepError;
///   static serviceStart(service: string, message: string): TakeoverStepError;
///   static fromFileError(action: string, path: string, error: Error): TakeoverStepError;
/// }
/// ```
impl TakeoverStepError {
    /// What:
    ///     `other` wraps any error text with no named kind.
    /// Why:
    ///     Unforeseen Windows failures still show what Windows said.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static other(message: string): TakeoverStepError {
    ///   return { message, reason: { kind: 'other', message } };
    /// }
    /// ```
    pub fn other(message: String) -> Self {
        return Self {
            reason: TakeoverFailureReason::Other {
                message: message.clone(),
            },
            message,
        };
    }

    /// What:
    ///     `service_start` names the Windows service that could not start and what Windows said.
    /// Why:
    ///     A failed service start tells the person the service to check by name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static serviceStart(service: string, message: string): TakeoverStepError {
    ///   return { message, reason: { kind: 'service_start', service, message } };
    /// }
    /// ```
    pub fn service_start(
        service: &str,
        message: String,
    ) -> Self {
        return Self {
            reason: TakeoverFailureReason::ServiceStart {
                service: service.to_string(),
                message: message.clone(),
            },
            message,
        };
    }

    /// What:
    ///     `from_file_error` turns one file-system error into a readable message and file-in-use or other reason.
    /// Why:
    ///     A held file names its exact path and holder programs while every other error keeps Windows' text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromFileError(action: string, path: string, error: StdIoError): TakeoverStepError {
    ///   const message = `${action} ${path}: ${error.message}`;
    ///   if (isFileInUseError(error.rawOsError, error.message)) {
    ///     return { message, reason: { kind: 'file_in_use', path, programs: holderPrograms(path) } };
    ///   }
    ///   return { message, reason: { kind: 'other', message } };
    /// }
    /// ```
    pub fn from_file_error(
        action: &str,
        path: &Path,
        error: &std::io::Error,
    ) -> Self {
        // `path_text` is the full file path a screen names.
        let path_text: String = path.display().to_string();
        // `error_text` is the std message with the Windows error number when there is one.
        let error_text: String = error.to_string();
        // `message` keeps the older readable service error shape.
        let message: String = format!("{action} {path_text}: {error_text}");
        if is_file_in_use_error(error.raw_os_error(), error_text.as_str()) {
            // `holder_programs` asks Windows' restart manager for the programs holding the file.
            let programs: Vec<String> = holder_programs(path);
            return Self {
                reason: TakeoverFailureReason::FileInUse {
                    path: path_text,
                    programs,
                },
                message,
            };
        }
        // `Self { ... }` returns the unforeseen error with Windows' own message.
        return Self {
            reason: TakeoverFailureReason::Other {
                message: message.clone(),
            },
            message,
        };
    }
}

/// What:
///     `From<String>` turns a plain step error into an other-reason step error.
/// Why:
///     Existing `?` returns keep working while the failure handler receives one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromString(message: string): TakeoverStepError { return TakeoverStepError.other(message); }
/// ```
impl From<String> for TakeoverStepError {
    /// What:
    ///     `from` wraps a plain message as an `other` reason.
    /// Why:
    ///     Steps that already carry exact text need no second conversion at each call.
    fn from(message: String) -> Self {
        return Self::other(message);
    }
}

/// What:
///     `mod tests` declares the file-in-use classification controls.
/// Why:
///     Windows error codes and message text are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_step_error_tests.rs` beside `takeover_step_error.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_step_error_tests.rs"]
mod tests;
