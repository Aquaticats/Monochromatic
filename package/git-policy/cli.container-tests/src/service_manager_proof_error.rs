//! What:
//!  The one refusal type the service-manager proof commands throw.
//! Why:
//!  The TypeScript proofs throw `NativeVerificationError`,
//!  and their callers and captured reference outcomes name that class and its exact sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class NativeVerificationError extends Error { override name = 'NativeVerificationError'; }
//! ```

/// What:
///  `fmt` is the standard formatting module,
///  whose `Formatter` and `Result` a `Display` implementation writes into.
///  Its sibling `std::io::Write` writes bytes rather than accepting format arguments.
/// Why:
///  the proof error can then be printed with `{}` and compared as its message text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.toString();
/// ```
use std::fmt;

/// What:
///  `ServiceManagerProofError` holds a refusal sentence and keeps the TypeScript error's stable class name.
/// Why:
///  Every machine command,
///  option reader and proof verdict reports failure through this one typed error.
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

/// What:
///  `impl ServiceManagerProofError` holds the error's stable class name,
///  its constructor and its two readers.
/// Why:
///  the proof and its option readers raise one error type,
///  so its name and message are built one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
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

/// What:
///  `impl fmt::Display for ServiceManagerProofError` prints the error as its refusal sentence alone.
/// Why:
///  a printed refusal must match the captured message text without a type name in front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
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
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// What:
///  `impl std::error::Error for ServiceManagerProofError` makes the proof error a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed class.
/// Why:
///  the proof's `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for ServiceManagerProofError {}
