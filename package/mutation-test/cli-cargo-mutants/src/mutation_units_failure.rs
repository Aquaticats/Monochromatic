//! What:
//!  The typed failure record shared by the mutation unit helper modules,
//!  and the check the launcher main uses to tell an operator fix from a defect.
//! Why:
//!  Rejected options and refused launches print their exact tooling message,
//!  while a failed program start or a host fault keeps its own name and message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { CargoMutantsToolingError } from './error.ts';
//! // error instanceof CargoMutantsToolingError
//! ```

/// Import formatting so the failure prints its message.
use std::fmt;

/// Import the shared operational error with exact operator-facing sentences.
use crate::mutation_arguments_error::CargoMutantsToolingError;

/// What:
///  `MutationUnitsError` separates a reviewable tooling refusal from an unexpected
///  host or program failure.
///  The variants are a typed branch record instead of checking error classes at run time.
/// Why:
///  `CargoMutantsToolingError` is printed without a stack trace,
///  while any other failure propagates to the caller with its own name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MutationUnitsError =
///   | { kind: 'tooling'; error: CargoMutantsToolingError }
///   | { kind: 'unexpected'; name: string; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutationUnitsError {
    /// What:
    ///  `Tooling` wraps the shared error whose message a person can act on.
    /// Why:
    ///  Launcher main prints only this variant's message and returns exit status one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message)
    /// ```
    Tooling(/** The shared refusal whose message a person can act on. */ CargoMutantsToolingError),
    /// What:
    ///  `Unexpected` keeps the name and message of an error the person did not cause
    ///  or cannot fix through an option.
    ///  `String` owns both texts because the failure outlives the call that produced it.
    /// Why:
    ///  Launcher main rethrows this branch unchanged and reports nothing itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RangeError(message)
    /// ```
    Unexpected {
        /// The JavaScript-style error class name,
        /// such as `Error` or `RangeError`.
        name: String,
        /// The exact diagnostic message.
        message: String,
    },
}

/// What:
///  Construction and branch-reading helpers for `MutationUnitsError`.
/// Why:
///  Callers build one exact rejection or unexpected failure and tests read its kind,
///  name and message without decoding display text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl MutationUnitsError {
    /// What:
    ///  Build a tooling refusal whose message a person can act on.
    /// Why:
    ///  Every option and launch rejection shares this carrier and the fixed class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message)
    /// ```
    pub fn tooling(message: impl Into<String>) -> Self {
        // What: Wrap the message in the shared tooling error.
        // Why: Launcher main recognizes the Tooling variant by its type.
        return Self::Tooling(CargoMutantsToolingError::new(message));
    }

    /// What:
    ///  Build an unexpected failure with its class name and message.
    /// Why:
    ///  A host or program failure keeps both fields when it propagates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'unexpected', name, message }
    /// ```
    pub fn unexpected(
        name: &str,
        message: impl Into<String>,
    ) -> Self {
        // What: Convert the borrowed name and message into owned text.
        // Why: The error must outlive the call that built it.
        let owned_name: String = String::from(name);
        let owned_message: String = message.into();
        return Self::Unexpected {
            name: owned_name,
            message: owned_message,
        };
    }

    /// The error class name its users and captures show.
    pub fn name(&self) -> &str {
        // What: Match each branch so tooling keeps the shared class name.
        // Why: Fixture captures compare this name beside the message.
        return match self {
            Self::Tooling(error) => error.name(),
            Self::Unexpected {
                name,
                ..
            } => name.as_str(),
        };
    }

    /// The exact diagnostic message.
    pub fn message(&self) -> &str {
        // What: Match each branch so tooling reads the wrapped message.
        // Why: Rejection fixtures compare the whole message.
        return match self {
            Self::Tooling(error) => error.message(),
            Self::Unexpected {
                message,
                ..
            } => message.as_str(),
        };
    }

    /// The wrapped tooling error when this branch is a tooling refusal.
    pub fn tooling_error(&self) -> Option<&CargoMutantsToolingError> {
        // What: Match the Tooling variant and borrow its error value.
        // Why: Tests compare the shared error's name and message directly.
        return match self {
            Self::Tooling(error) => Some(error),
            Self::Unexpected {
                ..
            } => None,
        };
    }
}

/// What:
///  `Display` renders the same words a person or a capture expects.
/// Why:
///  Tooling refusals print their sentence only,
///  while unexpected failures include their class name like a JavaScript error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof CargoMutantsToolingError ? error.message : `${error.name}: ${error.message}`;
/// ```
impl fmt::Display for MutationUnitsError {
    /// Write the branch's diagnostic text.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Branch on the typed error variant.
        // Why: Only the tooling branch has a bare message to print.
        return match self {
            Self::Tooling(error) => formatter.write_str(error.message()),
            Self::Unexpected {
                name,
                message,
            } => write!(formatter, "{name}: {message}"),
        };
    }
}

/// The standard error trait lets `?` and generic error carriers use the failure.
impl std::error::Error for MutationUnitsError {}

/// What:
///  `LauncherFailure` is the one question the launcher main asks of an error:
///  whether it carries a message written for the person at the terminal.
/// Why:
///  The launcher main works with any caller's typed error while tooling refusals
///  alone are printed and turned into exit status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface LauncherFailure { toolingMessage(): string | undefined }
/// ```
pub trait LauncherFailure {
    /// The operator-facing message of a tooling refusal,
    /// or nothing when the failure is a defect or host problem.
    fn tooling_message(&self) -> Option<&str>;
}

/// What:
///  `impl LauncherFailure for MutationUnitsError` exposes the Tooling message only.
/// Why:
///  Unexpected failures must continue to the caller instead of being printed as advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof CargoMutantsToolingError ? error.message : undefined;
/// ```
impl LauncherFailure for MutationUnitsError {
    /// Return the tooling message exactly when this is the Tooling branch.
    fn tooling_message(&self) -> Option<&str> {
        // What: Borrow the wrapped error only for the Tooling variant.
        // Why: Unexpected failures must report no tooling message.
        return match self {
            Self::Tooling(error) => Some(error.message()),
            Self::Unexpected {
                ..
            } => None,
        };
    }
}
