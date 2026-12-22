//! What:
//!  The one refusal type the service-manager proof commands throw.
//! Why:
//!  The TypeScript proofs throw `NativeVerificationError`,
//!  and their callers and
//!  captured reference outcomes name that class and its exact sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class NativeVerificationError extends Error { override name = 'NativeVerificationError'; }
//! ```

use std::fmt;

/// What:
///  `ServiceManagerProofError` holds a refusal sentence and keeps the
///  TypeScript error's stable class name.
/// Why:
///  Every machine command,
///  option reader and proof verdict reports failure
///  through this one typed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NativeVerificationError = { name: 'NativeVerificationError'; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceManagerProofError {
    /// The exact sentence the command prints or captured outcome records.
    message: String,
}

impl ServiceManagerProofError {
    /// What:
    ///  `NAME` is the TypeScript error class name.
    /// Why:
    ///  Captured rejection records compare both class name and message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// NativeVerificationError.name;
    /// ```
    pub const NAME: &'static str = "NativeVerificationError";

    /// What:
    ///  `new` builds a refusal from owned or borrowed text.
    /// Why:
    ///  The proof builds many refusal sentences with `format!`.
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

    /// What:
    ///  `message` borrows the exact sentence.
    /// Why:
    ///  Callers print it and fixture tests compare it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return &self.message;
    }

    /// What:
    ///  `name` returns the stable TypeScript class name.
    /// Why:
    ///  Logs and captured errors identify this refusal class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return Self::NAME;
    }
}

impl fmt::Display for ServiceManagerProofError {
    /// What:
    ///  `fmt` writes only the refusal sentence.
    /// Why:
    ///  A printed refusal matches the captured message text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(error.message);
    /// ```
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

impl std::error::Error for ServiceManagerProofError {}
