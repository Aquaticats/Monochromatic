//! What:
//!  The typed failures of claim records,
//!  process identity reads and process-limit checks.
//! Why:
//!  The TypeScript modules throw `CargoMutantsToolingError` with exact sentences and
//!  let Node system errors carry codes such as `ENOENT` and `ESRCH`.
//!  The Rust port keeps both branches as typed records and renders the same diagnostics.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { CargoMutantsToolingError } from './error.ts';
//! ```

/// Import formatting so each failure renders its recorded sentence.
use std::fmt;

/// What:
///  Linux error number for a missing path.
/// Why:
///  Node names this `ENOENT`,
///  which decides a vanished process or claim directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENOENT = 2;
/// ```
const LINUX_ENOENT: i32 = 2;

/// What:
///  Linux error number for a missing process.
/// Why:
///  Node names this `ESRCH`,
///  which `readProcessBirth` treats as a vanished process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ESRCH = 3;
/// ```
const LINUX_ESRCH: i32 = 3;

/// What:
///  Linux error number for a refused operation.
/// Why:
///  Node names this `EACCES`,
///  which distinguishes a refusal from a vanished process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EACCES = 13;
/// ```
const LINUX_EACCES: i32 = 13;

/// What:
///  Linux error number for a file where a directory was expected.
/// Why:
///  Node names this `ENOTDIR`,
///  which some listing failures carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENOTDIR = 20;
/// ```
const LINUX_ENOTDIR: i32 = 20;

/// What:
///  Linux error number for a directory where a file was expected.
/// Why:
///  Node names this `EISDIR`,
///  which a read of a directory carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EISDIR = 21;
/// ```
const LINUX_EISDIR: i32 = 21;

/// What:
///  Linux error number for an invalid argument.
/// Why:
///  Node names this `EINVAL`,
///  such as a `readlink` that was not a symbolic link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EINVAL = 22;
/// ```
const LINUX_EINVAL: i32 = 22;

/// What:
///  Linux error number for an existing path.
/// Why:
///  Node names this `EEXIST`,
///  which exclusive publication may report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EEXIST = 17;
/// ```
const LINUX_EEXIST: i32 = 17;

/// What:
///  Linux error number for a permission failure.
/// Why:
///  Node names this `EPERM`,
///  which a refused operation may carry instead of `EACCES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EPERM = 1;
/// ```
const LINUX_EPERM: i32 = 1;

/// What:
///  A caught Node-style system failure with its code and message.
/// Why:
///  Tests inject failures the host cannot show with `code` and `message`,
///  and the application sentences embed `${String(error)}` which starts with `Error:`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.assign(new Error(message), { code });
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemError {
    /// Node-style error code such as `ENOENT`;
    /// empty when the failure carries none.
    pub code: String,
    /// Plain error message without the `Error:` prefix.
    pub message: String,
}

/// What:
///  Construction and rendering helpers for a system failure.
/// Why:
///  Filesystem errors and injected fixture failures share one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code; error.message; String(error);
/// ```
impl SystemError {
    /// What:
    ///  Builds a system failure from a Node-style code and message.
    /// Why:
    ///  Fixture replay injects the recorded `code` and `message` unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const error = Object.assign(new Error(message), { code });
    /// ```
    pub fn new(
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        return Self {
            code: code.into(),
            message: message.into(),
        };
    }

    /// What:
    ///  Converts a Rust filesystem error into the Node-style code and message.
    /// Why:
    ///  Missing-process and missing-path branches branch on the Node code names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { code: error.code, message: error.message };
    /// ```
    pub fn from_io(error: &std::io::Error) -> Self {
        return Self {
            code: io_error_code(error).to_string(),
            message: error.to_string(),
        };
    }

    /// What:
    ///  The JavaScript error class name of a system failure.
    /// Why:
    ///  Captured rejections compare `error.name` beside its code and message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return "Error";
    }

    /// What:
    ///  Renders the failure as JavaScript `String(error)` does.
    /// Why:
    ///  Wrapped application messages embed the cause with its error class prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error);
    /// ```
    pub fn js_string(&self) -> String {
        return format!("Error: {}", self.message);
    }
}

/// What:
///  Maps the common Linux error numbers to the code names Node uses.
/// Why:
///  Process-gone and missing-path branches read codes instead of comparing messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code;
/// ```
pub fn io_error_code(error: &std::io::Error) -> &'static str {
    return match error.raw_os_error() {
        Some(LINUX_ENOENT) => "ENOENT",
        Some(LINUX_ESRCH) => "ESRCH",
        Some(LINUX_EACCES) => "EACCES",
        Some(LINUX_ENOTDIR) => "ENOTDIR",
        Some(LINUX_EISDIR) => "EISDIR",
        Some(LINUX_EINVAL) => "EINVAL",
        Some(LINUX_EEXIST) => "EEXIST",
        Some(LINUX_EPERM) => "EPERM",
        _ => "",
    };
}

/// What:
///  The application failures these modules report with exact TypeScript sentences.
/// Why:
///  Callers branch on each failing input while tests compare the complete message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CargoMutantsToolingError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CargoMutantsToolingError {
    /// A Linux stat record has no `)` closing the command name.
    MissingClosingParenthesis,
    /// A running Linux stat record ends before field twenty-two or leaves it empty.
    MissingStartTicks,
    /// A process record could not be read for a reason other than the process being gone.
    ProcessStatUnreadable {
        /// Process id whose record was read.
        pid: u64,
        /// Path of the record.
        path: String,
        /// Rendered cause,
        /// already prefixed as JavaScript `String(error)`.
        cause: String,
    },
    /// The current boot id file could not be read.
    BootIdUnreadable {
        /// Path of the boot id file.
        path: String,
        /// Rendered cause,
        /// already prefixed as JavaScript `String(error)`.
        cause: String,
    },
    /// `/proc/self/stat` reports another process id than this process has.
    CurrentProcMismatch {
        /// Reported id rendered as JavaScript text.
        reported: String,
        /// Id the process itself has.
        own: u64,
    },
    /// The current process record vanished or exited,
    /// so it cannot own a claim.
    CurrentProcessUnidentified {
        /// This process's id.
        pid: u64,
    },
    /// A live owner of the local namespace could not be judged.
    LiveOwnerUndecidable {
        /// Claim file path named in the refusal.
        path: String,
        /// Recorded owner process id.
        pid: u64,
        /// Rendered inner failure,
        /// already prefixed as JavaScript `String(error)`.
        cause: String,
    },
}

/// What:
///  The TypeScript class name of the application failure.
/// Why:
///  Rejection fixtures compare this name beside the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name === 'CargoMutantsToolingError';
/// ```
impl CargoMutantsToolingError {
    /// What:
    ///  Returns the fixed class name.
    /// Why:
    ///  Fixture records keep the thrown JavaScript name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 'CargoMutantsToolingError';
    /// ```
    pub fn name(&self) -> &'static str {
        return "CargoMutantsToolingError";
    }
}

/// What:
///  Renders each application failure as the exact TypeScript sentence.
/// Why:
///  People read these diagnostics and fixtures compare them whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for CargoMutantsToolingError {
    /// What:
    ///  Writes one failure's sentence.
    /// Why:
    ///  Tests and callers read one text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new CargoMutantsToolingError(message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            CargoMutantsToolingError::MissingClosingParenthesis => {
                formatter.write_str(
                    "A Linux process record has no closing parenthesis after the command name, so its start time cannot be read.",
                )
            }
            CargoMutantsToolingError::MissingStartTicks => {
                formatter.write_str(
                    "A Linux process record ends before its start time field, so its start time cannot be read.",
                )
            }
            CargoMutantsToolingError::ProcessStatUnreadable {
                pid,
                path,
                cause,
            } => {
                write!(
                    formatter,
                    "Whether process {pid} runs cannot be decided: {path} cannot be read ({cause})."
                )
            }
            CargoMutantsToolingError::BootIdUnreadable {
                path,
                cause,
            } => {
                write!(
                    formatter,
                    "The boot id cannot be read from {path} ({cause}), so an owner of an earlier boot could not be told from one of this boot."
                )
            }
            CargoMutantsToolingError::CurrentProcMismatch {
                reported,
                own,
            } => {
                write!(
                    formatter,
                    "The /proc this process sees describes another PID namespace: it reports id {reported} for the process that has id {own}."
                )
            }
            CargoMutantsToolingError::CurrentProcessUnidentified {
                pid,
            } => {
                write!(
                    formatter,
                    "This process (id {pid}) cannot be identified, so it cannot own a claim."
                )
            }
            CargoMutantsToolingError::LiveOwnerUndecidable {
                path,
                pid,
                cause,
            } => {
                write!(
                    formatter,
                    "{path} names process {pid}, and whether it still runs cannot be decided ({cause}); nothing was changed. If it does not run, remove the file and run the command again."
                )
            }
        };
    }
}

/// What:
///  Either an application refusal or a Node-style system error.
/// Why:
///  Public operations parse claims,
///  read files and scan process directories,
///  and callers need to see which kind stopped them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// CargoMutantsToolingError | NodeJS.ErrnoException;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimIdentityError {
    /// A tooling refusal with an exact message.
    Tooling {
        /// The tooling refusal.
        failure: CargoMutantsToolingError,
    },
    /// A Node-style system error with its code.
    System {
        /// The system failure.
        failure: SystemError,
    },
}

/// What:
///  Helpers that read the name,
///  code and rendered form of a failure.
/// Why:
///  Error classification and fixture comparison share these queries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.code; String(error);
/// ```
impl ClaimIdentityError {
    /// What:
    ///  Wraps one tooling refusal.
    /// Why:
    ///  Call sites name the failing branch without repeating the enum wrapper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message);
    /// ```
    pub fn tooling(error: CargoMutantsToolingError) -> Self {
        return ClaimIdentityError::Tooling {
            failure: error,
        };
    }

    /// What:
    ///  Wraps one system failure.
    /// Why:
    ///  Converts filesystem failures and injected errors into one result error type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error;
    /// ```
    pub fn system(error: SystemError) -> Self {
        return ClaimIdentityError::System {
            failure: error,
        };
    }

    /// What:
    ///  Converts a Rust filesystem error into the shared failure.
    /// Why:
    ///  Filesystem calls propagate with `?` into `ClaimIdentityError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error;
    /// ```
    pub fn from_io(error: std::io::Error) -> Self {
        return ClaimIdentityError::System {
            failure: SystemError::from_io(&error),
        };
    }

    /// What:
    ///  The JavaScript error class name this failure renders as.
    /// Why:
    ///  Fixtures compare `error.name` for both branches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            ClaimIdentityError::Tooling {
                failure,
            } => failure.name(),
            ClaimIdentityError::System {
                failure,
            } => failure.name(),
        };
    }

    /// What:
    ///  The Node-style error code,
    ///  or empty text when the failure has none.
    /// Why:
    ///  Process-gone and missing-path decisions read this code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code ?? '';
    /// ```
    pub fn code(&self) -> &str {
        return match self {
            ClaimIdentityError::Tooling {
                failure: _,
            } => "",
            ClaimIdentityError::System {
                failure,
            } => failure.code.as_str(),
        };
    }

    /// What:
    ///  Renders the failure as JavaScript `String(error)` does.
    /// Why:
    ///  Wrapped messages include the inner error's name and sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error);
    /// ```
    pub fn js_string(&self) -> String {
        return match self {
            ClaimIdentityError::Tooling {
                failure,
            } => format!("CargoMutantsToolingError: {failure}"),
            ClaimIdentityError::System {
                failure,
            } => failure.js_string(),
        };
    }

    /// What:
    ///  Whether the failure names a missing path.
    /// Why:
    ///  Missing process records and missing directory entries are mapped to gone or vanished.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code === 'ENOENT';
    /// ```
    pub fn is_missing(&self) -> bool {
        return self.code() == "ENOENT";
    }

    /// What:
    ///  Whether the failure says a process record is gone.
    /// Why:
    ///  Both `ENOENT` and `ESRCH` mean the process no longer exists for a stat read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isMissing(error) || error.code === 'ESRCH';
    /// ```
    pub fn is_process_gone(&self) -> bool {
        let code: &str = self.code();
        return code == "ENOENT" || code == "ESRCH";
    }
}

/// What:
///  Renders a failure's plain message.
/// Why:
///  Formatting and diagnostics can print either branch without matching first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for ClaimIdentityError {
    /// What:
    ///  Writes the tooling sentence or the system message.
    /// Why:
    ///  Tests compare application messages through `to_string`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            ClaimIdentityError::Tooling {
                failure,
            } => failure.fmt(formatter),
            ClaimIdentityError::System {
                failure,
            } => formatter.write_str(failure.message.as_str()),
        };
    }
}

/// What:
///  Converts a system failure into the shared failure enum for `?` propagation.
/// Why:
///  File readers return system failures directly while record readers return either branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error;
/// ```
impl From<SystemError> for ClaimIdentityError {
    /// What:
    ///  Wraps the system failure in its enum variant.
    /// Why:
    ///  `?` on a file read converts the error without a match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error;
    /// ```
    fn from(error: SystemError) -> Self {
        return ClaimIdentityError::System {
            failure: error,
        };
    }
}

/// What:
///  Marks both failures as standard Rust errors.
/// Why:
///  Callers can propagate them through `?` and boxes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof Error;
/// ```
impl std::error::Error for ClaimIdentityError {}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "claim_identity_errors_tests.rs"]
mod tests;
