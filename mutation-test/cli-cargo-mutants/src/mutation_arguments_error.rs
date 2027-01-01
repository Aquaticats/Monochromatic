//! What:
//!  The operational error the shared mutation arguments report with an exact message.
//! Why:
//!  A bad option is explained without a stack trace,
//!  and callers and fixture tests compare the message bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { CargoMutantsToolingError } from './error.ts';
//! ```

/// Import formatting so the error prints its message.
use std::fmt;

/// What:
///  An operational failure with one explanatory message.
///  `message` is an owned `String` (sibling of borrowed `&str`),
///  because the error outlives the option text it describes.
/// Why:
///  Every validator reports a failure the launcher can print without a stack trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class CargoMutantsToolingError extends Error {
///   constructor(message: string) { super(message); this.name = 'CargoMutantsToolingError'; }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoMutantsToolingError {
    /// The exact operator-facing sentence.
    message: String,
}

/// What:
///  Helpers that read the error's class name and message.
/// Why:
///  Fixture rows compare both values and callers classify the failure without parsing the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; // 'CargoMutantsToolingError'
/// error.message;
/// ```
impl CargoMutantsToolingError {
    /// What:
    ///  Build an error from any text that converts into an owned string.
    /// Why:
    ///  Validators construct the exact sentence and hand it to this shared carrier.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        // What: `.into()` converts the borrowed or owned text into one owned `String`.
        // Why: The error keeps its message after the caller's temporary text disappears.
        let owned_message: String = message.into();
        return Self {
            message: owned_message,
        };
    }

    /// The stable TypeScript error class name.
    pub fn name(&self) -> &'static str {
        return "CargoMutantsToolingError";
    }

    /// The exact message carried by this error.
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// What:
///  Render the error through Rust's standard display interface.
/// Why:
///  Printing the error yields its message without extra wrapping or a stack trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for CargoMutantsToolingError {
    /// Write the stored message into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// The standard error trait lets callers use `?` and `Box<dyn Error>`.
impl std::error::Error for CargoMutantsToolingError {}
