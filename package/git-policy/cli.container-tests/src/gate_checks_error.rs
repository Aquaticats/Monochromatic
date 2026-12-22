//! What:
//!  The verification refusal type shared by the ported gate checks modules.
//! Why:
//!  `runGateChecks`,
//!  the test base helpers and the download control throw one
//!  `NativeVerificationError` class in the TypeScript;
//!  the existing base-image naming module owns a differently shaped enum with the same name,
//!  so this module gives the message-carrying refusal its own type beside the port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { NativeVerificationError } from './native-verification-process.ts';
//! ```

/// Import formatting so the refusal renders as its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error.message is read by String(error).
/// ```
use std::fmt;

/// A refusal a person can read that is not a gate command refusal.
///
/// What:
///  `NativeVerificationError` owns one message string;
///  its sibling `NativeGateError` is the separate refusal class gate commands catch.
/// Why:
///  the pair runner and test base catch and print only this message,
///  while a gate command refuses with `NativeGateError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {
///   override name = 'NativeVerificationError';
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeVerificationError {
    /// The sentence printed when the refusal is reported.
    message: String,
}

/// Methods that build and read one verification refusal.
impl NativeVerificationError {
    /// Build a refusal from one sentence.
    ///
    /// What:
    ///  `message` accepts any text convertible to an owned `String`
    ///  (its sibling `&str` would borrow a temporary the error outlives).
    /// Why:
    ///  every failure site formats its sentence and hands it over once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeVerificationError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
        };
    }

    /// Lend the refusal's sentence.
    ///
    /// What:
    ///  `&str` borrows the owned message field instead of copying it.
    /// Why:
    ///  callers print or compare the sentence without consuming the error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }

    /// Answer the stable TypeScript error class name.
    ///
    /// What:
    ///  returns `"NativeVerificationError"`.
    /// Why:
    ///  fixtures compare the class name as well as the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'NativeVerificationError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "NativeVerificationError";
    }
}

/// Render the refusal as its own sentence.
///
/// What:
///  `Display` writes the stored message and nothing else.
/// Why:
///  test failures and command stderr print the same sentence the TypeScript throws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
impl fmt::Display for NativeVerificationError {
    /// Write the refusal's sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// Mark the refusal as a standard error value.
///
/// What:
///  implements `std::error::Error` so `Result` and `?` accept it.
/// Why:
///  callers can propagate or box the failure beside other error types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error already extends the throwable base.
/// ```
impl std::error::Error for NativeVerificationError {}
