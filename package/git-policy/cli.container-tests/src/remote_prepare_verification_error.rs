//! What:
//!  The refusal type the image and context helpers return.
//! Why:
//!  A failed verification command or malformed build input reports a sentence with the
//!  TypeScript class name NativeVerificationError.
//!  Captured from `package/git-policy/cli/bin/native-verification-process.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class NativeVerificationError extends Error { override name = 'NativeVerificationError'; }
//! ```

/// What:
/// imports std::fmt.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::fmt;

/// What:
///  `NativeVerificationError` stores one refusal sentence.
/// Why:
///  Callers compare or print the sentence without carrying a stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeVerificationError {
    /// The refusal sentence.
    message: String,
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl NativeVerificationError {
    /// What:
    ///  `new` stores one refusal sentence.
    /// Why:
    ///  Every helper builds its message then hands ownership here.
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
        };
    }

    /// What:
    ///  `name` returns the stable TypeScript class name.
    /// Why:
    ///  Logs and fixtures compare this name.
    pub fn name(&self) -> &'static str {
        return "NativeVerificationError";
    }

    /// What:
    ///  `message` borrows the refusal sentence.
    /// Why:
    ///  Callers print it without taking ownership.
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl fmt::Display for NativeVerificationError {
    /// Write the refusal sentence alone.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl std::error::Error for NativeVerificationError {}
