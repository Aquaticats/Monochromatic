//! What:
//!  Typed failures of the gate slot limiter and its legacy-lock compatibility.
//! Why:
//!  The TypeScript code throws `CargoMutantsToolingError` for rejected states and
//!  lets Node system errors carry codes such as `ENOENT` and `ESRCH`.
//!  The Rust port keeps both branches as typed values and renders the same diagnostics.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { CargoMutantsToolingError } from './error.ts';
//! ```

/// Import the shared system failure record and error code mapping.
use crate::claim_identity_errors::{
    ClaimIdentityError,
    SystemError,
};
/// Import formatting so every failure renders its diagnostic.
use std::fmt;

/// What:
///  A failure returned by a gate slot operation.
///  `Tooling` carries an exact `String` message (sibling `&str`);
///  `System` carries the shared system error record.
/// Why:
///  Callers branch on operation failures while fixtures compare the rendered name and text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// CargoMutantsToolingError | NodeJS.ErrnoException;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateSlotError {
    /// A tooling refusal with an exact operator-facing sentence.
    Tooling {
        /// Message carried by the refusal.
        message: String,
    },
    /// A Node-style system error with a code and message.
    System {
        /// Underlying system failure.
        failure: SystemError,
    },
}

/// What:
///  Constructors and queries over a gate slot failure.
/// Why:
///  Ported modules build one variant and tests compare its name,
///  code and message with captured outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.code; error.message;
/// ```
impl GateSlotError {
    /// What:
    ///  Build a tooling refusal from text that converts into an owned `String`.
    /// Why:
    ///  Validation and filesystem guards need one error shape without exceptions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message);
    /// ```
    pub fn tooling(message: impl Into<String>) -> Self {
        // What: `.into()` allocates or reuses an owned string for the stored message.
        // Why: The failure may outlive the caller's temporary formatting buffer.
        return GateSlotError::Tooling {
            message: message.into(),
        };
    }

    /// What:
    ///  Wrap one shared system failure.
    /// Why:
    ///  Filesystem and process operations propagate system errors with their code intact.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error;
    /// ```
    pub fn system(failure: SystemError) -> Self {
        return GateSlotError::System {
            failure,
        };
    }

    /// What:
    ///  Convert a Rust I/O failure into the shared system error.
    /// Why:
    ///  Standard library calls return `std::io::Error`,
    ///  while fixtures compare Node codes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error;
    /// ```
    pub fn from_io(error: std::io::Error) -> Self {
        return GateSlotError::system(SystemError::from_io(&error));
    }

    /// What:
    ///  Convert a claim identity failure into a gate slot failure.
    /// Why:
    ///  Claim liveness and process identity helpers are shared with the mutation engine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    pub fn from_claim_error(error: ClaimIdentityError) -> Self {
        return match error {
            ClaimIdentityError::Tooling {
                failure,
            } => GateSlotError::tooling(failure.to_string()),
            ClaimIdentityError::System {
                failure,
            } => GateSlotError::System {
                failure,
            },
        };
    }

    /// What:
    ///  JavaScript error name of this failure.
    /// Why:
    ///  Fixture rows record `CargoMutantsToolingError` for refusals and `Error` for system failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            GateSlotError::Tooling {
                message: _,
            } => "CargoMutantsToolingError",
            GateSlotError::System {
                failure: _,
            } => "Error",
        };
    }

    /// What:
    ///  Node-style error code,
    ///  empty for a tooling refusal.
    /// Why:
    ///  Missing-file and missing-process branches read codes instead of parsing text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code ?? '';
    /// ```
    pub fn code(&self) -> &str {
        return match self {
            GateSlotError::Tooling {
                message: _,
            } => "",
            GateSlotError::System {
                failure,
            } => failure.code.as_str(),
        };
    }

    /// What:
    ///  Plain error message without the JavaScript class prefix.
    /// Why:
    ///  Captured rejection rows compare this text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return match self {
            GateSlotError::Tooling {
                message,
            } => message.as_str(),
            GateSlotError::System {
                failure,
            } => failure.message.as_str(),
        };
    }

    /// What:
    ///  Renders the failure as JavaScript `String(error)` does.
    /// Why:
    ///  Wrapped diagnostics embed inner failures with their class prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error);
    /// ```
    pub fn js_string(&self) -> String {
        return match self {
            GateSlotError::Tooling {
                message,
            } => format!("CargoMutantsToolingError: {message}"),
            GateSlotError::System {
                failure,
            } => failure.js_string(),
        };
    }

    /// What:
    ///  Whether the failure names a missing path.
    /// Why:
    ///  Missing legacy lock files are normal while vanished claim files are retried.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code === 'ENOENT';
    /// ```
    pub fn is_missing(&self) -> bool {
        return self.code() == "ENOENT";
    }
}

/// What:
///  Renders a failure through the standard display interface.
/// Why:
///  Printing a failure yields its plain message without an extra wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for GateSlotError {
    /// Writes the failure's plain message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// What:
///  Marks the failure as a standard Rust error.
/// Why:
///  Callers can propagate it through `?` and boxed errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof Error;
/// ```
impl std::error::Error for GateSlotError {}
