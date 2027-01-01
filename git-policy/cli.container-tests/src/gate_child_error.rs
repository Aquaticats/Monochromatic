//! What:
//!  The typed refusal a gate container client and its ID file answer with.
//! Why:
//!  The TypeScript carries two named classes,
//!  `NativeVerificationError` and its subclass `CommandStoppedAtItsDeadlineError`,
//!  and callers distinguish a deadline stop from another failure by the class name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class NativeVerificationError extends Error { override name = 'NativeVerificationError'; }
//! class CommandStoppedAtItsDeadlineError extends NativeVerificationError { override name = 'CommandStoppedAtItsDeadlineError'; }
//! ```

/// Import the standard formatter for the refusal sentence.
use std::fmt;

/// Names of the two TypeScript refusal classes this error stands for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NATIVE_VERIFICATION_ERROR = 'NativeVerificationError';
/// const COMMAND_STOPPED_AT_ITS_DEADLINE_ERROR = 'CommandStoppedAtItsDeadlineError';
/// ```
const NATIVE_VERIFICATION_ERROR: &str = "NativeVerificationError";
/// The stable name of a command its deadline stopped.
const COMMAND_STOPPED_AT_ITS_DEADLINE_ERROR: &str = "CommandStoppedAtItsDeadlineError";

/// A verification step's refusal carrying its TypeScript class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new NativeVerificationError(message);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeVerificationError {
    /// The owned refusal sentence.
    message: String,
    /// The TypeScript class name this refusal reports.
    class_name: &'static str,
}

/// Constructors and readers of one verification refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl NativeVerificationError {
    /// Build one ordinary `NativeVerificationError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeVerificationError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
            class_name: NATIVE_VERIFICATION_ERROR,
        };
    }

    /// Build one refusal whose deadline stopped a command and its process group.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CommandStoppedAtItsDeadlineError(message);
    /// ```
    pub fn stopped_at_deadline(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
            class_name: COMMAND_STOPPED_AT_ITS_DEADLINE_ERROR,
        };
    }

    /// The TypeScript class name callers distinguish.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return self.class_name;
    }

    /// The sentence without the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// Render one verification refusal as its sentence alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for NativeVerificationError {
    /// Write the sentence into the formatter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.writeStr(this.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// Mark the verification refusal as a standard error value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // extends Error
/// ```
impl std::error::Error for NativeVerificationError {}
