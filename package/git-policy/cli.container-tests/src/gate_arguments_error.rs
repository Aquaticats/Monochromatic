//! What:
//!  Refusal types the gate argument helpers return.
//! Why:
//!  `native-gate-error.ts` names the gate capsule refusals,
//!  while the test filter and Clippy helper throw `NativeVerificationError`;
//!  callers compare the class name and the sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { NativeGateError } from './native-gate-error.ts';
//! // import { NativeVerificationError } from './native-verification-process.ts';
//! ```

/// Re-export the shared gate refusal type already captured for the verdict command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeGateError extends Error {}
/// ```
pub use crate::gate_verdict_error::NativeGateError;

/// Import formatting so the verification refusal prints its sentence.
use std::fmt;

/// What:
///  A refusal a person can act on from the gate test filter or Clippy helpers.
/// Why:
///  The TypeScript class carries the name `NativeVerificationError` and one sentence,
///  and fixtures compare both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {
///   override name = 'NativeVerificationError';
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeVerificationError {
    /// The sentence the caller prints or compares.
    message: String,
}

/// Constructors and readers of a verification refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new NativeVerificationError(message);
/// ```
impl NativeVerificationError {
    /// Build one refusal from a sentence.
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

    /// Lend the refusal sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }

    /// Answer the TypeScript error class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return "NativeVerificationError";
    }
}

/// Print the refusal sentence alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for NativeVerificationError {
    /// Write the stored sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// Mark the verification refusal as a standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError extends Error.
/// ```
impl std::error::Error for NativeVerificationError {}

/// Sidecar unit controls for the gate refusal types.
#[cfg(test)]
#[path = "gate_arguments_error_tests.rs"]
mod tests;
