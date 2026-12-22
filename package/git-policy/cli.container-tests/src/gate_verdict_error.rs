//! The one refusal type the gate verdict readers and command answer with.
//!
//! A refusal names the input that was refused and what a person does next.
//! It prints as its own sentence,
//! with no stack trace,
//! because every way these readers refuse is a sentence about the gate rather than a defect in this package.

/// Import `std::fmt` for the `Display` implementation.
///
/// What:
///     `std::fmt` is Rust's formatting module;
///     `Formatter` is the object a `Display` implementation writes into.
/// Why:
///     the gate verdict command prints a refusal through its message,
///     and one implementation keeps the sentence in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeGateError extends Error {}
/// ```
use std::fmt;

/// A refusal a person can read and act on,
/// named as the TypeScript class is.
///
/// What:
///     `NativeGateError` holds one message string and implements `Display`.
///     Its siblings are the raw I/O and JSON errors this crate does not export;
///     this type is the boundary a gate command catches and reports.
/// Why:
///     only this type is printed as a refusal with exit status one,
///     so an unexpected defect still reaches the caller instead of reading as a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeGateError extends Error {
///   override name = 'NativeGateError';
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeGateError {
    /// The sentence printed when the refusal is reported.
    message: String,
}

/// Methods that construct and read one refusal.
///
/// What:
///     `new` builds a refusal from any text-like value,
///     `message` lends its sentence,
///     and `name` answers the stable TypeScript-style class name.
/// Why:
///     callers format messages at the boundary and tests compare the name the fixtures recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new NativeGateError(message);
/// error.message;
/// error.name; // 'NativeGateError'
/// ```
impl NativeGateError {
    /// Build a refusal from one sentence.
    ///
    /// What:
    ///     `message` accepts anything convertible to an owned `String` (its
    ///     sibling `&str` is borrowed and would not outlive the call).
    /// Why:
    ///     every refusal is produced from a formatted sentence that the command prints later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeGateError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
        };
    }

    /// Lend the refusal's sentence.
    ///
    /// What:
    ///     `&str` is a borrowed view into the owned `String` field;
    ///     the `String` sibling would copy on every read.
    /// Why:
    ///     the command writes the sentence without taking ownership of the error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }

    /// Answer the stable class name the fixtures record.
    ///
    /// What:
    ///     returns `"NativeGateError"`,
    ///     the name the TypeScript class carries.
    /// Why:
    ///     fixture cases compare the name as well as the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name // 'NativeGateError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "NativeGateError";
    }
}

/// Print a refusal as its sentence alone.
///
/// What:
///     implements `Display` by writing the stored message unchanged.
/// Why:
///     `eprintln!` and test formatting both need the sentence without a type prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error)
/// ```
impl fmt::Display for NativeGateError {
    /// Write the refusal's sentence into the formatter.
    ///
    /// What:
    ///     `formatter` is the destination whose `write_str` receives the text.
    /// Why:
    ///     the command prints this sentence and nothing else for a refusal.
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

/// Mark the refusal as a standard error value.
///
/// What:
///     implements `std::error::Error` so `?` and generic error bounds accept it.
/// Why:
///     the readers return this error through `Result` and the command catches it at its boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error is already throwable and catchable.
/// ```
impl std::error::Error for NativeGateError {}
