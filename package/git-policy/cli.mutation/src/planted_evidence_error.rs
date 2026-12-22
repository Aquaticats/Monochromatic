//! The refusal types of the planted evidence port.
//!
//! What:
//!  `PlantedEvidenceError` keeps the JavaScript error name,
//!  message and Node operating-system code that fixtures record.
//! Why:
//!  Refusals and caught values are compared by name,
//!  code and exact sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class NativeVerificationError extends Error {}
//! // Node fs errors carry name Error and code ENOENT/ENOTDIR/EISDIR
//! ```

/// `std::fmt` supplies `Display`,
/// the trait that prints an error sentence.
use std::fmt;
/// `std::io` supplies the operating-system error kind used to pick a Node code.
use std::io;

/// Import the shared mutation record error so its Node code and name map here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CargoMutantsToolingError } from './error.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_error::CampaignRecordError;

/// The refusal values of planted evidence operations.
///
/// What:
///  `Verification` is a NativeVerificationError,
///  `CommandStoppedAtItsDeadline` is its deadline subclass,
///  `Io` and `Json` are Node Error values,
///  and `Run` carries a control runner failure.
/// Why:
///  Each kind keeps the exact class name and message a user sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedEvidenceError =
///   | { name: 'NativeVerificationError'; message: string }
///   | { name: 'CommandStoppedAtItsDeadlineError'; message: string }
///   | { name: 'Error'; code?: string; message: string }
///   | { name: 'SyntaxError'; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlantedEvidenceError {
    /// A NativeVerificationError refusal with its message.
    Verification {
        /// The sentence without the class name prefix.
        message: String,
    },
    /// A CommandStoppedAtItsDeadlineError refusal with its message.
    CommandStoppedAtItsDeadline {
        /// The sentence without the class name prefix.
        message: String,
    },
    /// A Node Error carrying an operating-system detail and optional code.
    Io {
        /// Node error code such as `ENOENT`,
        /// `ENOTDIR` or `EISDIR`.
        code: Option<&'static str>,
        /// The message text,
        /// starting with the code when one exists.
        message: String,
    },
    /// A JSON syntax error from a record reader.
    Json {
        /// The parser sentence.
        message: String,
    },
    /// A control runner failure with its message.
    Run {
        /// The failure sentence.
        message: String,
    },
    /// A shared mutation tooling refusal with its message.
    Tooling {
        /// The sentence without the class name prefix.
        message: String,
    },
}

/// Methods that build and read one planted evidence error.
///
/// What:
///  `verification` and `run` construct refusals,
///  while `name`,
///  `message`,
///  `code` and `js_string` expose the fields TypeScript callers read.
/// Why:
///  Fixtures compare `error.name`,
///  `error.code` and `error.message`,
///  while logs use `String(error)`.
impl PlantedEvidenceError {
    /// Build a NativeVerificationError refusal from one sentence.
    ///
    /// What:
    ///  `message` is moved into the owned refusal.
    /// Why:
    ///  The sentence outlives the operation that built it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeVerificationError(message)
    /// ```
    pub fn verification(message: impl Into<String>) -> PlantedEvidenceError {
        return PlantedEvidenceError::Verification {
            message: message.into(),
        };
    }

    /// Build a CommandStoppedAtItsDeadlineError refusal from one sentence.
    ///
    /// What:
    ///  `message` is moved into the owned deadline refusal.
    /// Why:
    ///  A command stopped by its own deadline keeps the subclass name the runner reports.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CommandStoppedAtItsDeadlineError(message)
    /// ```
    pub fn command_stopped_at_its_deadline(
        message: impl Into<String>
    ) -> PlantedEvidenceError {
        return PlantedEvidenceError::CommandStoppedAtItsDeadline {
            message: message.into(),
        };
    }

    /// Build a control runner failure from one sentence.
    ///
    /// What:
    ///  `message` is moved into the owned refusal.
    /// Why:
    ///  A runner's thrown error is reported without discarding its text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error(message)
    /// ```
    pub fn run(message: impl Into<String>) -> PlantedEvidenceError {
        return PlantedEvidenceError::Run {
            message: message.into(),
        };
    }

    /// Build a shared mutation tooling refusal from its message.
    ///
    /// What:
    ///  Stores the sentence without the class name prefix.
    /// Why:
    ///  The name is appended by `name` and `js_string`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message)
    /// ```
    pub fn tooling(message: impl Into<String>) -> PlantedEvidenceError {
        return PlantedEvidenceError::Tooling {
            message: message.into(),
        };
    }

    /// Build an operating-system failure from a Rust I/O error.
    ///
    /// What:
    ///  Maps the error kind to its Node code and prefixes the message with that code.
    /// Why:
    ///  Node reports `ENOENT: ...`,
    ///  `ENOTDIR: ...` and `EISDIR: ...`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { name: 'Error', code: error.code, message: `${error.code}: ${error.message}` }
    /// ```
    pub fn from_io(error: &io::Error) -> PlantedEvidenceError {
        let code: &'static str = node_code_of(error.kind());
        return PlantedEvidenceError::Io {
            code: Some(code),
            message: format!("{code}: {error}"),
        };
    }

    /// Convert a shared campaign record error into this error's JavaScript fields.
    ///
    /// What:
    ///  Keeps a Node code-bearing error under `Io`,
    ///  a syntax error under `Json` and anything else under `Verification`.
    /// Why:
    ///  The shared file and JSON readers report failures the same way Node does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name === 'SyntaxError' ? error : { name: error.name, code: error.code, message: error.message }
    /// ```
    pub fn from_campaign_record(error: &CampaignRecordError) -> PlantedEvidenceError {
        match error.name() {
            "SyntaxError" => {
                return PlantedEvidenceError::Json {
                    message: error.to_string(),
                };
            }
            "Error" => {
                let code: Option<&'static str> = error.code();
                let message: String = match code {
                    Some(code_text) => format!("{code_text}: {error}"),
                    None => error.to_string(),
                };
                return PlantedEvidenceError::Io {
                    code,
                    message,
                };
            }
            _other => {
                return PlantedEvidenceError::Verification {
                    message: format!("{}: {error}", error.name()),
                };
            }
        }
    }

    /// Answer the JavaScript class name.
    ///
    /// What:
    ///  Returns the fixed class name that `error.name` holds in TypeScript.
    /// Why:
    ///  Fixtures record the name beside the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &'static str {
        match self {
            PlantedEvidenceError::Verification { .. } => return "NativeVerificationError",
            PlantedEvidenceError::CommandStoppedAtItsDeadline { .. } => {
                return "CommandStoppedAtItsDeadlineError";
            }
            PlantedEvidenceError::Io { .. } | PlantedEvidenceError::Run { .. } => return "Error",
            PlantedEvidenceError::Json { .. } => return "SyntaxError",
            PlantedEvidenceError::Tooling { .. } => return "CargoMutantsToolingError",
        }
    }

    /// Borrow the message sentence.
    ///
    /// What:
    ///  Returns the `Error.message` text without the class name prefix.
    /// Why:
    ///  Caught error records compare this field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        match self {
            PlantedEvidenceError::Verification { message }
            | PlantedEvidenceError::CommandStoppedAtItsDeadline { message }
            | PlantedEvidenceError::Io { message, .. }
            | PlantedEvidenceError::Json { message }
            | PlantedEvidenceError::Run { message }
            | PlantedEvidenceError::Tooling { message } => return message.as_str(),
        }
    }

    /// Answer the optional Node error code.
    ///
    /// What:
    ///  Returns the stored code for operating-system failures and nothing otherwise.
    /// Why:
    ///  Fixtures compare the code field when Node supplies one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        match self {
            PlantedEvidenceError::Io { code, .. } => return *code,
            PlantedEvidenceError::Verification { .. }
            | PlantedEvidenceError::CommandStoppedAtItsDeadline { .. }
            | PlantedEvidenceError::Json { .. }
            | PlantedEvidenceError::Run { .. }
            | PlantedEvidenceError::Tooling { .. } => return None,
        }
    }

    /// Render the JavaScript `String(error)` form.
    ///
    /// What:
    ///  Joins the error name and its message with a colon and space.
    /// Why:
    ///  TypeScript interpolation of a caught error includes its name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${error.name}: ${error.message}`
    /// ```
    pub fn js_string(&self) -> String {
        return format!("{}: {}", self.name(), self.message());
    }
}

/// Map a Rust I/O error kind to the Node code name.
///
/// What:
///  Matches the kinds fixtures can encounter and falls back to `EIO`.
/// Why:
///  Node and Rust spell the same operating-system refusals differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeCode(kind: string): string
/// ```
fn node_code_of(kind: io::ErrorKind) -> &'static str {
    match kind {
        io::ErrorKind::NotFound => return "ENOENT",
        io::ErrorKind::AlreadyExists => return "EEXIST",
        io::ErrorKind::PermissionDenied => return "EACCES",
        io::ErrorKind::IsADirectory => return "EISDIR",
        io::ErrorKind::NotADirectory => return "ENOTDIR",
        _other => return "EIO",
    }
}

/// `Display` prints the error message without the class name prefix.
///
/// What:
///  Writes `self.message`.
/// Why:
///  `Error.message` excludes the name that `js_string` adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message
/// ```
impl fmt::Display for PlantedEvidenceError {
    /// Write the stored message into the formatter.
    ///
    /// What:
    ///  Delegates to the stored message text.
    /// Why:
    ///  Logs and test comparisons read one sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(this.message)
    /// ```
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// Mark the error as a standard failure value.
///
/// What:
///  Implements `std::error::Error`.
/// Why:
///  Callers propagate it with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Error
/// ```
impl std::error::Error for PlantedEvidenceError {}
